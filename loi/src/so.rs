//! Sổ: kênh TikTok, mail, máy, IP và cách chúng nối với nhau. Mỗi bản ghi có mã "<loại>:<uuid>".
use crate::{kenh::Kenh, kho::Kho, ma2fa, thu::{co_noi_toi_ma, la_thu_ma, loc_ma, Thu}};
use anyhow::{bail, ensure, Context, Result};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

pub type O = BTreeMap<String, Option<String>>;

/// Ô của từng loại. Thêm ô mới thì thêm vào đây và app/src/loai.ts.
const LOAI: &[(&str, &[&str])] = &[
    ("tk", &["ten", "username", "id_kenh", "link", "nhom", "trang_thai", "mail", "mail_khoi_phuc", "sdt", "mat_khau", "khoa_2fa", "ma_khoi_phuc", "may", "ip", "ngay_tao", "ngay_mua", "noi_mua", "gia", "ghi_chu"]),
    ("mail", &["dia_chi", "trang_thai", "mat_khau", "khoa_2fa", "ma_khoi_phuc", "mail_khoi_phuc", "sdt", "ngay_mua", "noi_mua", "gia", "ghi_chu"]),
    ("may", &["ten", "ma_may", "loai", "vi_tri", "ghi_chu"]),
    ("ip", &["ten", "dia_chi", "tai_khoan", "mat_khau", "nha_cung_cap", "het_han", "ghi_chu"]),
    ("cai_dat", &["ms_client_id"]),
    ("thiet_bi", &["ten"]),
];
pub const CAI_DAT: &str = "cai_dat:chung";
/// Ô liên kết của kênh → (loại hồ sơ, ô chứa tên của loại đó).
const NOI: [(&str, &str, &str); 4] = [("mail", "mail", "dia_chi"), ("mail_khoi_phuc", "mail", "dia_chi"), ("may", "may", "ten"), ("ip", "ip", "ten")];
pub fn cac_o(loai: &str) -> &'static [&'static str] { LOAI.iter().find(|x| x.0 == loai).map_or(&[], |x| x.1) }
const TRANG_THAI: &[&str] = &["dang_dung", "can_xac_minh", "bi_khoa", "ngung"];
/// Không đưa ra danh sách hay lịch sử; chỉ đọc từng ô khi người dùng bấm xem hoặc chép.
pub fn la_bi_mat(o: &str) -> bool { matches!(o, "mat_khau" | "khoa_2fa" | "ma_khoi_phuc" | "refresh_token") }
/// Ô app tự ghi, người dùng không sửa và không xem.
/// `nhan_qua` = mã hồ sơ Gmail đang nhận thư chuyển tiếp của mail này.
fn noi_bo(o: &str) -> bool { matches!(o, "refresh_token" | "client_id" | "google_id" | "nhan_qua") }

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
    /// Kết nối này là Gmail (không phải Hotmail qua Microsoft).
    pub gmail: bool,
    /// Mã hồ sơ Gmail đang nhận thư chuyển tiếp của mail này.
    pub nhan_qua: Option<String>,
    /// Số liệu và ảnh đại diện trên TikTok của kênh này.
    pub so_lieu: Option<serde_json::Value>,
    pub anh: Option<String>,
    pub sua_luc: u64,
}

