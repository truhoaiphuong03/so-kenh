//! Máy chủ Drive và Graph giả: kiểm đường đi của mã, không thay cho lần thử với tài khoản thật.
use loi::{drive::Drive, ket::ngau_nhien, kho::*, thu::*};
use serde_json::{json, Value};
use std::{io::{BufRead, BufReader, Read, Write}, net::TcpListener, sync::{Arc, Mutex}, time::{Duration, Instant}};

struct Tep { id: String, ten: String, cha: String, thu_muc: bool, rac: bool, nhan: bool, du_lieu: Vec<u8> }
#[derive(Default)]
struct Dia { tep: Vec<Tep>, so_trang: usize }
type Tra = (u16, Vec<u8>, String);

/// Mở máy chủ; hàm nhận (phương thức, url, thân) và trả (mã, thân, giờ Date).
fn may_chu(xu: impl Fn(&str, &url::Url, &[u8]) -> Tra + Send + Sync + 'static) -> String {
    let n = TcpListener::bind("127.0.0.1:0").unwrap();
    let goc = format!("http://{}", n.local_addr().unwrap());
    let xu = Arc::new(xu);
    std::thread::spawn(move || for s in n.incoming() {
        let (Ok(mut s), xu) = (s, xu.clone()) else { continue };
        std::thread::spawn(move || {
            let mut r = BufReader::new(s.try_clone().unwrap());
            let (mut dau, mut dai, mut quyen) = (String::new(), 0, false);
            r.read_line(&mut dau).unwrap();
            loop {
                let mut d = String::new(); r.read_line(&mut d).unwrap(); let d = d.trim().to_lowercase();
                if d.is_empty() { break }
                if let Some(x) = d.strip_prefix("content-length:") { dai = x.trim().parse().unwrap() }
                quyen |= d == "authorization: bearer tok";
            }
            let mut than = vec![0; dai]; r.read_exact(&mut than).unwrap();
            let mut p = dau.split(' '); let (pt, duong) = (p.next().unwrap(), p.next().unwrap());
            let (ma, b, gio) = if quyen { xu(pt, &url::Url::parse(&format!("http://x{duong}")).unwrap(), &than) } else { (401, b"{}".to_vec(), String::new()) };
            write!(s, "HTTP/1.1 {ma} X\r\nDate: {gio}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", b.len()).unwrap(); s.write_all(&b).unwrap();
        });
    });
    goc
}
fn tim(u: &url::Url, k: &str) -> Option<String> { u.query_pairs().find(|p| p.0 == k).map(|p| p.1.into_owned()) }

fn drive_gia(dia: Arc<Mutex<Dia>>) -> String {
    may_chu(move |pt, u, than| {
        let mut d = dia.lock().unwrap(); let gio = "Wed, 01 Jan 2020 00:00:00 GMT".to_string();
        let v: Value = if pt == "GET" && u.path() == "/drive/v3/files" {
            let q = tim(u, "q").unwrap(); assert!(q.contains("trashed=false"));
            let cha = q.strip_prefix('\'').map(|x| x.split('\'').next().unwrap().to_string());
            let ds: Vec<_> = d.tep.iter().filter(|t| !t.rac && match &cha { Some(c) => &t.cha == c, None => t.thu_muc && t.nhan }).map(|t| json!({"id": t.id, "name": t.ten})).collect();
            // Mỗi trang 2 tệp để buộc đi qua nhiều trang.
            let i: usize = tim(u, "pageToken").map_or(0, |s| s.parse().unwrap()); d.so_trang += 1;
            let mut v = json!({"files": ds.iter().skip(i).take(2).collect::<Vec<_>>()});
            if i + 2 < ds.len() { v["nextPageToken"] = json!((i + 2).to_string()); } v
        } else if pt == "GET" {
            let id = u.path().rsplit('/').next().unwrap(); assert_eq!(tim(u, "alt").as_deref(), Some("media"));
            return (200, d.tep.iter().find(|t| t.id == id).unwrap().du_lieu.clone(), gio);
        } else {
            let id = format!("id{}", d.tep.len());
            let t = if u.path().starts_with("/upload/") {
                let cat = |b: &[u8], m: &[u8]| b.windows(m.len()).position(|w| w == m).unwrap();
                let ranh = than[..cat(than, b"\r\n")].to_vec();
                let a = cat(than, b"\r\n\r\n") + 4; let b = a + cat(&than[a..], b"\r\n--"); let m: Value = serde_json::from_slice(&than[a..b]).unwrap();
                let c = b + cat(&than[b..], b"\r\n\r\n") + 4; let mut het = b"\r\n".to_vec(); het.extend(&ranh); het.extend(b"--"); assert!(than.ends_with(&het));
                Tep { id: id.clone(), ten: m["name"].as_str().unwrap().into(), cha: m["parents"][0].as_str().unwrap().into(), thu_muc: false, rac: false, nhan: false, du_lieu: than[c..than.len() - het.len()].into() }
            } else {
                let m: Value = serde_json::from_slice(than).unwrap();
                Tep { id: id.clone(), ten: m["name"].as_str().unwrap().into(), cha: "root".into(), thu_muc: true, rac: false, nhan: m["appProperties"]["sokenh"] == "kho", du_lieu: vec![] }
            };
            d.tep.push(t); json!({"id": id})
        };
        (200, v.to_string().into_bytes(), gio)
    })
}

