//! Sổ: kênh TikTok, mail, máy, IP và cách chúng nối với nhau. Mỗi bản ghi có mã "<loại>:<uuid>".
use crate::{kho::Kho, ma2fa};
use anyhow::{bail, ensure, Context, Result};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

pub type O = BTreeMap<String, Option<String>>;

/// Ô của từng loại. Thêm ô mới thì thêm vào đây và app/src/loai.ts.
const LOAI: &[(&str, &[&str])] = &[
    ("tk", &["ten", "username", "id_kenh", "link", "nhom", "trang_thai", "mail", "mail_khoi_phuc", "sdt", "mat_khau", "khoa_2fa", "ma_khoi_phuc", "may", "ip", "ngay_tao", "ngay_mua", "noi_mua", "gia", "ghi_chu"]),
    ("mail", &["dia_chi", "mat_khau", "khoa_2fa", "ma_khoi_phuc", "mail_khoi_phuc", "sdt", "ngay_mua", "noi_mua", "gia", "ghi_chu"]),
    ("may", &["ten", "ma_may", "loai", "vi_tri", "ghi_chu"]),
    ("ip", &["ten", "dia_chi", "tai_khoan", "mat_khau", "nha_cung_cap", "het_han", "ghi_chu"]),
    ("cai_dat", &["ms_client_id"]),
    ("thiet_bi", &["ten"]),
];
pub const CAI_DAT: &str = "cai_dat:chung";
const TRANG_THAI: &[&str] = &["dang_dung", "can_xac_minh", "bi_khoa", "ngung"];
/// Không đưa ra danh sách hay lịch sử; chỉ đọc từng ô khi người dùng bấm xem hoặc chép.
pub fn la_bi_mat(o: &str) -> bool { matches!(o, "mat_khau" | "khoa_2fa" | "ma_khoi_phuc" | "refresh_token") }
/// Ô app tự ghi, người dùng không sửa và không xem.
fn noi_bo(o: &str) -> bool { matches!(o, "refresh_token" | "client_id") }

#[derive(Serialize)]
pub struct BanGhi {
    pub id: String, pub loai: String,
    /// Ô thường.
    pub o: BTreeMap<String, String>,
    /// Tên các ô bí mật đang có giá trị (không kèm giá trị).
    pub co: Vec<String>,
    /// Ô bí mật bị hai máy sửa khác nhau, chờ chọn.
    pub trung: Vec<String>,
    pub xoa: bool,
    pub ket_noi: bool,
    pub sua_luc: u64,
}

