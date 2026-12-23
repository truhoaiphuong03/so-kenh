//! Xuất sổ ra Excel và đọc danh sách từ Excel.
use crate::{kho::Kho, so};
use anyhow::{bail, ensure, Context, Result};
use calamine::{Data, Reader};
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Một trang tính: loại hồ sơ, tên trang, và các cột (ô, tiêu đề).
#[derive(Deserialize)]
pub struct Trang { pub loai: String, pub ten: String, pub cot: Vec<(String, String)> }

/// Trả về (tệp Excel, số hồ sơ). Số điện thoại, ID, mật khẩu ghi kiểu chữ: giữ số 0 đầu và không ô nào chạy thành công thức.
pub fn xuat(k: &Kho, trang: &[Trang], kem_bi_mat: bool) -> Result<(Vec<u8>, usize)> {
    let ds = so::danh_sach(k)?;
    let ten: BTreeMap<&str, &str> = ds.iter().filter(|b| !b.xoa).filter_map(|b| Some((b.id.as_str(), b.o.get("dia_chi").filter(|_| b.loai == "mail").or(b.o.get("ten"))?.as_str()))).collect();
    let (mut wb, mut so_dong) = (Workbook::new(), 0);
    let (dam, ngay, tien) = (Format::new().set_bold(), Format::new().set_num_format("dd/mm/yyyy"), Format::new().set_num_format("#,##0"));
    for t in trang {
        let cot: Vec<_> = t.cot.iter().filter(|c| kem_bi_mat || !so::la_bi_mat(&c.0)).collect();
        for c in &cot { ensure!(so::cac_o(&t.loai).contains(&c.0.as_str()), "ô lạ: {}", c.0); }
        let ws = wb.add_worksheet().set_name(&t.ten)?;
        for (j, c) in cot.iter().enumerate() { ws.write_string_with_format(0, j as u16, &c.1, &dam)?; }
        let mut i = 0u32;
        for b in ds.iter().filter(|b| b.loai == t.loai && !b.xoa) {
            i += 1;
            for (j, (o, _)) in cot.iter().enumerate() {
                let j = j as u16;
                let v = if so::la_bi_mat(o) { if b.co.contains(o) { k.doc(&b.id, o)? } else { None } } else { b.o.get(o).cloned() };
                let Some(v) = v else { continue };
                ensure!(v.encode_utf16().count() <= 32_767, "Excel chỉ chứa được 32.767 ký tự một ô: “{}” của hồ sơ thứ {i} trong trang “{}” dài hơn, hãy rút ngắn rồi xuất lại", cot[j as usize].1, t.ten);
                match o.as_str() {
                    "mail" | "mail_khoi_phuc" | "may" | "ip" if t.loai == "tk" => { if let Some(x) = ten.get(v.as_str()) { ws.write_string(i, j, *x)?; } }
                    "ngay_tao" | "ngay_mua" | "het_han" => {
                        let p: Vec<u16> = v.split('-').filter_map(|x| x.parse().ok()).collect();
                        match p[..] { [n, th, d] => ws.write_datetime_with_format(i, j, ExcelDateTime::from_ymd(n, th as u8, d as u8)?, &ngay)?, _ => ws.write_string(i, j, &v)? };
                    }
                    "gia" => { match v.parse::<f64>() { Ok(x) => ws.write_number_with_format(i, j, x, &tien)?, Err(_) => ws.write_string(i, j, &v)? }; }
                    "trang_thai" => { ws.write_string(i, j, match v.as_str() { "dang_dung" => "Đang dùng", "can_xac_minh" => "Cần xác minh", "bi_khoa" => "Bị khoá", "ngung" => "Ngưng", x => x })?; }
                    _ => { ws.write_string(i, j, &v)?; }
                }
            }
        }
        so_dong += i as usize;
        ws.set_freeze_panes(1, 0)?;
        if !cot.is_empty() { ws.autofilter(0, 0, i, cot.len() as u16 - 1)?; }
        ws.set_autofit_max_width(320); ws.autofit();
    }
    Ok((wb.save_to_buffer().context("không tạo được tệp Excel")?, so_dong))
}

