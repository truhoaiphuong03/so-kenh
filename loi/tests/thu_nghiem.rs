use anyhow::{bail, Result};
use loi::{dang_nhap::*, ket::*, kho::*, thu::*};
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::{cell::{Cell, RefCell}, collections::BTreeMap, io::{Read, Write}, net::{TcpListener, TcpStream}, path::PathBuf, time::Duration};

struct Tam(PathBuf);
impl Tam { fn moi() -> Self { let p = std::env::temp_dir().join(format!("sk-{}", uuid::Uuid::now_v7())); std::fs::create_dir_all(&p).unwrap(); Tam(p) } }
impl Drop for Tam { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

/// Kho xa trong RAM; `hong` = tải lên xong nhưng app chết trước khi kịp ghi nhận.
#[derive(Default)]
struct Xa { tep: RefCell<BTreeMap<String, Vec<u8>>>, hong: Cell<bool> }
impl KhoXa for Xa {
    fn liet_ke(&self) -> Result<Vec<String>> { Ok(self.tep.borrow().keys().cloned().collect()) }
    fn tai(&self, t: &str) -> Result<Vec<u8>> { Ok(self.tep.borrow()[t].clone()) }
    fn dang(&self, t: &str, d: &[u8]) -> Result<()> {
        if let Some(cu) = self.tep.borrow().get(t) { assert!(cu == d, "gói đã đăng không được đổi nội dung"); }
        self.tep.borrow_mut().insert(t.into(), d.into());
        if self.hong.replace(false) { bail!("rớt mạng") }
        Ok(())
    }
}

#[test]
fn ket_mo_bang_mat_khau_va_ma_khoi_phuc() {
    let (ck, dek, ma) = ChiaKhoa::tao("mat khau thu 123").unwrap();
    assert_eq!(ck.mo_bang_mat_khau("mat khau thu 123").unwrap(), dek);
    assert_eq!(ck.mo_bang_ma(&ma.to_lowercase().replace('-', " ")).unwrap(), dek);
    assert!(ck.mo_bang_mat_khau("mat khau thu 124").is_err());
    let g = ma_hoa(&dek, b"a", b"x");
    assert!(giai_ma(&dek, b"b", &g).is_err());
}

#[test]
fn tep_du_lieu_khong_lo_chu_ro_va_can_dung_khoa() {
    let t = Tam::moi();
    let f = t.0.join("a.db");
    let k = ngau_nhien::<32>();
    let mut kho = Kho::mo(&f, k).unwrap();
    kho.ghi("tiktok/1", "mat_khau", Some("BIMATRATDEDOTHAY")).unwrap();
    // Đọc cả WAL lúc đang mở.
    for e in std::fs::read_dir(&t.0).unwrap() {
        let b = std::fs::read(e.unwrap().path()).unwrap();
        assert!(!b.windows(16).any(|w| w == b"BIMATRATDEDOTHAY") && !b.starts_with(b"SQLite format 3"));
    }
    drop(kho);
    assert!(Kho::mo(&f, ngau_nhien::<32>()).is_err());
    assert_eq!(Kho::mo(&f, k).unwrap().doc("tiktok/1", "mat_khau").unwrap().as_deref(), Some("BIMATRATDEDOTHAY"));
}

#[test]
fn mat_khau_sua_trung_thi_hoi_va_ghi_lai_la_xong() {
    let t = Tam::moi(); let k = ngau_nhien(); let xa = Xa::default();
    let mut a = Kho::mo(&t.0.join("a"), k).unwrap(); let mut b = Kho::mo(&t.0.join("b"), k).unwrap();
    a.ghi("t", "mk", Some("goc")).unwrap(); a.dong_bo(&xa).unwrap(); b.dong_bo(&xa).unwrap();
    a.ghi("t", "mk", Some("tu-mac")).unwrap(); b.ghi("t", "mk", Some("tu-win")).unwrap();
    for _ in 0..2 { a.dong_bo(&xa).unwrap(); b.dong_bo(&xa).unwrap(); }
    assert_eq!(a.trung("t", "mk").unwrap().len(), 2);
    assert_eq!(a.trung("t", "mk").unwrap(), b.trung("t", "mk").unwrap());
    b.ghi("t", "mk", Some("tu-mac")).unwrap(); b.dong_bo(&xa).unwrap(); a.dong_bo(&xa).unwrap();
    assert!(a.trung("t", "mk").unwrap().is_empty() && a.doc("t", "mk").unwrap().as_deref() == Some("tu-mac"));
}

#[test]
fn ba_may_ngau_nhien_luon_ra_cung_ket_qua() {
    for hat in 0..25u64 {
        let mut r = StdRng::seed_from_u64(hat);
        let t = Tam::moi(); let k = ngau_nhien(); let xa = Xa::default();
        let duong: Vec<_> = (0..3).map(|i| t.0.join(i.to_string())).collect();
        let mut may: Vec<_> = duong.iter().map(|p| Kho::mo(p, k).unwrap()).collect();
        let mut so_ghi = 0;
        for buoc in 0..120u64 {
            let i = r.gen_range(0..3);
            match r.gen_range(0..10) {
                0..=6 => {
                    // Đồng hồ mỗi máy lệch nhau tới 2 giờ.
                    let ms = 1_800_000_000_000 + buoc * 1000 + i as u64 * 3_600_000;
                    let v = format!("{i}-{buoc}");
                    may[i].ghi_luc(ms, &format!("t{}", r.gen_range(0..4)), "o", (r.gen_range(0..8) > 0).then_some(&v)).unwrap(); so_ghi += 1;
                }
                7..=8 => { xa.hong.set(r.gen_bool(0.3)); let _ = may[i].dong_bo(&xa); xa.hong.set(false); }
                _ => { may[i] = Kho::mo(&duong[(i + 1) % 3], k).unwrap(); let j = (i + 1) % 3; may[j] = Kho::mo(&duong[j], k).unwrap(); may[i] = Kho::mo(&duong[i], k).unwrap(); }
            }
        }
        for _ in 0..2 { for m in &mut may { m.dong_bo(&xa).unwrap(); } }
        let kq: Vec<_> = may.iter().map(|m| m.tat_ca().unwrap()).collect();
        assert!(so_ghi > 0 && !kq[0].is_empty());
        assert_eq!(kq[0], kq[1], "hạt {hat}"); assert_eq!(kq[1], kq[2], "hạt {hat}");
        // Máy mới tinh chỉ có các gói cũng phải ra y hệt.
        let mut moi = Kho::mo(&t.0.join("moi"), k).unwrap(); let (_, n) = moi.dong_bo(&xa).unwrap();
        assert_eq!(n, so_ghi, "mất thay đổi, hạt {hat}"); assert_eq!(moi.tat_ca().unwrap(), kq[0]);
    }
}

#[test]
fn goi_bi_sua_thi_tu_choi() {
    let t = Tam::moi(); let k = ngau_nhien(); let xa = Xa::default();
    let mut a = Kho::mo(&t.0.join("a"), k).unwrap(); let mut b = Kho::mo(&t.0.join("b"), k).unwrap();
    a.ghi("t", "o", Some("1")).unwrap(); a.dong_bo(&xa).unwrap();
    *xa.tep.borrow_mut().values_mut().next().unwrap().last_mut().unwrap() ^= 1;
    assert!(b.dong_bo(&xa).is_err()); assert_eq!(b.doc("t", "o").unwrap(), None);
}

fn thu(td: &str, nd: &str) -> Thu { Thu { nguoi_gui: "x@y".into(), tieu_de: td.into(), noi_dung: nd.into(), luc: "2026-12-23T00:00:00Z".into(), den: vec![] } }

#[test]
fn loc_dung_ma_otp() {
    // Thư mẫu tự soạn, chưa phải thư TikTok thật.
    let mot = |td: &str, nd: &str| { let v = loc_ma(&thu(td, nd)); assert!(v[0].chac, "{v:?}"); v[0].ma.clone() };
    assert_eq!(mot("482913 is your verification code", "Enter 482913. Expires in 10 minutes. © 2026 TikTok, 5800 Bristol"), "482913");
    assert_eq!(mot("Mã xác minh", "<style>.a{color:#123456}</style><p>Mã xác minh của bạn là <b>077 104</b></p><a href=\"https://t.co/999999\">x</a>"), "077104");
    assert!(loc_ma(&thu("Khuyến mãi", "Gọi 0912 345 678, giảm 5000000đ, đơn #123456")).is_empty());
    assert!(loc_ma(&thu("code", "code 111111 or code 222222")).iter().all(|u| !u.chac));
}

#[test]
fn dang_nhap_pkce_voi_may_chu_gia() {
    let sv = TcpListener::bind("127.0.0.1:0").unwrap();
    let cong = sv.local_addr().unwrap().port();
    let may_chu = std::thread::spawn(move || {
        let (mut s, _) = sv.accept().unwrap(); let mut y = String::new(); let mut b = [0u8; 4096];
        while !y.contains("code_verifier=") { let n = s.read(&mut b).unwrap(); y.push_str(&String::from_utf8_lossy(&b[..n])); }
        let j = r#"{"access_token":"A","refresh_token":"R","expires_in":3600}"#;
        write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{j}", j.len()).unwrap(); y
    });
    let mut n = google(); n.token = format!("http://127.0.0.1:{cong}/token");
    let t = dang_nhap(&n, "cid", Some("sec"), |u| {
        let u = url::Url::parse(u)?; let q: BTreeMap<_, _> = u.query_pairs().into_owned().collect();
        assert_eq!(q["code_challenge_method"], "S256");
        let ve = url::Url::parse(&q["redirect_uri"])?; let st = q["state"].clone();
        std::thread::spawn(move || for d in ["/?code=GIA&state=sai".to_string(), format!("/?code=THAT&state={st}")] {
            let mut s = TcpStream::connect(("127.0.0.1", ve.port().unwrap())).unwrap();
            write!(s, "GET {d} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap(); let _ = s.read_to_string(&mut String::new());
        });
        Ok(())
    }, Duration::from_secs(10)).unwrap();
    assert_eq!(t.lam_moi.as_deref(), Some("R"));
    assert!(may_chu.join().unwrap().contains("code=THAT"));
}

fn chep(a: &std::path::Path, b: &std::path::Path) { std::fs::copy(a, b).unwrap(); }

#[test]
fn khoi_phuc_ban_sao_luu_khong_mat_thay_doi() {
    let t = Tam::moi(); let k = ngau_nhien(); let xa = Xa::default(); let (fa, luu) = (t.0.join("a"), t.0.join("luu"));
    let mut a = Kho::mo(&fa, k).unwrap(); let mut b = Kho::mo(&t.0.join("b"), k).unwrap();
    a.ghi("t", "1", Some("x")).unwrap(); a.dong_bo(&xa).unwrap(); drop(a); chep(&fa, &luu);
    let mut a = Kho::mo(&fa, k).unwrap(); a.ghi("t", "2", Some("sau-sao-luu")).unwrap(); a.dong_bo(&xa).unwrap(); drop(a);
    // Máy hỏng, khôi phục bản cũ rồi sửa tiếp.
    for d in ["a-wal", "a-shm"] { let _ = std::fs::remove_file(t.0.join(d)); }
    chep(&luu, &fa);
    let mut a = Kho::mo(&fa, k).unwrap(); a.ghi("t", "3", Some("sau-khoi-phuc")).unwrap();
    a.dong_bo(&xa).unwrap(); b.dong_bo(&xa).unwrap(); a.dong_bo(&xa).unwrap();
    assert_eq!(a.doc("t", "2").unwrap().as_deref(), Some("sau-sao-luu"), "máy khôi phục phải lấy lại phần đã gửi");
    assert_eq!(b.doc("t", "3").unwrap().as_deref(), Some("sau-khoi-phuc"), "máy kia phải nhận phần sửa sau khôi phục");
    assert_eq!(a.tat_ca().unwrap(), b.tat_ca().unwrap());
}

#[test]
fn chep_ca_thu_muc_sang_may_khac_van_dong_bo() {
    let t = Tam::moi(); let k = ngau_nhien(); let xa = Xa::default(); let (fa, fb) = (t.0.join("a"), t.0.join("b"));
    let mut a = Kho::mo(&fa, k).unwrap(); a.ghi_luc(9_000_000_000_000, "t", "0", Some("dong ho sai")).unwrap(); drop(a); chep(&fa, &fb);
    let mut a = Kho::mo(&fa, k).unwrap(); let mut b = Kho::mo(&fb, k).unwrap();
    a.ghi("t", "a", Some("A")).unwrap(); b.ghi("t", "b", Some("B")).unwrap();
    for _ in 0..2 { a.dong_bo(&xa).unwrap(); b.dong_bo(&xa).unwrap(); }
    assert_eq!(a.tat_ca().unwrap().len(), 3); assert_eq!(a.tat_ca().unwrap(), b.tat_ca().unwrap());
}

#[test]
fn mot_goi_hong_khong_chan_goi_lanh() {
    let t = Tam::moi(); let k = ngau_nhien(); let xa = Xa::default();
    let mut a = Kho::mo(&t.0.join("a"), k).unwrap(); let mut b = Kho::mo(&t.0.join("b"), k).unwrap();
    a.ghi("t", "1", Some("1")).unwrap(); a.dong_bo(&xa).unwrap();
    *xa.tep.borrow_mut().values_mut().next().unwrap().last_mut().unwrap() ^= 1;
    std::thread::sleep(Duration::from_millis(3));
    a.ghi("t", "2", Some("2")).unwrap(); a.dong_bo(&xa).unwrap();
    assert!(b.dong_bo(&xa).is_err(), "vẫn phải báo lỗi");
    assert_eq!(b.doc("t", "2").unwrap().as_deref(), Some("2"));
}

#[test]
fn xoa_nham_tren_drive_thi_tu_gui_lai() {
    let t = Tam::moi(); let k = ngau_nhien(); let xa = Xa::default();
    let mut a = Kho::mo(&t.0.join("a"), k).unwrap(); let mut b = Kho::mo(&t.0.join("b"), k).unwrap();
    a.ghi("t", "1", Some("1")).unwrap(); a.dong_bo(&xa).unwrap(); xa.tep.borrow_mut().clear();
    a.dong_bo(&xa).unwrap(); assert_eq!(b.dong_bo(&xa).unwrap().1, 1);
    // Ổn định: không gửi lại mãi.
    for _ in 0..3 { assert_eq!(a.dong_bo(&xa).unwrap(), (0, 0)); assert_eq!(b.dong_bo(&xa).unwrap(), (0, 0)); }
}

#[test]
fn nang_cau_truc_giu_du_lieu_va_loi_thi_quay_lai() {
    let t = Tam::moi(); let k = ngau_nhien(); let f = t.0.join("kho.db"); let luu = t.0.join("sao-luu");
    let mut a = Kho::mo(&f, k).unwrap(); a.ghi("t", "o", Some("quy-gia-0123456789")).unwrap(); drop(a);
    let hong: Vec<&str> = [NANG_CAP, &["CREATE TABLE moi(x); INSERT INTO khong_co VALUES(1);"]].concat();
    assert!(Kho::mo_voi(&f, k, &hong).err().unwrap().to_string().contains("dữ liệu cũ vẫn nguyên"));
    assert_eq!(Kho::mo(&f, k).unwrap().doc("t", "o").unwrap().as_deref(), Some("quy-gia-0123456789"), "nâng hỏng thì bản cũ vẫn mở được");
    let tot: Vec<&str> = [NANG_CAP, &["CREATE TABLE moi(x)"]].concat();
    assert_eq!(Kho::mo_voi(&f, k, &tot).unwrap().doc("t", "o").unwrap().as_deref(), Some("quy-gia-0123456789"));
    assert!(Kho::mo(&f, k).err().unwrap().to_string().contains("app mới hơn"), "app cũ không được đụng dữ liệu mới");
    let ds: Vec<_> = std::fs::read_dir(&luu).unwrap().map(|e| e.unwrap().path()).collect();
    assert_eq!(ds.len(), 2);
    for d in &ds {
        let b = std::fs::read(d).unwrap(); assert!(!b.starts_with(b"SQLite format 3") && !b.windows(18).any(|w| w == b"quy-gia-0123456789"), "bản sao lưu phải được mã hoá");
        assert!(Kho::mo(d, ngau_nhien()).is_err());
        assert_eq!(Kho::mo(d, k).unwrap().doc("t", "o").unwrap().as_deref(), Some("quy-gia-0123456789"));
    }
    let a = Kho::mo_voi(&f, k, &tot).unwrap();
    for _ in 0..10 { a.sao_luu("thu").unwrap(); std::thread::sleep(Duration::from_millis(2)); }
    assert_eq!(std::fs::read_dir(&luu).unwrap().filter(|e| e.as_ref().unwrap().path().extension().is_some_and(|x| x == "db")).count(), 7);
}

#[test]
fn doi_mat_khau_chinh_roi_may_kia_nhan_theo() {
    let (ck, dek, ma) = ChiaKhoa::tao("mat khau thu 123").unwrap(); let goc = serde_json::to_vec(&ck).unwrap();
    assert!(ChiaKhoa::doi(&goc, &dek, Some("ngan"), false, 1000).is_err());
    let (moi, m) = ChiaKhoa::doi(&goc, &dek, Some("mat khau moi 456"), false, 1000).unwrap(); assert!(m.is_none());
    let c = ChiaKhoa::doc(&moi).unwrap();
    assert!(c.mo_bang_mat_khau("mat khau moi 456").unwrap() == dek && c.mo_bang_ma(&ma).unwrap() == dek && c.mo_bang_mat_khau("mat khau thu 123").is_err());
    // Đồng hồ chạy lùi thì bản đổi sau vẫn mới hơn.
    let (moi2, m2) = ChiaKhoa::doi(&moi, &dek, None, true, 500).unwrap(); let c2 = ChiaKhoa::doc(&moi2).unwrap(); let m2 = m2.unwrap();
    assert!(c2.gio().1 > c.gio().1 && c2.mo_bang_ma(&m2).unwrap() == dek && c2.mo_bang_ma(&ma).is_err() && c2.mo_bang_mat_khau("mat khau moi 456").unwrap() == dek);

    let xa = Xa::default(); let nhan = |may: &[u8]| dong_bo_khoa(&xa, may, &dek).unwrap();
    assert_eq!(nhan(&goc), None); assert_eq!(nhan(&moi), None);
    let n = nhan(&goc).unwrap(); assert!(n.tep == moi && n.mat_khau && !n.ma, "máy kia phải nhận bản mới");
    assert_eq!(xa.tep.borrow()[TEP_KHOA], goc, "tệp gốc giữ nguyên để bản app cũ vẫn đồng bộ được");
    assert_eq!(nhan(&moi2), None); let n = nhan(&moi).unwrap(); assert!(n.tep == moi2 && !n.mat_khau && n.ma);
    let mo_xa = |chu: &str, ma: bool| mo_tu_xa(&xa, chu, ma).unwrap().unwrap().map(|x| x.1);
    assert!(mo_xa("mat khau moi 456", false) == Some(dek) && mo_xa(&m2, true) == Some(dek) && mo_xa("mat khau thu 123", false).is_none() && mo_xa(&ma, true).is_none());
    assert!(mo_tu_xa(&Xa::default(), "x", false).unwrap().is_none());
    // Sổ khác, hoặc tệp bị sửa trên Drive thì từ chối.
    let (k2, d2, _) = ChiaKhoa::tao("mot quyen so khac").unwrap(); let khac = serde_json::to_vec(&k2).unwrap();
    assert!(dong_bo_khoa(&xa, &khac, &d2).is_err());
    let mut gia: serde_json::Value = serde_json::from_slice(&moi2).unwrap(); gia["doi"]["mk"] = 9_999_999.into(); gia["mat_khau"] = serde_json::to_value(&k2).unwrap()["mat_khau"].clone();
    xa.tep.borrow_mut().insert("chia-khoa-0000009999999-0000000000000-aa.json".into(), serde_json::to_vec(&gia).unwrap());
    assert!(dong_bo_khoa(&xa, &moi2, &dek).is_err());
}

#[test]
fn doi_mat_khau_mot_may_doi_ma_may_kia_thi_giu_ca_hai() {
    let (ck, dek, ma0) = ChiaKhoa::tao("mat khau thu 123").unwrap(); let goc = serde_json::to_vec(&ck).unwrap();
    // Thử cả hai thứ tự: đổi mật khẩu trước hoặc sau khi máy kia tạo mã.
    for (l_mk, l_ma) in [(1000, 2000), (2000, 1000), (1000, 1000)] {
        let xa = Xa::default(); let (mut mac, mut win) = (goc.clone(), goc.clone());
        let dong = |may: &mut Vec<u8>| { if let Some(n) = dong_bo_khoa(&xa, may, &dek).unwrap() { *may = n.tep; } };
        dong(&mut mac); dong(&mut win);
        mac = ChiaKhoa::doi(&mac, &dek, Some("mat khau moi 456"), false, l_mk).unwrap().0;
        let (w, ma) = ChiaKhoa::doi(&win, &dek, None, true, l_ma).unwrap(); win = w; let ma = ma.unwrap();
        for _ in 0..2 { dong(&mut mac); dong(&mut win); }
        assert_eq!(mac, win); let c = ChiaKhoa::doc(&mac).unwrap();
        assert!(c.mo_bang_mat_khau("mat khau moi 456").is_ok() && c.mo_bang_ma(&ma).is_ok() && c.mo_bang_mat_khau("mat khau thu 123").is_err() && c.mo_bang_ma(&ma0).is_err());
        assert!(mo_tu_xa(&xa, &ma, true).unwrap().unwrap().is_some() && mo_tu_xa(&xa, "mat khau moi 456", false).unwrap().unwrap().is_some());
    }
    // Hai máy cùng đổi mật khẩu, trùng cả giờ: phải hoà về một bản.
    let xa = Xa::default(); let (mut a, mut b) = (goc.clone(), goc.clone());
    a = ChiaKhoa::doi(&a, &dek, Some("mat khau may mac"), false, 5000).unwrap().0; b = ChiaKhoa::doi(&b, &dek, Some("mat khau may win"), false, 5000).unwrap().0;
    for _ in 0..3 { for may in [&mut a, &mut b] { if let Some(n) = dong_bo_khoa(&xa, may, &dek).unwrap() { *may = n.tep; } } }
    assert_eq!(a, b);
    // Đã đổi khoá từ trước rồi mới nối Drive: tệp gốc cũng phải có mặt cho app bản cũ.
    let xa = Xa::default(); dong_bo_khoa(&xa, &a, &dek).unwrap(); assert!(xa.tep.borrow().contains_key(TEP_KHOA));
}

#[test]
fn tep_so_mang_sang_may_khac_va_gop_hai_chieu() {
    let t = Tam::moi(); let (ck, k, _) = ChiaKhoa::tao("mat khau thu 123").unwrap(); let ck = serde_json::to_vec(&ck).unwrap();
    let (tam, f) = (t.0.join("nhap.tam"), t.0.join("so.sokenh"));
    let mut a = Kho::mo(&t.0.join("a"), k).unwrap();
    a.ghi("t", "mk", Some("BIMATRATDEDOTHAY")).unwrap(); a.ghi_cuc_bo("google", "TOKENRIENGCUAMAY").unwrap();
    loi::tep::dong(&a, &ck, &tam, &f).unwrap();
    let tho = std::fs::read(&f).unwrap(); assert!(!tam.exists() && !tho.windows(16).any(|w| w == b"BIMATRATDEDOTHAY" || w == b"TOKENRIENGCUAMAY"));
    let (c, db) = loi::tep::mo(&f).unwrap(); assert_eq!(c, ck);
    std::fs::write(t.0.join("b"), &db).unwrap(); let mut b = Kho::mo(&t.0.join("b"), k).unwrap();
    assert!(b.doc("t", "mk").unwrap().as_deref() == Some("BIMATRATDEDOTHAY") && b.thiet_bi != a.thiet_bi && b.doc_cuc_bo("google").unwrap().is_none());
    // Mỗi máy sửa một ít rồi gộp qua lại: ra cùng kết quả, gộp lần hai không thêm gì.
    a.ghi("t", "ten", Some("a")).unwrap(); b.ghi("t", "sdt", Some("b")).unwrap();
    loi::tep::dong(&b, &ck, &tam, &f).unwrap(); std::fs::write(&tam, loi::tep::mo(&f).unwrap().1).unwrap();
    assert_eq!(a.gop(&tam).unwrap(), 1); assert_eq!(a.gop(&tam).unwrap(), 0);
    loi::tep::dong(&a, &ck, &tam, &f).unwrap(); std::fs::write(&tam, loi::tep::mo(&f).unwrap().1).unwrap();
    assert_eq!(b.gop(&tam).unwrap(), 1); assert_eq!(a.tat_ca().unwrap(), b.tat_ca().unwrap());
    // Gộp bằng tệp rồi vẫn đồng bộ Drive được, máy thứ ba nhận đủ.
    let xa = Xa::default(); a.dong_bo(&xa).unwrap(); b.dong_bo(&xa).unwrap();
    let mut c = Kho::mo(&t.0.join("c"), k).unwrap(); c.dong_bo(&xa).unwrap(); assert_eq!(c.tat_ca().unwrap(), a.tat_ca().unwrap());
    // Sổ khác, tệp lạ, tệp cụt.
    let mut la = Kho::mo(&t.0.join("la"), ngau_nhien()).unwrap(); assert!(la.gop(&tam).unwrap_err().to_string().contains("sổ khác"));
    std::fs::write(&f, b"xin chao").unwrap(); assert!(loi::tep::mo(&f).is_err());
    std::fs::write(&f, &tho[..20]).unwrap(); assert!(loi::tep::mo(&f).is_err());
    // Một bit sai giữa tệp cũng phải thấy ngay; kho hỏng thì soát ra.
    let mut sai = tho.clone(); let giua = sai.len() / 2; sai[giua] ^= 1; std::fs::write(&f, &sai).unwrap(); assert!(loi::tep::mo(&f).unwrap_err().to_string().contains("hỏng"));
    assert!(Kho::kiem_tep(&tam, &k).is_ok()); let mut b = std::fs::read(&tam).unwrap(); let n = b.len(); b[n - 2000] ^= 1; std::fs::write(&tam, &b).unwrap(); assert!(Kho::kiem_tep(&tam, &k).is_err());
    assert!(std::fs::read_dir(&t.0).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with("sokenh.tam")));
}

#[test]
fn sao_luu_giu_ca_tuan_va_thang() {
    let ngay = |n: u64| 1_800_000_000_000 + n * 86_400_000;
    let ds: Vec<u64> = (0..200).map(ngay).collect();
    let g = giu_sao_luu(&ds);
    assert!((193..200).all(|n| g.contains(&ngay(n))), "7 bản mới nhất");
    assert!(g.len() <= 17 && g.iter().any(|x| *x < ngay(100)), "vẫn còn bản của mấy tháng trước");
    assert_eq!(giu_sao_luu(&ds[..3]).len(), 3);
}

#[test]
fn loc_ma_trong_thu_web_va_thu_chuyen_tiep() {
    let ma = |td: &str, nd: &str| loc_ma(&thu(td, nd)).into_iter().filter(|u| u.gan).map(|u| (u.ma, u.chac)).collect::<Vec<_>>();
    let mot = |m: &str| vec![(m.to_string(), true)];
    // Thẻ lồng nhau, thụt dòng dài.
    assert_eq!(ma("TikTok", &format!("<p>Your code is</p>{}<h1>482913</h1>", "\r\n                    <tr>".repeat(8))), mot("482913"));
    // Số ở dòng sau, hay số phút ngay sau mã, không bị ghép vào mã.
    for x in ["Mã của bạn là 482913<br>10 phút nữa hết hạn", "Mã của bạn là 482913 10 phút", "Mã: 482&nbsp;913", "Mã: 482-913", "Code: 4 8 2 9 1 3"] { assert_eq!(ma("", x), mot("482913"), "{x}"); }
    // Ngày giờ trong phần đầu của thư chuyển tiếp.
    assert_eq!(ma("FW: TikTok", "Sent: Thursday, December 24, 2026 10:15 AM\nSubject: Your verification code\n\n482913"), mot("482913"));
    for x in ["Mã giao dịch 73519284, số tiền 500.000", "ZIP code 94043", "Mã đơn hàng 550123", "Gọi 0912 345678 để lấy mã", "Mã giảm giá trị 550,000 đồng"] { assert!(ma("", x).iter().all(|m| !m.1), "{x}: {:?}", ma("", x)); }
    assert!(ma("", "Mã giao dịch 73519284").is_empty()); assert!(ma("", "ZIP code 94043").is_empty());
    // Bảng màu và chú thích ẩn không sinh mã giả.
    assert_eq!(ma("", "<!--[if mso]> code 777777 <![endif]--><td style='color:#123456'>Your code</td><td>482913</td>"), mot("482913"));
    // Số nhà, mã bưu chính ở chân thư không thay chỗ mã thật; mã trông như năm vẫn nhận khi đứng ngay sau "code is".
    assert_eq!(ma("Your code", "Your code is 2048\nMicrosoft, Redmond, WA 98052"), mot("2048"));
    assert_eq!(ma("Your code", "<b>482</b> <b>913</b><p>Redmond, WA 98052</p>"), mot("482913"));
    assert_eq!(ma("Your code", "<td>4</td><td>8</td><td>2</td><td>9</td><td>1</td><td>3</td><p>1601 Willow Road</p>"), mot("482913"));
    assert_eq!(ma("", "Mã đăng nhập Facebook của bạn: 1983 4512"), mot("19834512"));
    for x in ["Mã OTP 482913 24/12/2026 10:15", "Mã OTP 482913 550.000 VND"] { assert_eq!(ma("", x), mot("482913"), "{x}"); }
    let v = ma("Xác nhận giao dịch", "Mã giao dịch: 98213455\nMã OTP: 482913"); assert_eq!(v[0], ("482913".into(), true), "{v:?}");
    let noi = |td: &str, nd: &str| co_noi_toi_ma(&thu(td, nd));
    for x in ["Mã GD 98213455", "Mã số đơn hàng 98213455", "Transaction code: 98213455", "Booking code 98213455", "Nhập mã NOEL giảm 50000 cho đơn 200000"] { assert!(!noi("Giao dịch thành công", x), "{x}"); }
    for x in ["Your TikTok code is 482913", "Mã OTP 482913", "Mã xác nhận: 482913", "482913 is your verification code", "Use code 482913 to log in with your one-time code"] { assert!(noi("Hi", x), "{x}"); }
    // Số hỗ trợ sau câu "không chia sẻ mã" không được thay chỗ mã.
    for x in ["Mã OTP của Quý khách\n482913\nVui lòng không cung cấp mã này cho bất kỳ ai. Hotline: 1900 9247", "Mã xác minh của bạn\n482913\nKhông chia sẻ mã này với bất kỳ ai. Tổng đài: 19001221",
        "Your code\n482913\nDon't share this code. Need help? User ID: 7284913", "Mã yêu cầu: 73519284\nMã xác minh\n482913", "482913\nDon't share this code with anyone.", "Mã đặt lại mật khẩu của bạn là 482913", "Không chia sẻ mã 482913 với bất kỳ ai"] { assert_eq!(ma("TikTok", x), mot("482913"), "{x}"); }
    assert_eq!(ma("482913 là mã xác minh Shopee của bạn", "Nhập 482913. Không chia sẻ mã này với bất kỳ ai. Hotline: 19001221"), mot("482913"));
    for x in ["TK 0071000123456 +500,000 VND. Không cung cấp mật khẩu, mã OTP cho bất kỳ ai. Hotline 1900 9247", "Số dư 5,000,000 VND. Không cung cấp mã OTP cho bất kỳ ai. CSKH: 1900 2200"] { assert!(ma("Thông báo biến động số dư", x).is_empty(), "{x}: {:?}", ma("", x)); }
    // Chữ có dấu viết bằng ký hiệu HTML; link dính liền ô chứa mã.
    let kh = "<p>M&#227; x&#xE1;c minh c&#7911;a b&#7841;n l&agrave;: 482913</p>"; assert_eq!(ma("TikTok", kh), mot("482913")); assert!(noi("TikTok", kh));
    assert_eq!(ma("Verify your account", "<td>Enter this code at https://www.tiktok.com/verify</td><td>482913</td><td>Thanks</td>"), mot("482913"));
    // Thư toàn số không làm app khựng.
    let dai: String = (100_000..200_000).map(|i| format!("{i} \n")).collect(); let luc = std::time::Instant::now(); ma("Your code", &dai); assert!(luc.elapsed().as_secs() < 5, "{:?}", luc.elapsed());
}