fn loai_cua(id: &str) -> Result<(&'static str, &'static [&'static str])> {
    let l = id.split(':').next().unwrap_or("");
    LOAI.iter().find(|x| x.0 == l).copied().with_context(|| format!("loại hồ sơ lạ: {l}"))
}

pub fn danh_sach(k: &Kho) -> Result<Vec<BanGhi>> {
    let mut ra: Vec<BanGhi> = vec![];
    for g in k.hien_tai()? {
        let Ok((loai, _)) = loai_cua(&g.ban_ghi) else { continue };
        if ra.last().is_none_or(|b| b.id != g.ban_ghi) {
            ra.push(BanGhi { id: g.ban_ghi.clone(), loai: loai.into(), o: BTreeMap::new(), co: vec![], trung: vec![], xoa: false, ket_noi: false, sua_luc: 0 });
        }
        let b = ra.last_mut().unwrap();
        b.sua_luc = b.sua_luc.max(g.hlc[..13].parse()?);
        if g.trung && la_bi_mat(&g.o) && !noi_bo(&g.o) { b.trung.push(g.o.clone()); }
        let Some(v) = g.gia_tri else { continue };
        match g.o.as_str() {
            "xoa" => b.xoa = true,
            "refresh_token" => b.ket_noi = true,
            "client_id" => {}
            o if la_bi_mat(o) => b.co.push(g.o),
            _ => { b.o.insert(g.o, v); }
        }
    }
    Ok(ra)
}

/// dd/mm/yyyy hoặc yyyy-mm-dd → yyyy-mm-dd.
fn ngay(s: &str) -> Result<String> {
    let p: Vec<&str> = s.split(['/', '-', '.']).map(str::trim).collect();
    let [a, b, c] = p[..] else { bail!("ngày “{s}” không đúng, hãy ghi kiểu 31/12/2026") };
    let (n, t, d) = if a.len() == 4 { (a, b, c) } else { (c, b, a) };
    let (n, t, d): (i32, u8, u8) = (|| Some((n.parse().ok()?, t.parse().ok()?, d.parse().ok()?)))().with_context(|| format!("ngày “{s}” không đúng, hãy ghi kiểu 31/12/2026"))?;
    ensure!((2000..2100).contains(&n) && time::Month::try_from(t).is_ok_and(|m| time::Date::from_calendar_date(n, m, d).is_ok()), "ngày “{s}” không có thật");
    Ok(format!("{n:04}-{t:02}-{d:02}"))
}

/// Làm sạch một ô; chuỗi rỗng = xoá ô. Mật khẩu giữ nguyên từng ký tự.
fn sach(o: &str, v: &str) -> Result<Option<String>> {
    if o == "mat_khau" { return Ok((!v.is_empty()).then(|| v.to_string())); }
    let v = v.trim();
    if v.is_empty() { return Ok(None); }
    Ok(Some(match o {
        "username" => v.trim_end_matches('/').rsplit('/').next().unwrap_or(v).split('?').next().unwrap_or(v).trim_start_matches('@').to_lowercase(),
        "ngay_tao" | "ngay_mua" | "het_han" => ngay(v)?,
        "gia" => { let s: String = v.chars().filter(char::is_ascii_digit).collect(); ensure!(!s.is_empty() && v.chars().all(|c| c.is_ascii_digit() || " .,đ₫".contains(c)), "giá “{v}” không phải số tiền"); s }
        "khoa_2fa" => { ma2fa::kiem(v)?; v.into() }
        "trang_thai" => { ensure!(TRANG_THAI.contains(&v), "trạng thái lạ: {v}"); v.into() }
        "link" => { ensure!(v.starts_with("https://"), "link phải bắt đầu bằng https://"); v.into() }
        _ => v.into(),
    }))
}

/// Thêm (`id` rỗng) hoặc sửa một hồ sơ. Chỉ các ô có trong `o` bị đổi.
pub fn luu(k: &mut Kho, id: Option<&str>, loai: &str, o: &O) -> Result<String> {
    let moi = id.is_none();
    let id = id.map_or_else(|| format!("{loai}:{}", uuid::Uuid::now_v7().simple()), String::from);
    let (l, cho_phep) = loai_cua(&id)?;
    ensure!(l == loai, "sai loại hồ sơ");
    let mut ghi: Vec<(&str, Option<String>)> = vec![];
    for (ten, v) in o {
        ensure!(cho_phep.contains(&ten.as_str()), "ô lạ: {ten}");
        let mut v = sach(ten, v.as_deref().unwrap_or(""))?;
        if l == "mail" && ten == "dia_chi" { v = v.map(|x| x.to_lowercase()); ensure!(v.as_ref().is_none_or(|x| x.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.contains(char::is_whitespace))), "địa chỉ mail không đúng"); }
        if l == "tk" && matches!(ten.as_str(), "mail" | "mail_khoi_phuc" | "may" | "ip") {
            let can = if ten == "mail_khoi_phuc" { "mail" } else { ten };
            ensure!(v.as_ref().is_none_or(|x| x.split(':').next() == Some(can)), "liên kết {ten} không đúng loại");
        }
        ghi.push((ten, v));
    }
    // Sau khi ghi, hồ sơ phải còn tên để tìm lại được.
    let ten: &[&str] = match l { "tk" => &["ten", "username"], "mail" => &["dia_chi"], "may" | "ip" => &["ten"], _ => &[] };
    let mut con = ten.is_empty();
    for t in ten {
        con |= match ghi.iter().find(|g| g.0 == *t) { Some(g) => g.1.is_some(), None => !moi && k.doc(&id, t)?.is_some() };
    }
    ensure!(con, "{}", match l { "tk" => "hãy nhập tên kênh hoặc @username", "mail" => "hãy nhập địa chỉ mail", _ => "hãy nhập tên" });
    let g: Vec<(&str, Option<&str>)> = ghi.iter().map(|x| (x.0, x.1.as_deref())).collect();
    k.ghi_nhieu(&id, &g)?;
    Ok(id)
}