#[derive(Serialize)]
pub struct TrangDoc { pub ten: String, pub dong: Vec<Vec<String>>, /// Ô kiểu số có phần lẻ (dòng, cột): nếu là cột giá thì được làm tròn.
    pub le: Vec<(usize, usize)> }
#[derive(Serialize)]
pub struct DocDuoc { pub trang: Vec<TrangDoc>, /// Trang phải bỏ lại, kèm lý do.
    pub bo: Vec<String> }
const DONG: usize = 20_000;
const COT: usize = 200;
const CHU: usize = 50 << 20;
/// Đọc mọi trang có chữ. Ngày ra dd/mm/yyyy, số không có phần thập phân thừa. Trang không đọc được thì bỏ lại và nói rõ.
pub fn doc(b: Vec<u8>) -> Result<DocDuoc> {
    let mut wb = calamine::open_workbook_auto_from_rs(std::io::Cursor::new(b)).context("không đọc được tệp Excel này")?;
    let (mut trang, mut bo, mut tong) = (vec![], vec![], 0);
    for ten in wb.sheet_names() {
        let r = match wb.worksheet_range(&ten) { Ok(r) => r, Err(e) => { bo.push(format!("Trang “{ten}” không đọc được ({e})")); continue } };
        // Bỏ dòng trống và cột trống ở cuối rồi mới xét cỡ: công thức kéo dài ra chuỗi rỗng không phải là dữ liệu.
        let (mut dong, mut qua): (Vec<Vec<String>>, _) = (vec![], None);
        let (mut mat_so, mut le) = (false, vec![]);
        for goc in r.rows() {
            // Excel chỉ giữ 15 chữ số; ID dài nằm trong ô kiểu số đã sai từ trong tệp, nên thà để trống.
            let mut d: Vec<String> = goc.iter().map(|x| if matches!(x, Data::Float(f) if f.abs() >= 1e15) { mat_so = true; String::new() } else { chu(x) }).collect();
            let so_le: Vec<usize> = r_le(goc);
            while d.last().is_some_and(|x| x.trim().is_empty()) { d.pop(); }
            if d.is_empty() { continue; }
            tong += d.iter().map(String::len).sum::<usize>();
            if tong > CHU { bail!("tệp có quá nhiều chữ, hãy tách ra thành nhiều tệp"); }
            if d.len() > COT { qua = Some(format!("Trang “{ten}” có ô ở cột thứ {}, hãy xoá các cột thừa (tối đa {COT} cột)", d.len())); break; }
            if dong.len() == DONG { qua = Some(format!("Trang “{ten}” quá dài, hãy tách ra dưới 20.000 dòng")); break; }
            le.extend(so_le.into_iter().map(|j| (dong.len(), j)));
            dong.push(d);
        }
        if let Some(q) = qua { bo.push(q); continue; }
        if mat_so { bo.push(format!("Trang “{ten}” có số dài hơn 15 chữ số, Excel đã làm sai các số cuối nên app để trống ô đó. Hãy đổi cột đó sang kiểu Chữ (Text), dán lại từ nguồn rồi mở lại tệp")); }
        let rong = dong.iter().map(Vec::len).max().unwrap_or(0);
        for d in &mut dong { d.resize(rong, String::new()); }
        if !dong.is_empty() { trang.push(TrangDoc { ten, dong, le }); }
    }
    if trang.is_empty() { if bo.is_empty() { bail!("tệp Excel không có dữ liệu") } bail!("{}", bo.join(". ")) }
    Ok(DocDuoc { trang, bo })
}
fn r_le(d: &[Data]) -> Vec<usize> { d.iter().enumerate().filter(|x| matches!(x.1, Data::Float(f) if f.fract() != 0.0)).map(|x| x.0).collect() }
fn chu(d: &Data) -> String {
    match d {
        // Ô ngày bằng 0 là ô trống được định dạng ngày.
        Data::DateTime(t) if t.is_datetime() => { if t.as_f64() < 1.0 { return String::new(); } let (n, th, ng, ..) = t.to_ymd_hms_milli(); format!("{ng:02}/{th:02}/{n:04}") }
        Data::Float(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{f:.0}"),
        // Không làm tròn ở đây: ô này có thể là mật khẩu dạng số. Giá tiền thì màn nhập làm tròn theo `le`.
        Data::Error(_) => String::new(),
        x => x.to_string(),
    }
}
