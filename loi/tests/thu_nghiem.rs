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

fn thu(td: &str, nd: &str) -> Thu { Thu { nguoi_gui: "x@y".into(), tieu_de: td.into(), noi_dung: nd.into(), luc: "2026-12-23T00:00:00Z".into() } }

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