/// Lưu kênh kèm liên kết ghi bằng tên: có sẵn thì nối, chưa có thì tạo. Lưu hỏng thì không tạo gì.
pub fn luu_noi(k: &mut Kho, id: Option<&str>, loai: &str, o: &O, noi: &BTreeMap<String, String>) -> Result<String> {
    k.tron_goi(|k| {
        let mut o = o.clone();
        for (cot, ten) in noi {
            let (l, o_ten) = match cot.as_str() { "mail" | "mail_khoi_phuc" => ("mail", "dia_chi"), "may" => ("may", "ten"), "ip" => ("ip", "ten"), _ => bail!("liên kết lạ: {cot}") };
            let t = ten.trim().to_lowercase();
            let v = if t.is_empty() { None } else {
                let co = danh_sach(k)?.into_iter().find(|b| b.loai == l && !b.xoa && ["ten", "dia_chi", "ma_may"].iter().any(|c| b.o.get(*c).is_some_and(|x| x.to_lowercase() == t)));
                Some(match co { Some(b) => b.id, None => luu(k, None, l, &BTreeMap::from([(o_ten.to_string(), Some(ten.clone()))]))? })
            };
            o.insert(cot.clone(), v);
        }
        luu(k, id, loai, &o)
    })
}

pub fn dat_xoa(k: &mut Kho, id: &str, xoa: bool) -> Result<()> { loai_cua(id)?; k.ghi_nhieu(id, &[("xoa", xoa.then_some("1"))]).map(|_| ()) }

pub fn bi_mat(k: &Kho, id: &str, o: &str) -> Result<String> {
    ensure!(la_bi_mat(o) && !noi_bo(o), "ô này không xem được");
    k.doc(id, o)?.context("ô này đang trống")
}
pub fn trung(k: &Kho, id: &str, o: &str) -> Result<Vec<Option<String>>> { ensure!(!noi_bo(o), "ô này không xem được"); k.trung(id, o) }

#[derive(Serialize)]
pub struct Dong { pub hlc: String, pub id: String, pub o: String, pub gia_tri: Option<String>, pub bi_mat: bool, pub may: String, pub luc: u64 }

/// Lịch sử cho màn hình: che bí mật, bỏ ô app tự ghi.
pub fn lich_su(k: &Kho, id: Option<&str>, truoc: Option<&str>) -> Result<Vec<Dong>> {
    let mut ra = vec![];
    let mut truoc = truoc.map(String::from);
    // Bỏ ô nội bộ có thể làm trang rỗng, nên đọc tiếp tới khi đủ hoặc hết.
    while ra.len() < 100 {
        let ds = k.lich_su(id, truoc.as_deref(), 200)?;
        let Some(cuoi) = ds.last() else { break };
        truoc = Some(cuoi.hlc.clone());
        for t in ds {
            if noi_bo(&t.o) || !matches!(loai_cua(&t.ban_ghi), Ok(("tk" | "mail" | "may" | "ip", _))) { continue; }
            let bm = la_bi_mat(&t.o);
            ra.push(Dong { luc: t.hlc[..13].parse()?, may: t.hlc.split('-').nth(2).unwrap_or("").into(), bi_mat: bm && t.gia_tri.is_some(), gia_tri: if bm { None } else { t.gia_tri }, hlc: t.hlc, id: t.ban_ghi, o: t.o });
        }
    }
    Ok(ra)
}
pub fn xem_cu(k: &Kho, hlc: &str) -> Result<Option<String>> { let t = k.thay_doi(hlc)?; ensure!(!noi_bo(&t.o), "ô này không xem được"); Ok(t.gia_tri) }
/// Đưa ô về giá trị ở một thay đổi cũ (là một lần ghi mới, nên lại hoàn tác được).
pub fn tra_lai(k: &mut Kho, hlc: &str) -> Result<()> {
    let t = k.thay_doi(hlc)?;
    ensure!(!noi_bo(&t.o), "ô này không trả lại được");
    k.ghi_nhieu(&t.ban_ghi, &[(&t.o, t.gia_tri.as_deref())]).map(|_| ())
}