/// Ảnh và số liệu lấy từ TikTok nằm ở bản ghi riêng "kenh_tt:<uuid của kênh>", ô `so_lieu` (JSON có `u` = username) và `anh` ("username|data:…").
/// Không để trong hồ sơ kênh, vì bản 0.3.2 trở về trước ở máy kia sẽ đưa ô lạ vào ô tìm và Lịch sử; còn loại lạ thì chúng bỏ qua.
const KENH_TT: &str = "kenh_tt:";
fn loai_cua(id: &str) -> Result<(&'static str, &'static [&'static str])> {
    let l = id.split(':').next().unwrap_or("");
    LOAI.iter().find(|x| x.0 == l).copied().with_context(|| format!("loại hồ sơ lạ: {l}"))
}

pub fn danh_sach(k: &Kho) -> Result<Vec<BanGhi>> {
    let mut ra: Vec<BanGhi> = vec![];
    let mut tt: HashMap<String, (Option<String>, Option<String>)> = HashMap::new();
    for g in k.hien_tai()? {
        if let Some(u) = g.ban_ghi.strip_prefix(KENH_TT) { let x = tt.entry(u.into()).or_default(); match g.o.as_str() { "so_lieu" => x.0 = g.gia_tri, "anh" => x.1 = g.gia_tri, _ => {} } continue; }
        let Ok((loai, _)) = loai_cua(&g.ban_ghi) else { continue };
        if ra.last().is_none_or(|b| b.id != g.ban_ghi) {
            ra.push(BanGhi { id: g.ban_ghi.clone(), loai: loai.into(), o: BTreeMap::new(), co: vec![], trung: vec![], xoa: false, ket_noi: false, gmail: false, nhan_qua: None, so_lieu: None, anh: None, sua_luc: 0 });
        }
        let b = ra.last_mut().unwrap();
        b.sua_luc = b.sua_luc.max(g.hlc[..13].parse()?);
        if g.trung && la_bi_mat(&g.o) && !noi_bo(&g.o) { b.trung.push(g.o.clone()); }
        let Some(v) = g.gia_tri else { continue };
        match g.o.as_str() {
            "xoa" => b.xoa = true,
            "refresh_token" => b.ket_noi = true,
            "client_id" => {}
            "google_id" => b.gmail = true,
            "nhan_qua" => b.nhan_qua = Some(v),
            o if la_bi_mat(o) => b.co.push(g.o),
            _ => { b.o.insert(g.o, v); }
        }
    }
    for b in &mut ra {
        // Username đã đổi thì ảnh và số liệu là của kênh khác: coi như không có.
        let (Some(u), Some((s, a))) = (b.o.get("username"), b.id.strip_prefix("tk:").and_then(|x| tt.remove(x))) else { continue };
        b.so_lieu = s.and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()).filter(|s| s["u"] == u.as_str());
        b.anh = a.and_then(|a| a.split_once('|').filter(|x| x.0 == u).map(|x| x.1.to_string()));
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

/// Số tiền đồng. Dấu . hoặc , chỉ là dấu nghìn khi theo sau đúng 3 chữ số; phần lẻ 1–2 chữ số thì bỏ. Số lẻ của ô Excel kiểu số đã được làm tròn từ lúc đọc tệp.
fn gia(v: &str) -> Result<String> {
    let s: String = v.chars().filter(|c| !c.is_whitespace() && !matches!(c, 'đ' | 'Đ' | '₫')).collect();
    let (mut than, dau) = (s.as_str(), |c: char| c == '.' || c == ',');
    if let Some(i) = s.rfind(dau).filter(|i| (2..=3).contains(&(s.len() - i))) { if !s[..i].contains(&s[i..=i]) { than = &s[..i]; } }
    let nhom: Vec<&str> = than.split(dau).collect();
    let dung = s.chars().all(|c| c.is_ascii_digit() || dau(c)) && !nhom[0].is_empty() && (nhom.len() == 1 || nhom[0].len() <= 3) && nhom[1..].iter().all(|n| n.len() == 3);
    ensure!(dung, "giá “{v}” không phải số tiền");
    let so = nhom.concat();
    Ok(match so.trim_start_matches('0') { "" => "0".into(), x => x.into() })
}

/// Username trong một link hay @ten.
pub fn sach_username(v: &str) -> Option<String> {
    let v = v.trim();
    let u = v.trim_end_matches('/').rsplit('/').next().unwrap_or(v).split('?').next().unwrap_or(v).trim_start_matches('@').to_lowercase();
    (!u.is_empty()).then_some(u)
}
/// Gắn ảnh và số liệu vừa lấy trên TikTok vào kênh. `dien` = điền luôn tên và ID nếu đang trống.
pub fn gan_kenh(k: &mut Kho, id: &str, x: &Kenh, dien: bool, luc: u64) -> Result<()> {
    ensure!(loai_cua(id)?.0 == "tk", "không phải kênh");
    ensure!(k.doc(id, "xoa")?.is_none(), "kênh này vừa bị xoá");
    ensure!(k.doc(id, "username")?.as_deref() == Some(&x.username), "username của kênh vừa đổi, hãy cập nhật lại");
    k.tron_goi(|k| {
        let mut o = O::new();
        for (c, v) in [("ten", &x.ten), ("id_kenh", &x.id)] { if dien && !v.is_empty() && k.doc(id, c)?.is_none() { o.insert(c.into(), Some(v.clone())); } }
        if !o.is_empty() { luu(k, Some(id), "tk", &o)?; }
        let s = serde_json::json!({ "u": x.username, "fl": x.fl, "dang_fl": x.dang_fl, "tim": x.tim, "luc": luc }).to_string();
        let tt = format!("{KENH_TT}{}", id.trim_start_matches("tk:"));
        let anh = x.anh.as_ref().map(|a| format!("{}|{a}", x.username));
        let mut g = vec![("so_lieu", Some(s.as_str()))];
        // Ảnh không đổi thì không ghi thêm, để sổ khỏi phình.
        if anh.is_some() && k.doc(&tt, "anh")? != anh { g.push(("anh", anh.as_deref())); }
        k.ghi_nhieu(&tt, &g).map(|_| ())
    })
}

/// Làm sạch một ô; chuỗi rỗng = xoá ô. Mật khẩu giữ nguyên từng ký tự.
fn sach(o: &str, v: &str) -> Result<Option<String>> {
    if o == "mat_khau" { return Ok((!v.is_empty()).then(|| v.to_string())); }
    let v = v.trim();
    if v.is_empty() { return Ok(None); }
    Ok(Some(match o {
        // “@” hay link không có tên: coi như trống, không thì nhiều kênh bị gom làm một.
        "username" => return Ok(sach_username(v)),
        "ngay_tao" | "ngay_mua" | "het_han" => ngay(v)?,
        "gia" => gia(v)?,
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
    ensure!(moi || k.doc(&id, "xoa")?.is_none(), "hồ sơ này vừa bị xoá, hãy khôi phục ở Lịch sử rồi sửa lại");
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

/// Đổi liên kết ghi bằng tên thành mã hồ sơ: có sẵn thì nối, chưa có thì tạo.
fn giai_noi(k: &mut Kho, o: &O, noi: &BTreeMap<String, String>) -> Result<O> {
    let mut o = o.clone();
    if noi.is_empty() { return Ok(o); }
    let mut ds: Vec<(String, String, Vec<String>)> = danh_sach(k)?.into_iter().filter(|b| !b.xoa).map(|b| (b.loai, b.id, ["ten", "dia_chi", "ma_may"].iter().filter_map(|c| b.o.get(*c).map(|x| x.to_lowercase())).collect())).collect();
    for (cot, ten) in noi {
        let (l, o_ten) = NOI.iter().find(|x| x.0 == cot).map(|x| (x.1, x.2)).with_context(|| format!("liên kết lạ: {cot}"))?;
        let t = ten.trim().to_lowercase();
        let v = if t.is_empty() { None } else {
            // Trùng tên được ưu tiên hơn trùng mã máy hay địa chỉ.
            Some(match ds.iter().filter(|x| x.0 == l && x.2.contains(&t)).min_by_key(|x| x.2.iter().position(|y| *y == t)) {
                Some(x) => x.1.clone(),
                None => { let id = luu(k, None, l, &BTreeMap::from([(o_ten.to_string(), Some(ten.clone()))]))?; ds.push((l.into(), id.clone(), vec![t])); id }
            })
        };
        o.insert(cot.clone(), v);
    }
    Ok(o)
}

/// Lưu kênh kèm liên kết ghi bằng tên. Lưu hỏng thì không tạo gì.
pub fn luu_noi(k: &mut Kho, id: Option<&str>, loai: &str, o: &O, noi: &BTreeMap<String, String>) -> Result<String> {
    k.tron_goi(|k| { let o = giai_noi(k, o, noi)?; luu(k, id, loai, &o) })
}
/// Đổi cùng các ô cho nhiều hồ sơ cùng loại: được cả hoặc không gì cả. Hồ sơ máy kia vừa xoá thì bỏ qua; trả về số đã đổi.
pub fn luu_nhieu(k: &mut Kho, ids: &[String], loai: &str, o: &O, noi: &BTreeMap<String, String>) -> Result<usize> {
    k.tron_goi(|k| {
        let mut con = vec![];
        for id in ids { if k.doc(id, "xoa")?.is_none() { con.push(id); } }
        if con.is_empty() { return Ok(0); }
        let o = giai_noi(k, o, noi)?;
        for id in &con { luu(k, Some(id), loai, &o)?; }
        Ok(con.len())
    })
}
pub fn dat_xoa_nhieu(k: &mut Kho, ids: &[String], xoa: bool) -> Result<()> { k.tron_goi(|k| ids.iter().try_for_each(|id| dat_xoa(k, id, xoa))) }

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

/// Ô trong danh sách khác với sổ; sổ được giữ nguyên.
#[derive(Serialize, Debug, PartialEq)]
pub struct Khac { pub ten: String, pub loai: String, pub o: String }
#[derive(Serialize, Default, Debug)]
pub struct KetQuaNhap { pub them: usize, pub bo_sung: usize, pub bo_qua: Vec<String>, pub khac: Vec<Khac>, pub loi: Vec<String> }

/// So với hồ sơ có sẵn: (ô đang trống sẽ điền được, tên các ô đang có giá trị khác).
fn so_o(k: &Kho, id: &str, o: &O) -> Result<(O, Vec<String>)> {
    let (mut them, mut khac) = (O::new(), vec![]);
    for (c, v) in o {
        let Some(v) = v.as_deref().map(|v| sach(c, v)).transpose()?.flatten() else { continue };
        match k.doc(id, c)? {
            // Máy này xoá, máy kia sửa: đang chờ người dùng chọn, không phải ô trống.
            None if la_bi_mat(c) && !k.trung(id, c)?.is_empty() => khac.push(c.clone()),
            None => { them.insert(c.clone(), Some(v)); }
            Some(cu) if cu == v || (!la_bi_mat(c) && cu.to_lowercase() == v.to_lowercase()) => {}
            Some(_) => khac.push(c.clone()),
        }
    }
    Ok((them, khac))
}
/// Ô nói hồ sơ đó là của ai. Khác một ô trong số này nghĩa là hai tài khoản khác nhau.
const DINH_DANH: [&str; 6] = ["username", "id_kenh", "mail", "dia_chi", "ten", "ma_may"];

/// Hồ sơ đang có, tra theo (loại, ô, giá trị viết thường).
#[derive(Default)]
struct Tra(HashMap<(String, String, String), Vec<String>>);
impl Tra {
    fn them(&mut self, loai: &str, o: &str, v: &str, id: &str) {
        let ds = self.0.entry((loai.into(), o.into(), v.trim().to_lowercase())).or_default();
        if !ds.iter().any(|x| x == id) { ds.push(id.into()); }
    }
    fn tim(&self, loai: &str, o: &str, v: Option<&String>) -> &[String] { v.and_then(|v| self.0.get(&(loai.into(), o.into(), v.trim().to_lowercase()))).map_or(&[], |x| x) }
    /// Hồ sơ mà một liên kết ghi bằng tên trỏ tới.
    fn noi(&self, loai: &str, v: &String) -> Option<&String> { ["ten", "dia_chi", "ma_may"].iter().find_map(|o| self.tim(loai, o, Some(v)).first()) }
}

/// Nhập danh sách. Ô liên kết (mail, máy, IP) ghi bằng tên: có sẵn thì nối, chưa có thì tạo.
/// Hồ sơ đã có thì chỉ điền ô còn trống, không ghi đè; dòng rõ là của tài khoản khác thì không điền gì.
/// Có dòng lỗi thì không nhập dòng nào.
pub fn nhap(k: &mut Kho, loai: &str, dong: &[BTreeMap<String, String>]) -> Result<KetQuaNhap> {
    ensure!(["tk", "mail", "may", "ip"].contains(&loai), "không nhập được loại này");
    let mut kq = KetQuaNhap::default();
    let (mut tra, mut song) = (Tra::default(), HashSet::<String>::new());
    for b in danh_sach(k)?.into_iter().filter(|b| !b.xoa) {
        for (o, v) in &b.o { if ["username", "ten", "dia_chi", "ma_may"].contains(&o.as_str()) { tra.them(&b.loai, o, v, &b.id); } }
        song.insert(b.id);
    }
    let r = k.tron_goi(|k| {
        for (i, d) in dong.iter().enumerate() {
            if let Err(e) = nhap_dong(k, loai, d, &mut tra, &mut song, &mut kq) {
                // Ổ đầy thì SQLite tự huỷ cả giao dịch: đi tiếp là các dòng sau được ghi lẻ.
                if !k.trong_goi() { kq.loi.clear(); return Err(e); }
                kq.loi.push(format!("Dòng {}: {e:#}", i + 1));
            }
        }
        ensure!(kq.loi.is_empty(), "có dòng lỗi");
        Ok(())
    });
    if r.is_err() { if kq.loi.is_empty() { r?; } kq = KetQuaNhap { loi: kq.loi, ..Default::default() }; }
    Ok(kq)
}

fn nhap_dong(k: &mut Kho, loai: &str, d: &BTreeMap<String, String>, tra: &mut Tra, song: &mut HashSet<String>, kq: &mut KetQuaNhap) -> Result<()> {
    let mut o: O = d.iter().filter(|(t, v)| *t != "mat_khau_mail" && !v.trim().is_empty()).map(|(t, v)| (t.clone(), Some(v.clone()))).collect();
    let mk_mail = d.get("mat_khau_mail").filter(|p| loai == "tk" && !p.trim().is_empty());
    if o.is_empty() && mk_mail.is_none() { return Ok(()); }
    // Excel lưu số điện thoại thành số thì mất số 0 đầu.
    if let Some(Some(s)) = o.get_mut("sdt") { let t = s.trim(); if t.len() == 9 && t.bytes().all(|c| c.is_ascii_digit()) && t.starts_with(['3', '5', '7', '8', '9']) { *s = format!("0{t}"); } }
    let lay = |c: &str| -> Result<Option<String>> { Ok(o.get(c).and_then(|v| v.as_deref()).map(|v| sach(c, v)).transpose()?.flatten()) };
    let (user, ten, dc, ma) = (lay("username")?, lay("ten")?, lay("dia_chi")?, lay("ma_may")?);
    let goi = user.clone().or(if loai == "mail" { dc.clone() } else { ten.clone() }).or(ma.clone()).unwrap_or_default();
    let san: Option<String> = match loai {
        // Có username thì chỉ tin username: tên kênh có thể trùng với kênh khác.
        "tk" if user.is_some() => tra.tim("tk", "username", user.as_ref()).first(),
        "tk" => { let ds = tra.tim("tk", "ten", ten.as_ref()); ensure!(ds.len() < 2, "có {} kênh cùng tên “{goi}”, hãy thêm username cho dòng này", ds.len()); ds.first() }
        "mail" => tra.tim("mail", "dia_chi", dc.as_ref()).first(),
        _ => { let (t, m) = (tra.tim(loai, "ten", ten.as_ref()), tra.tim(loai, "ma_may", ma.as_ref())); t.iter().find(|x| m.contains(x)).or(t.first()).or(m.first()) }
    }.cloned();
    let mut noi = vec![];
    if loai == "tk" { for (cot, l, o_ten) in NOI { if let Some(Some(v)) = o.remove(cot) { noi.push((cot, l, o_ten, v)); } } }
    // Mật khẩu mail mà dòng không ghi mail: điền vào mail kênh đang nối; không có mail nào thì báo, không bỏ im lặng.
    let mail_le = match mk_mail {
        Some(p) if !noi.iter().any(|n| n.0 == "mail") => {
            let m = match &san { Some(id) => k.doc(id, "mail")?.filter(|m| song.contains(m)), None => None };
            Some((m.context("có mật khẩu mail nhưng thiếu địa chỉ mail")?, p))
        }
        _ => None,
    };

    // Hồ sơ có sẵn: so hết đã rồi mới ghi. Liên kết tới hồ sơ đã xoá coi như trống, nên nối lại được.
    let mut dien = false;
    if let Some(id) = &san {
        let mut khac = vec![];
        let mut con = vec![];
        for n in noi {
            match k.doc(id, n.0)?.filter(|x| song.contains(x)) {
                Some(dang) if tra.noi(n.1, &n.3) != Some(&dang) => khac.push(n.0.to_string()),
                dang => con.push((n, dang.is_none())),
            }
        }
        let (them, k2) = so_o(k, id, &o)?;
        khac.extend(k2);
        let khac_nguoi = khac.iter().any(|c| DINH_DANH.contains(&c.as_str()) && !(loai == "tk" && c == "ten"));
        kq.khac.extend(khac.into_iter().map(|o| Khac { ten: goi.clone(), loai: loai.into(), o }));
        if khac_nguoi { kq.bo_qua.push(goi); return Ok(()); }
        for (n, trong) in con {
            let dich = noi_toi(k, &n, d, tra, song, kq, &mut dien)?;
            if trong { luu(k, Some(id), loai, &O::from([(n.0.into(), Some(dich))]))?; dien = true; }
        }
        if let Some((m, p)) = &mail_le { let ten = k.doc(m, "dia_chi")?.unwrap_or_default(); dien_mk_mail(k, m, &ten, p, kq, &mut dien)?; }
        if !them.is_empty() { luu(k, Some(id), loai, &them)?; for (c, v) in &them { if let Some(v) = v { tra.them(loai, c, v, id); } } dien = true; }
        if dien { kq.bo_sung += 1 } else { kq.bo_qua.push(goi) }
        return Ok(());
    }
    for n in noi { let id = noi_toi(k, &n, d, tra, song, kq, &mut dien)?; o.insert(n.0.into(), Some(id)); }
    if loai == "tk" { o.entry("trang_thai".into()).or_insert(Some("dang_dung".into())); }
    let id = luu(k, None, loai, &o)?;
    for (c, v) in [("username", user), ("ten", ten), ("dia_chi", dc), ("ma_may", ma)] { if let Some(v) = v { tra.them(loai, c, &v, &id); } }
    song.insert(id);
    kq.them += 1;
    Ok(())
}
/// Mã hồ sơ của một liên kết ghi bằng tên, chưa có thì tạo. Mail thì điền luôn mật khẩu mail nếu đang trống.
fn noi_toi(k: &mut Kho, (cot, l, o_ten, v): &(&str, &str, &str, String), d: &BTreeMap<String, String>, tra: &mut Tra, song: &mut HashSet<String>, kq: &mut KetQuaNhap, dien: &mut bool) -> Result<String> {
    let id = match tra.noi(l, v) { Some(id) => id.clone(), None => {
        let id = luu(k, None, l, &O::from([(o_ten.to_string(), Some(v.clone()))]))?;
        song.insert(id.clone()); tra.them(l, o_ten, v, &id); id
    } };
    if let (&"mail", Some(p)) = (cot, d.get("mat_khau_mail").filter(|p| !p.is_empty())) {
        dien_mk_mail(k, &id, v.trim(), p, kq, dien)?;
    }
    Ok(id)
}
fn dien_mk_mail(k: &mut Kho, id: &str, ten: &str, p: &str, kq: &mut KetQuaNhap, dien: &mut bool) -> Result<()> {
    let (them, khac) = so_o(k, id, &O::from([("mat_khau".into(), Some(p.to_string()))]))?;
    kq.khac.extend(khac.into_iter().map(|o| Khac { ten: ten.into(), loai: "mail".into(), o }));
    if !them.is_empty() { luu(k, Some(id), "mail", &them)?; *dien = true; }
    Ok(())
}

/// Kết nối Hotmail hoặc Gmail xong: gắn token vào mail có sẵn cùng địa chỉ, chưa có thì tạo.
pub fn gan_mail(k: &mut Kho, dia_chi: &str, client_id: &str, token: &str) -> Result<String> {
    let dc = dia_chi.to_lowercase();
    let id = match danh_sach(k)?.into_iter().find(|b| b.loai == "mail" && !b.xoa && b.o.get("dia_chi") == Some(&dc)) {
        Some(b) => b.id,
        None => luu(k, None, "mail", &BTreeMap::from([("dia_chi".into(), Some(dc))]))?,
    };
    // Gmail ghi ở ô riêng: bản 0.2.0 ở máy kia thấy thiếu client_id thì dừng, không gửi nhầm token Google sang Microsoft.
    let (ms, gg) = if la_gmail(client_id) { (None, Some(client_id)) } else { (Some(client_id), None) };
    k.ghi_nhieu(&id, &[("client_id", ms), ("google_id", gg), ("refresh_token", Some(token))])?;
    Ok(id)
}
/// Thấy thư của mail này về qua một Gmail thì ghi lại, để danh sách không báo "Chưa kết nối". Đã đúng thì không ghi thêm.
fn gan_nhan_qua(k: &mut Kho, mail: &str, gmail: &str) -> Result<()> {
    if mail == gmail || k.doc(mail, "nhan_qua")?.as_deref() == Some(gmail) { return Ok(()); }
    k.ghi_nhieu(mail, &[("nhan_qua", Some(gmail))]).map(|_| ())
}
/// Mã ứng dụng của Google luôn có đuôi này; của Microsoft thì không.
pub fn la_gmail(client_id: &str) -> bool { client_id.ends_with(".apps.googleusercontent.com") }
/// Bỏ kết nối nhận mã. Thư trong hộp thư không bị đụng tới. Chỉ bỏ token: xoá cả mã ứng dụng thì máy kia vừa kết nối lại sẽ thiếu nó sau khi đồng bộ.
pub fn ngat_mail(k: &mut Kho, id: &str) -> Result<()> { ensure!(loai_cua(id)?.0 == "mail", "không phải mail"); k.ghi_nhieu(id, &[("refresh_token", None)]).map(|_| ()) }

/// Gmail bỏ qua dấu chấm trong tên: chu.ga@gmail.com và chuga@gmail.com là một hộp thư.
fn hop_gmail(d: &str) -> String { match d.split_once('@') { Some((t, "gmail.com" | "googlemail.com")) => format!("{}@gmail.com", t.replace('.', "")), _ => d.into() } }
/// Một mã vừa về Gmail. `mail` = hồ sơ mail mà thư gửi tới, trống nếu địa chỉ chưa có trong sổ.
#[derive(Serialize, Clone, Debug)]
pub struct MaMoi { pub ma: String, pub nguoi_gui: String, pub tieu_de: String, pub luc: String, pub chac: bool, pub mail: Option<String>, pub dia_chi: String }

/// Lọc mã trong thư Gmail và tìm xem thư vốn gửi tới mail nào trong sổ.
pub fn nhan_gmail(k: &mut Kho, gmail: &str, ds: &[Thu]) -> Result<Vec<MaMoi>> {
    if ds.is_empty() { return Ok(vec![]); }
    let mail: HashMap<String, String> = danh_sach(k)?.into_iter().filter(|b| b.loai == "mail" && !b.xoa).filter_map(|mut b| Some((b.o.remove("dia_chi")?, b.id))).collect();
    let cua_gmail = k.doc(gmail, "dia_chi")?.unwrap_or_default();
    let mut ra = vec![];
    for t in ds {
        // Chuyển tiếp của Outlook giữ nguyên người nhận gốc; quy tắc "Forward" thì đổi người gửi thành Hotmail đó.
        let den = t.den.iter().find_map(|d| mail.get_key_value(d).filter(|x| x.1 != gmail));
        let mut ma = if co_noi_toi_ma(t) { loc_ma(t) } else { vec![] };
        // Thư rõ là gửi mã mà không số nào đứng gần chữ "mã": vẫn đưa ra (ghi là chưa chắc), không bỏ im lặng.
        if ma.iter().any(|u| u.gan) || !la_thu_ma(t) { ma.retain(|u| u.gan); }
        if ma.iter().any(|u| u.chac) { ma.retain(|u| u.chac); }
        ma.truncate(4);
        let hop = den.or_else(|| mail.get_key_value(&t.nguoi_gui).filter(|x| x.1 != gmail && !ma.is_empty()));
        if let Some((_, id)) = hop { gan_nhan_qua(k, id, gmail)?; }
        // Không khớp hồ sơ nào: thư gửi thẳng cho Gmail này thì là của Gmail, còn lại nêu địa chỉ lạ.
        let (id, dc) = match hop {
            Some((d, id)) => (Some(id.clone()), d.clone()),
            None => match t.den.first().filter(|_| !t.den.iter().any(|d| hop_gmail(d) == hop_gmail(&cua_gmail))) { Some(d) => (None, d.clone()), None => (Some(gmail.to_string()), cua_gmail.clone()) },
        };
        ra.extend(ma.into_iter().map(|u| MaMoi { ma: u.ma, nguoi_gui: u.nguoi_gui, tieu_de: u.tieu_de, luc: u.luc, chac: u.chac, mail: id.clone(), dia_chi: dc.clone() }));
    }
    Ok(ra)
}
