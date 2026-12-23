//! Kho SQLCipher + nhật ký thay đổi. Hai máy trao đổi "gói" đã mã hoá, không chép tệp CSDL.
use crate::ket::{giai_ma, ma_hoa, ngau_nhien, Khoa};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ThayDoi {
    /// Đồng hồ lai: "<mili giây 13 số>-<đếm 6 số>-<thiết bị>-<ngẫu nhiên>", so sánh được như chuỗi.
    pub hlc: String,
    pub ban_ghi: String,
    pub o: String,
    pub gia_tri: Option<String>,
    /// Các thay đổi mà máy đã thấy ở ô này khi sửa; nhờ nó mà biết hai máy sửa trùng.
    pub goc: Vec<String>,
}

/// Giá trị đang có hiệu lực của một ô. `trung` = hai máy sửa khác nhau, chưa chọn.
pub struct GiaTri { pub ban_ghi: String, pub o: String, pub gia_tri: Option<String>, pub trung: bool, pub hlc: String }

pub trait KhoXa {
    fn liet_ke(&self) -> Result<Vec<String>>;
    fn tai(&self, ten: &str) -> Result<Vec<u8>>;
    /// Đăng lại cùng tên, cùng nội dung phải an toàn.
    fn dang(&self, ten: &str, du_lieu: &[u8]) -> Result<()>;
}

pub struct Kho { db: Connection, khoa: Khoa, tep: PathBuf, pub thiet_bi: String }

/// Mỗi phần tử nâng cấu trúc lên một bậc (lưu ở user_version). Chỉ thêm vào cuối, không sửa bậc đã phát hành.
pub const NANG_CAP: &[&str] = &[
    "CREATE TABLE IF NOT EXISTS cuc_bo(k TEXT PRIMARY KEY, v TEXT NOT NULL);
     CREATE TABLE IF NOT EXISTS nhat_ky(hlc TEXT PRIMARY KEY, ban_ghi TEXT NOT NULL, o TEXT NOT NULL, gia_tri TEXT, goc TEXT NOT NULL, cho_gui INTEGER NOT NULL);
     CREATE INDEX IF NOT EXISTS nk_o ON nhat_ky(ban_ghi, o, hlc);
     CREATE INDEX IF NOT EXISTS nk_gui ON nhat_ky(cho_gui) WHERE cho_gui=1;
     CREATE TABLE IF NOT EXISTS goi_gui(ten TEXT PRIMARY KEY, du_lieu BLOB NOT NULL);
     CREATE TABLE IF NOT EXISTS goi_nhan(ten TEXT PRIMARY KEY);",
];
const GIU_SAO_LUU: usize = 7;

fn nang_cap(db: &mut Connection, tep: &Path, buoc: &[&str]) -> Result<()> {
    let co: usize = db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?.try_into()?;
    ensure!(co <= buoc.len(), "dữ liệu do app mới hơn tạo ra, hãy cập nhật app này");
    if co == buoc.len() { return Ok(()); }
    if co > 0 { sao_luu(db, tep, &format!("truoc-bac-{}", co + 1))?; }
    // Tất cả các bậc trong một giao dịch: lỗi giữa chừng thì dữ liệu giữ nguyên như cũ.
    let tx = db.transaction()?;
    for (i, sql) in buoc.iter().enumerate().skip(co) { tx.execute_batch(sql).with_context(|| format!("nâng cấu trúc dữ liệu lên bậc {} không được, dữ liệu cũ vẫn nguyên", i + 1))?; }
    tx.pragma_update(None, "user_version", buoc.len() as i64)?;
    Ok(tx.commit()?)
}

/// Chép kho (vẫn mã hoá cùng khoá) vào thư mục sao-luu cạnh kho, giữ 7 bản mới nhất.
fn sao_luu(db: &Connection, tep: &Path, ly_do: &str) -> Result<PathBuf> {
    let muc = tep.parent().context("thiếu thư mục")?.join("sao-luu");
    std::fs::create_dir_all(&muc)?;
    let f = muc.join(format!("{:013}-{ly_do}.db", bay_gio()));
    db.execute("VACUUM INTO ?1", [f.to_str().context("đường dẫn lạ")?]).context("không sao lưu được")?;
    let mut ds: Vec<_> = std::fs::read_dir(&muc)?.filter_map(|e| Some(e.ok()?.path())).filter(|p| p.extension().is_some_and(|e| e == "db")).collect();
    ds.sort();
    for cu in ds.iter().rev().skip(GIU_SAO_LUU) { let _ = std::fs::remove_file(cu); }
    Ok(f)
}