#[derive(Serialize, Default, Debug)]
pub struct KetQuaNhap { pub them: usize, pub bo_qua: Vec<String>, pub loi: Vec<String> }

/// Nhập danh sách. Ô liên kết (mail, máy, IP) ghi bằng tên: có sẵn thì nối, chưa có thì tạo.
/// Dòng trùng với hồ sơ đang có thì bỏ qua, không ghi đè. Có dòng lỗi thì không nhập dòng nào.
pub fn nhap(k: &mut Kho, loai: &str, dong: &[BTreeMap<String, String>]) -> Result<KetQuaNhap> {
    ensure!(["tk", "mail", "may", "ip"].contains(&loai), "không nhập được loại này");
    let mut kq = KetQuaNhap::default();
    // (loại, tên viết thường) → mã hồ sơ
    let mut co: HashMap<(String, String), String> = HashMap::new();
    for b in danh_sach(k)?.into_iter().filter(|b| !b.xoa) {
        for o in ["username", "ten", "dia_chi", "ma_may"] { if let Some(v) = b.o.get(o) { co.entry((b.loai.clone(), v.to_lowercase())).or_insert(b.id.clone()); } }
    }
    let r = k.tron_goi(|k| {
        for (i, d) in dong.iter().enumerate() {
            let mut lam = || -> Result<()> {
                let mut o: O = BTreeMap::new();
                for (ten, v) in d { if ten != "mat_khau_mail" && !v.trim().is_empty() { o.insert(ten.clone(), Some(v.clone())); } }
                if o.is_empty() { return Ok(()); }
                let chinh: &[&str] = match loai { "tk" => &["username", "ten"], "mail" => &["dia_chi"], _ => &["ten"] };
                let ten = chinh.iter().find_map(|c| o.get(*c).cloned().flatten().and_then(|v| sach(c, &v).ok().flatten()));
                if let Some(t) = &ten { if co.contains_key(&(loai.to_string(), t.to_lowercase())) { kq.bo_qua.push(t.clone()); return Ok(()); } }
                if loai == "tk" {
                    for (cot, l, o_ten) in [("mail", "mail", "dia_chi"), ("mail_khoi_phuc", "mail", "dia_chi"), ("may", "may", "ten"), ("ip", "ip", "ten")] {
                        let Some(Some(v)) = o.get(cot).cloned() else { continue };
                        let khoa = (l.to_string(), v.trim().to_lowercase());
                        let id = match co.get(&khoa) { Some(id) => id.clone(), None => {
                            let mut m: O = BTreeMap::from([(o_ten.to_string(), Some(v))]);
                            if cot == "mail" { if let Some(p) = d.get("mat_khau_mail") { m.insert("mat_khau".into(), Some(p.clone())); } }
                            let id = luu(k, None, l, &m)?; co.insert(khoa, id.clone()); id
                        } };
                        o.insert(cot.into(), Some(id));
                    }
                    o.entry("trang_thai".into()).or_insert(Some("dang_dung".into()));
                }
                let id = luu(k, None, loai, &o)?;
                if let Some(t) = ten { co.insert((loai.into(), t.to_lowercase()), id); }
                kq.them += 1;
                Ok(())
            };
            if let Err(e) = lam() { kq.loi.push(format!("Dòng {}: {e:#}", i + 1)); }
        }
        ensure!(kq.loi.is_empty(), "có dòng lỗi");
        Ok(())
    });
    if r.is_err() { if kq.loi.is_empty() { r?; } kq.them = 0; kq.bo_qua.clear(); }
    Ok(kq)
}

/// Kết nối Hotmail xong: gắn token vào mail có sẵn cùng địa chỉ, chưa có thì tạo.
pub fn gan_hotmail(k: &mut Kho, dia_chi: &str, client_id: &str, token: &str) -> Result<String> {
    let dc = dia_chi.to_lowercase();
    let id = match danh_sach(k)?.into_iter().find(|b| b.loai == "mail" && !b.xoa && b.o.get("dia_chi") == Some(&dc)) {
        Some(b) => b.id,
        None => luu(k, None, "mail", &BTreeMap::from([("dia_chi".into(), Some(dc))]))?,
    };
    k.ghi_nhieu(&id, &[("client_id", Some(client_id)), ("refresh_token", Some(token))])?;
    Ok(id)
}