struct Tam(std::path::PathBuf);
impl Tam { fn moi() -> Self { let p = std::env::temp_dir().join(format!("skg-{}", uuid::Uuid::now_v7())); std::fs::create_dir_all(&p).unwrap(); Tam(p) } }
impl Drop for Tam { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

#[test]
fn drive_hai_may_nhieu_trang_doi_ten_va_xoa_thu_muc() {
    let dia = Arc::new(Mutex::new(Dia::default())); let goc = drive_gia(dia.clone()); let mo = || Drive::mo_tai(&goc, "tok", "So Kenh").unwrap();
    let t = Tam::moi(); let k = ngau_nhien();
    let mut a = Kho::mo(&t.0.join("a"), k).unwrap(); let mut b = Kho::mo(&t.0.join("b"), k).unwrap();
    for i in 0..5 { a.ghi("t", &i.to_string(), Some("v")).unwrap(); a.dong_bo(&mo()).unwrap(); }
    assert_eq!(b.dong_bo(&mo()).unwrap(), (0, 5)); assert!(dia.lock().unwrap().so_trang > 15);
    dia.lock().unwrap().tep[0].ten = "Owner đổi tên".into();
    b.ghi("t", "6", Some("v")).unwrap(); b.dong_bo(&mo()).unwrap(); assert_eq!(a.dong_bo(&mo()).unwrap(), (0, 1));
    assert_eq!(dia.lock().unwrap().tep.iter().filter(|t| t.thu_muc).count(), 1);
    dia.lock().unwrap().tep[0].rac = true;
    a.dong_bo(&mo()).unwrap(); let mut c = Kho::mo(&t.0.join("c"), k).unwrap(); c.dong_bo(&mo()).unwrap();
    assert_eq!(c.tat_ca().unwrap(), a.tat_ca().unwrap()); assert_eq!(c.tat_ca().unwrap().len(), 6);
    assert!(mo().lech_gio() > 86_400, "phải thấy giờ lệch");
    assert!(Drive::mo_tai(&goc, "sai", "x").err().unwrap().to_string().contains("401"));
}

#[test]
fn dang_dong_bo_van_ghi_duoc() {
    struct Cham<'a>(&'a Mutex<Kho>); // Trong lúc "chờ mạng", kho phải đang được thả ra.
    impl KhoXa for Cham<'_> {
        fn liet_ke(&self) -> anyhow::Result<Vec<String>> { self.0.try_lock().expect("đang giữ kho").ghi("t", "luc-liet-ke", Some("1")) .map(|_| vec![]) }
        fn tai(&self, _: &str) -> anyhow::Result<Vec<u8>> { unreachable!() }
        fn dang(&self, _: &str, _: &[u8]) -> anyhow::Result<()> { self.0.try_lock().expect("đang giữ kho").ghi("t", "luc-dang", Some("2")) }
    }
    let t = Tam::moi(); let m = Mutex::new(Kho::mo(&t.0.join("a"), ngau_nhien()).unwrap());
    let ra = dong_bo_voi(&Cham(&m), &mut |f| f(&mut m.lock().unwrap())).unwrap();
    assert_eq!(ra.0, 1); assert_eq!(m.lock().unwrap().doc("t", "luc-dang").unwrap().as_deref(), Some("2"));
}