const PHIEN_BAN_GOI: u32 = 1;
#[derive(Serialize, Deserialize)]
struct Goi { phien_ban: u32, thay_doi: Vec<ThayDoi> }

fn bay_gio() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 }

impl Kho {
    /// Chỉ dùng để cất vào kho mật khẩu của hệ điều hành.
    pub fn khoa(&self) -> &Khoa { &self.khoa }
    pub fn mo(tep: &Path, khoa: Khoa) -> Result<Self> { Self::mo_voi(tep, khoa, NANG_CAP) }
    /// `buoc` tách ra để kiểm thử nâng cấp cấu trúc.
    pub fn mo_voi(tep: &Path, khoa: Khoa, buoc: &[&str]) -> Result<Self> {
        let mut db = Connection::open(tep)?;
        let hex: String = khoa.iter().map(|b| format!("{b:02x}")).collect();
        db.pragma_update(None, "key", format!("x'{hex}'"))?;
        let v: String = db.query_row("PRAGMA cipher_version", [], |r| r.get(0)).context("bản SQLite này không có mã hoá")?;
        ensure!(!v.is_empty(), "không có SQLCipher");
        db.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(())).context("sai khoá hoặc tệp dữ liệu hỏng")?;
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;")?;
        nang_cap(&mut db, tep, buoc)?;
        let mut k = Kho { db, khoa, tep: tep.into(), thiet_bi: String::new() };
        k.thiet_bi = match k.doc_cuc_bo("thiet_bi")? {
            Some(t) => t,
            None => { let t = uuid::Uuid::now_v7().simple().to_string(); k.ghi_cuc_bo("thiet_bi", &t)?; t }
        };
        Ok(k)
    }

    pub fn sao_luu(&self, ly_do: &str) -> Result<PathBuf> { sao_luu(&self.db, &self.tep, ly_do) }

    /// Dữ liệu riêng của máy này, không đồng bộ (token Google, số thứ tự gói...).
    pub fn doc_cuc_bo(&self, k: &str) -> Result<Option<String>> {
        Ok(self.db.query_row("SELECT v FROM cuc_bo WHERE k=?1", [k], |r| r.get(0)).optional()?)
    }
    pub fn ghi_cuc_bo(&self, k: &str, v: &str) -> Result<()> {
        self.db.execute("INSERT INTO cuc_bo VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v=?2", [k, v])?;
        Ok(())
    }

    pub fn ghi(&mut self, ban_ghi: &str, o: &str, gia_tri: Option<&str>) -> Result<()> { self.ghi_luc(bay_gio(), ban_ghi, o, gia_tri) }

    /// Ghi nhiều ô của một bản ghi: được cả hoặc không gì cả. Ô không đổi thì bỏ qua, trừ khi đang trùng (ghi lại là chọn xong).
    pub fn ghi_nhieu(&mut self, ban_ghi: &str, o: &[(&str, Option<&str>)]) -> Result<usize> {
        self.tron_goi(|k| {
            let mut n = 0;
            for (o, v) in o {
                let d = k.dau(ban_ghi, o)?;
                if d.len() <= 1 && d.first().and_then(|x| x.1.as_deref()) == *v { continue; }
                k.chen(bay_gio(), ban_ghi, o, *v)?;
                n += 1;
            }
            Ok(n)
        })
    }

    /// Gộp nhiều lần ghi vào một giao dịch (nhập danh sách): lỗi giữa chừng thì không ghi gì.
    pub fn tron_goi<T>(&mut self, f: impl FnOnce(&mut Kho) -> Result<T>) -> Result<T> {
        self.db.execute_batch("SAVEPOINT tron_goi")?;
        let r = f(self);
        self.db.execute_batch(if r.is_ok() { "RELEASE tron_goi" } else { "ROLLBACK TO tron_goi; RELEASE tron_goi" })?;
        r
    }

    /// Tách giờ ra để kiểm thử lệch đồng hồ.
    pub fn ghi_luc(&mut self, ms: u64, ban_ghi: &str, o: &str, gia_tri: Option<&str>) -> Result<()> { self.chen(ms, ban_ghi, o, gia_tri) }

    fn chen(&self, ms: u64, ban_ghi: &str, o: &str, gia_tri: Option<&str>) -> Result<()> {
        let goc: Vec<String> = self.dau(ban_ghi, o)?.into_iter().map(|t| t.0).collect();
        let cuoi: Option<String> = self.db.query_row("SELECT max(hlc) FROM nhat_ky", [], |r| r.get(0))?;
        let (mut m, mut dem) = (ms, 0u32);
        if let Some(c) = cuoi {
            let (cm, cd): (u64, u32) = (c[..13].parse()?, c[14..20].parse()?);
            if cm >= ms { m = cm; dem = cd + 1; }
            if dem > 999_999 { m += 1; dem = 0; }
        }
        let hlc = format!("{m:013}-{dem:06}-{}-{:08x}", self.thiet_bi, u32::from_le_bytes(ngau_nhien()));
        self.db.execute("INSERT INTO nhat_ky VALUES(?1,?2,?3,?4,?5,1)", params![hlc, ban_ghi, o, gia_tri, serde_json::to_string(&goc)?])?;
        Ok(())
    }

    /// Các thay đổi mới nhất chưa bị thay đổi nào khác "nhìn thấy". Hơn 1 = hai máy sửa trùng.
    fn dau(&self, ban_ghi: &str, o: &str) -> Result<Vec<(String, Option<String>)>> {
        let mut s = self.db.prepare_cached("SELECT hlc, gia_tri, goc FROM nhat_ky WHERE ban_ghi=?1 AND o=?2 ORDER BY hlc DESC")?;
        let ds: Vec<(String, Option<String>, String)> = s.query_map([ban_ghi, o], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Result<_, _>>()?;
        let mut da_thay = HashSet::new();
        for d in &ds { da_thay.extend(serde_json::from_str::<Vec<String>>(&d.2)?); }
        Ok(ds.into_iter().filter(|d| !da_thay.contains(&d.0)).map(|d| (d.0, d.1)).collect())
    }

    pub fn doc(&self, ban_ghi: &str, o: &str) -> Result<Option<String>> { Ok(self.dau(ban_ghi, o)?.into_iter().next().and_then(|d| d.1)) }

    /// Các giá trị đang tranh nhau (mới nhất trước); rỗng nếu không trùng. Ghi lại ô là giải quyết xong.
    pub fn trung(&self, ban_ghi: &str, o: &str) -> Result<Vec<Option<String>>> {
        let d = self.dau(ban_ghi, o)?;
        let khac: HashSet<_> = d.iter().map(|x| &x.1).collect();
        Ok(if khac.len() > 1 { d.into_iter().map(|x| x.1).collect() } else { vec![] })
    }

    pub fn tat_ca(&self) -> Result<Vec<(String, String, Option<String>)>> { Ok(self.hien_tai()?.into_iter().map(|g| (g.ban_ghi, g.o, g.gia_tri)).collect()) }

    /// Mọi ô đang có hiệu lực, đọc nhật ký đúng một lượt.
    pub fn hien_tai(&self) -> Result<Vec<GiaTri>> {
        type Dong = (String, String, String, Option<String>, String);
        let mut s = self.db.prepare("SELECT ban_ghi, o, hlc, gia_tri, goc FROM nhat_ky ORDER BY ban_ghi, o, hlc DESC")?;
        let ds: Vec<Dong> = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?.collect::<Result<_, _>>()?;
        let mut ra = vec![];
        for nhom in ds.chunk_by(|x, y| x.0 == y.0 && x.1 == y.1) {
            let mut da_thay = HashSet::new();
            for d in nhom { da_thay.extend(serde_json::from_str::<Vec<String>>(&d.4)?); }
            let dau: Vec<&Dong> = nhom.iter().filter(|d| !da_thay.contains(&d.2)).collect();
            if let Some(d) = dau.first() {
                ra.push(GiaTri { ban_ghi: d.0.clone(), o: d.1.clone(), gia_tri: d.3.clone(), trung: dau.iter().any(|x| x.3 != d.3), hlc: d.2.clone() });
            }
        }
        Ok(ra)
    }

    /// Nhật ký mới nhất trước. `truoc` = mã thay đổi cuối của trang trước.
    pub fn lich_su(&self, ban_ghi: Option<&str>, truoc: Option<&str>, so_dong: u32) -> Result<Vec<ThayDoi>> {
        let mut s = self.db.prepare("SELECT hlc,ban_ghi,o,gia_tri FROM nhat_ky WHERE (?1 IS NULL OR ban_ghi=?1) AND (?2 IS NULL OR hlc<?2) ORDER BY hlc DESC LIMIT ?3")?;
        let r = s.query_map(params![ban_ghi, truoc, so_dong], |r| Ok(ThayDoi { hlc: r.get(0)?, ban_ghi: r.get(1)?, o: r.get(2)?, gia_tri: r.get(3)?, goc: vec![] }))?.collect::<Result<_, _>>()?;
        Ok(r)
    }
    pub fn thay_doi(&self, hlc: &str) -> Result<ThayDoi> {
        self.db.query_row("SELECT hlc,ban_ghi,o,gia_tri FROM nhat_ky WHERE hlc=?1", [hlc], |r| Ok(ThayDoi { hlc: r.get(0)?, ban_ghi: r.get(1)?, o: r.get(2)?, gia_tri: r.get(3)?, goc: vec![] })).optional()?.context("không thấy thay đổi này")
    }

    /// Đóng gói thay đổi chờ gửi. Gói được lưu trước khi tải lên, nên tắt ngang rồi gửi lại vẫn y nguyên nội dung.
    fn dong_goi(&mut self) -> Result<()> {
        let khoa = self.khoa;
        let tx = self.db.transaction()?;
        let ds: Vec<ThayDoi> = {
            let mut s = tx.prepare("SELECT hlc,ban_ghi,o,gia_tri,goc FROM nhat_ky WHERE cho_gui=1 ORDER BY hlc")?;
            let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get::<_, String>(4)?)))?.collect::<Result<Vec<_>, _>>()?;
            r.into_iter().map(|(hlc, ban_ghi, o, gia_tri, g)| Ok(ThayDoi { hlc, ban_ghi, o, gia_tri, goc: serde_json::from_str(&g)? })).collect::<Result<_>>()?
        };
        if ds.is_empty() { return Ok(()); }
        // Tên không dùng số thứ tự: bản sao lưu cũ hoặc máy chép sang sẽ đếm trùng số.
        let ten = format!("{}-{}.goi", self.thiet_bi, uuid::Uuid::now_v7().simple());
        let ma = ma_hoa(&khoa, ten.as_bytes(), &serde_json::to_vec(&Goi { phien_ban: PHIEN_BAN_GOI, thay_doi: ds })?);
        tx.execute("INSERT INTO goi_gui VALUES(?1,?2)", params![ten, ma])?;
        tx.execute("INSERT INTO goi_nhan VALUES(?1)", [&ten])?;
        tx.execute("UPDATE nhat_ky SET cho_gui=0 WHERE cho_gui=1", [])?;
        tx.commit()?;
        Ok(())
    }

    fn nhan_goi(&mut self, ten: &str, du_lieu: &[u8]) -> Result<usize> {
        let ro = giai_ma(&self.khoa, ten.as_bytes(), du_lieu).with_context(|| format!("gói {ten}"))?;
        // Đọc phiên bản trước: gói của app mới hơn có thể có cấu trúc lạ.
        let v: serde_json::Value = serde_json::from_slice(&ro)?;
        ensure!(v["phien_ban"] == PHIEN_BAN_GOI, "máy kia dùng app mới hơn, hãy cập nhật app này");
        let g: Goi = serde_json::from_value(v)?;
        let tx = self.db.transaction()?;
        let mut n = 0;
        for t in &g.thay_doi {
            let b = t.hlc.as_bytes();
            ensure!(b.len() > 21 && b.is_ascii() && b[13] == b'-' && b[20] == b'-' && b[..13].iter().chain(&b[14..20]).all(u8::is_ascii_digit), "dấu thời gian hỏng trong gói {ten}");
            n += tx.execute("INSERT OR IGNORE INTO nhat_ky VALUES(?1,?2,?3,?4,?5,0)", params![t.hlc, t.ban_ghi, t.o, t.gia_tri, serde_json::to_string(&t.goc)?])?;
        }
        tx.execute("INSERT OR IGNORE INTO goi_nhan VALUES(?1)", [ten])?;
        tx.commit()?;
        Ok(n)
    }

    pub fn dong_bo(&mut self, xa: &dyn KhoXa) -> Result<(usize, usize)> { dong_bo_voi(xa, &mut |f| f(self)) }

    /// Từ danh sách tên trên kho xa: (gói cần gửi, tên gói cần tải).
    fn chuan_bi(&mut self, ten_xa: &[String]) -> Result<(Vec<(String, Vec<u8>)>, Vec<String>)> {
        self.bu_goi_mat(&ten_xa.iter().map(String::as_str).collect())?;
        self.dong_goi()?;
        let cho = self.db.prepare("SELECT ten,du_lieu FROM goi_gui ORDER BY ten")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
        let da = self.goi_da_biet()?;
        // Không bỏ qua gói mang tên máy này: sau khi khôi phục bản sao lưu, đó là phần cần lấy lại.
        Ok((cho, ten_xa.iter().filter(|t| t.ends_with(".goi") && !da.contains(*t)).cloned().collect()))
    }

    fn goi_da_biet(&self) -> Result<HashSet<String>> {
        Ok(self.db.prepare("SELECT ten FROM goi_nhan")?.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?)
    }

    /// Gói đã biết mà kho xa không còn (bị xoá trên Drive): gửi lại toàn bộ nhật ký, vì máy khác có thể chưa kịp nhận.
    fn bu_goi_mat(&mut self, ten_xa: &HashSet<&str>) -> Result<()> {
        let cho: HashSet<String> = self.db.prepare("SELECT ten FROM goi_gui")?.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
        let mat: Vec<String> = self.goi_da_biet()?.into_iter().filter(|t| !cho.contains(t) && !ten_xa.contains(t.as_str())).collect();
        if mat.is_empty() { return Ok(()); }
        let tx = self.db.transaction()?;
        for t in &mat { tx.execute("DELETE FROM goi_nhan WHERE ten=?1", [t])?; }
        tx.execute("UPDATE nhat_ky SET cho_gui=1", [])?;
        tx.commit()?;
        Ok(())
    }
}