#[test]
fn hotmail_ma_nam_trong_thu_rac_sau_khi_mang_loi() {
    let lan = Arc::new(Mutex::new(0)); let l = lan.clone();
    let goc = may_chu(move |_, u, _| {
        assert_eq!(tim(u, "$filter").as_deref(), Some("receivedDateTime ge 2026-12-23T00:00:00Z"));
        let mut n = l.lock().unwrap(); *n += 1;
        if *n <= 2 { return (429, br#"{"error":{"code":"TooManyRequests"}}"#.to_vec(), String::new()); }
        let thu = |td: &str, nd: &str| json!({"subject": td, "from": {"emailAddress": {"address": "a@b"}}, "receivedDateTime": "2026-12-23T00:01:00Z", "body": {"content": nd}});
        let v = if u.path().contains("/junkemail/") && *n > 4 { vec![thu("TikTok", "Your verification code is 482913")] } else if u.path().contains("/inbox/") { vec![thu("Đơn hàng", "Tổng 7 món, kho 55512")] } else { vec![] };
        (200, json!({"value": v}).to_string().into_bytes(), String::new())
    });
    let lay = || thu_moi(&goc, "tok", "2026-12-23T00:00:00Z");
    let het = Instant::now() + Duration::from_secs(20);
    let ds = cho(lay, |_| false, het, |_| true).unwrap();
    assert_eq!((ds[0].ma.as_str(), ds[0].chac), ("482913", true));
    // Lần chờ sau không trả lại mã cũ.
    let ds = cho(lay, |u| u.ma == "482913", Instant::now(), |_| true).unwrap();
    assert!(ds.iter().all(|u| !u.chac));
    // Lỗi liên tục thì báo, không chờ mãi.
    assert!(cho(|| thu_moi(&goc, "sai", "x"), |_| false, het, |_| true).unwrap_err().to_string().contains("401"));
}

#[test]
fn gmail_nhan_ma_chuyen_tiep_va_biet_cua_mail_nao() {
    use base64::{engine::general_purpose::URL_SAFE as B64, Engine};
    let goc = may_chu(|_, u, _| {
        let tra = |v: Value| (200, v.to_string().into_bytes(), String::new());
        let thu = |dau: &[(&str, &str)], kieu: &str, nd: &str| tra(json!({"internalDate": "1782260000000", "payload": {"mimeType": "multipart/alternative",
            "headers": dau.iter().map(|(a, b)| json!({"name": a, "value": b})).collect::<Vec<_>>(), "parts": [{"mimeType": kieu, "filename": "", "body": {"data": B64.encode(nd)}},
            {"mimeType": "text/plain", "filename": "hoa-don.txt", "body": {"data": B64.encode("code 999999")}}]}}));
        match u.path() {
            "/profile" => tra(json!({"emailAddress": "Chu@Gmail.com"})),
            "/messages" => { assert_eq!(tim(u, "includeSpamTrash").as_deref(), Some("true")); assert!(tim(u, "q").unwrap().starts_with("after:1782259000 ")); tra(json!({"messages": [{"id": "a"}, {"id": "b"}, {"id": "c"}, {"id": "d"}, {"id": "mat"}, {"id": "cu"}]})) }
            // Chuyển tiếp của Outlook: người nhận gốc còn nguyên.
            "/messages/a" => thu(&[("from", "\"TikTok\" <no-reply@TikTok.com>"), ("To", "Ga1@hotmail.com"), ("Subject", "482913 is your verification code")], "text/html", "<style>p{color:#111111}</style><p>Your code is <b>482913</b></p>"),
            // Chỉ còn dấu vết ở Return-Path.
            "/messages/b" => thu(&[("From", "x@tiktok.com"), ("To", "nhom@noi-khac.com"), ("Return-Path", "<ga2+SRS=aB/c=Yz=tiktok.com=x@hotmail.com>"), ("Subject", "Mã xác minh")], "text/plain", "Mã xác minh của bạn là 771204"),
            // Thư gửi thẳng cho Gmail, và thư không có mã.
            "/messages/c" => thu(&[("From", "g@x.com"), ("To", "chu@gmail.com"), ("Subject", "Login")], "text/plain", "Security code: 5512"),
            "/messages/d" => thu(&[("From", "shop@x.com"), ("To", "chu@gmail.com"), ("Subject", "Đơn hàng")], "text/plain", "Tổng 550123 cho 3 món"),
            "/messages/mat" => (404, b"{}".to_vec(), String::new()),
            p => panic!("không được gọi {p}"),
        }
    });
    assert_eq!(dia_chi_gmail(&goc, "tok").unwrap(), "chu@gmail.com");
    let (ds, du) = gmail_moi(&goc, "tok", 1782259000, |i| i == "cu").unwrap(); assert!(du);
    assert_eq!(ds.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["a", "b", "c", "d"]);
    assert_eq!((ds[0].1.nguoi_gui.as_str(), ds[0].1.den[0].as_str()), ("no-reply@tiktok.com", "ga1@hotmail.com"));
    assert!(gmail_moi(&goc, "sai", 1, |_| false).err().unwrap().to_string().contains("401"));

    let t = Tam::moi(); let mut k = Kho::mo(&t.0.join("k.db"), ngau_nhien()).unwrap();
    use loi::so::*;
    let m = |k: &mut Kho, d: &str| luu(k, None, "mail", &O::from([("dia_chi".into(), Some(d.into()))])).unwrap();
    let (m1, m2) = (m(&mut k, "ga1@hotmail.com"), m(&mut k, "ga2@hotmail.com"));
    let g = gan_mail(&mut k, "chu@gmail.com", "1-a.apps.googleusercontent.com", "token-kin").unwrap();
    let thu: Vec<Thu> = ds.into_iter().map(|x| x.1).collect();
    let ma = nhan_gmail(&mut k, &g, &thu).unwrap();
    assert_eq!(ma.iter().map(|x| (x.ma.as_str(), x.mail.clone().unwrap(), x.chac)).collect::<Vec<_>>(), [("482913", m1.clone(), true), ("771204", m2, true), ("5512", g.clone(), true)]);
    let xem = |k: &Kho, id: &str| danh_sach(k).unwrap().into_iter().find(|b| b.id == id).unwrap();
    assert_eq!(xem(&k, &m1).nhan_qua.as_deref(), Some(g.as_str())); assert!(xem(&k, &g).gmail && xem(&k, &g).nhan_qua.is_none());
    // Lượt sau không ghi thêm vào lịch sử; ô nội bộ không lộ ra ngoài.
    let truoc = k.lich_su(None, None, 500).unwrap().len(); nhan_gmail(&mut k, &g, &thu).unwrap(); assert_eq!(k.lich_su(None, None, 500).unwrap().len(), truoc);
    assert!(lich_su(&k, None, None).unwrap().iter().all(|d| d.o == "dia_chi")); assert!(bi_mat(&k, &g, "refresh_token").is_err());
    assert!(!serde_json::to_string(&danh_sach(&k).unwrap()).unwrap().contains("token-kin"));
    // Hotmail chưa có trong sổ: nêu địa chỉ, không đoán. Quy tắc "Forward" đổi người gửi thành Hotmail.
    let la = Thu { nguoi_gui: "x@y.com".into(), tieu_de: "code 123987".into(), den: vec!["la@hotmail.com".into()], ..Default::default() };
    let chuyen = Thu { nguoi_gui: "ga1@hotmail.com".into(), tieu_de: "FW: code 654321".into(), den: vec!["chu@gmail.com".into()], ..Default::default() };
    let ma = nhan_gmail(&mut k, &g, &[la, chuyen]).unwrap();
    assert_eq!((ma[0].mail.clone(), ma[0].dia_chi.as_str(), ma[1].mail.clone()), (None, "la@hotmail.com", Some(m1)));
    ngat_mail(&mut k, &g).unwrap(); assert!(!xem(&k, &g).ket_noi);
}