type Viec<'a> = &'a mut dyn FnMut(&mut Kho) -> Result<()>;

/// Đồng bộ mà chỉ chạm vào kho qua `voi`, từng lúc ngắn; lúc chờ mạng thì app vẫn đọc, ghi được.
/// Trả về (số gói gửi, số thay đổi nhận). Gói hỏng không chặn gói lành, nhưng vẫn báo lỗi ở cuối.
/// Mỗi lúc chỉ được chạy một lượt cho một kho.
pub fn dong_bo_voi(xa: &dyn KhoXa, voi: &mut dyn FnMut(Viec) -> Result<()>) -> Result<(usize, usize)> {
    let ten_xa = xa.liet_ke()?;
    let (mut gui, mut tai) = (vec![], vec![]);
    voi(&mut |k| { (gui, tai) = k.chuan_bi(&ten_xa)?; Ok(()) })?;
    for (ten, d) in &gui {
        xa.dang(ten, d)?;
        voi(&mut |k| { k.db.execute("DELETE FROM goi_gui WHERE ten=?1", [ten])?; Ok(()) })?;
    }
    let (mut nhan, mut hong) = (0, vec![]);
    for ten in &tai {
        let d = xa.tai(ten)?;
        voi(&mut |k| { match k.nhan_goi(ten, &d) { Ok(n) => nhan += n, Err(e) => hong.push(format!("{e:#}")) } Ok(()) })?;
    }
    ensure!(hong.is_empty(), "{} gói không đọc được (các gói khác đã nhận): {}", hong.len(), hong[0]);
    Ok((gui.len(), nhan))
}
