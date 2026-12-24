//! Gọi đúng các lệnh thật qua cầu nối của Tauri, chỉ thay cửa sổ bằng cửa sổ giả.
use super::*;
use tauri::{ipc::{CallbackFn, InvokeBody, InvokeResponseBody}, test::*, webview::InvokeRequest, WebviewWindow};

fn cua_so() -> WebviewWindow<MockRuntime> {
    // Thư mục dữ liệu nằm dưới HOME: trỏ sang chỗ tạm để không đụng dữ liệu thật của máy.
    let nha = std::env::temp_dir().join(format!("sk-app-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&nha); std::fs::create_dir_all(&nha).unwrap();
    std::env::set_var("HOME", &nha);
    let app = gan_lenh(mock_builder()).build(mock_context(noop_assets())).unwrap();
    assert!(thu_muc(app.handle()).unwrap().starts_with(&nha), "phải dùng thư mục tạm");
    let w = tauri::WebviewWindowBuilder::new(&app, "main", Default::default()).build().unwrap();
    std::mem::forget(app);
    w
}
/// Thay hộp chọn tệp: luôn trả về cùng một chỗ theo đuôi tệp.
pub fn chon_tep<R: Runtime>(_: &AppHandle<R>, luu: Option<&str>, _: &str, duoi: &[&str]) -> Result<Option<PathBuf>> {
    let f = |d: &str| std::env::temp_dir().join(format!("sk-tep-{}.{d}", std::process::id()));
    Ok(Some(match luu { Some(ten) => f(ten.rsplit('.').next().unwrap()), None => duoi.iter().map(|d| f(d)).find(|p| p.exists()).context("chưa có tệp thử")? }))
}
fn goi(w: &WebviewWindow<MockRuntime>, cmd: &str, v: Value) -> std::result::Result<Value, Value> {
    get_ipc_response(w, InvokeRequest { cmd: cmd.into(), callback: CallbackFn(0), error: CallbackFn(1), url: "tauri://localhost".parse().unwrap(), body: InvokeBody::Json(v), headers: Default::default(), invoke_key: INVOKE_KEY.into() })
        .map(|r| match r { InvokeResponseBody::Json(s) => serde_json::from_str(&s).unwrap(), _ => Value::Null })
}

#[test]
#[cfg(not(windows))]
fn di_het_mot_vong() {
    let w = cua_so();
    let g = |c: &str, v: Value| goi(&w, c, v).unwrap_or_else(|e| panic!("{c}: {e}"));
    assert_eq!(g("trang_thai", json!({}))["co_kho"], false);
    assert!(goi(&w, "danh_sach", json!({})).unwrap_err().as_str().unwrap().contains("chưa mở kho"));
    let ma = g("tao_kho", json!({ "matKhau": "mat-khau-chinh-1" }));
    let id = g("luu", json!({ "id": null, "loai": "tk", "o": { "username": "ga1", "mat_khau": "bi-mat-xyz", "khoa_2fa": "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ" } }));
    assert!(!g("danh_sach", json!({})).to_string().contains("bi-mat-xyz"));
    assert_eq!(g("bi_mat", json!({ "id": id, "o": "mat_khau" })), "bi-mat-xyz");
    assert_eq!(g("ma_2fa", json!({ "id": id }))["ma"].as_str().unwrap().len(), 6);
    assert_eq!(g("nhap", json!({ "loai": "tk", "dong": [{ "username": "ga2", "mail": "a@hotmail.com" }] }))["them"], 1);
    g("sao_luu", json!({}));
    let ban = g("ds_sao_luu", json!({}))[0]["ten"].clone();
    g("dat_xoa", json!({ "ids": [id], "xoa": true }));
    assert!(goi(&w, "thu_sao_luu", json!({ "ten": ban, "matKhau": "sai-mat-khau-1" })).is_err());
    assert!(goi(&w, "thu_sao_luu", json!({ "ten": "../chia-khoa.db", "matKhau": "mat-khau-chinh-1" })).is_err());
    assert_eq!(g("thu_sao_luu", json!({ "ten": ban, "matKhau": "mat-khau-chinh-1" })), 3);
    assert_eq!(g("danh_sach", json!({})).as_array().unwrap().iter().filter(|b| b["xoa"] == true).count(), 1, "chỉ thử thì không đổi dữ liệu");
    assert_eq!(g("khoi_phuc_sao_luu", json!({ "ten": ban, "matKhau": "mat-khau-chinh-1" })), 3);
    assert_eq!(g("danh_sach", json!({})).as_array().unwrap().iter().filter(|b| b["xoa"] == true).count(), 0);
    g("khoa_kho", json!({ "tay": false }));
    assert!(goi(&w, "bi_mat", json!({ "id": id, "o": "mat_khau" })).is_err());
    assert_eq!(goi(&w, "mo_kho", json!({ "matKhau": "sai-mat-khau-1", "bangMa": false })).unwrap_err(), "mật khẩu chính không đúng");
    g("mo_kho", json!({ "matKhau": ma, "bangMa": true }));
    // Nhớ trên máy: tự khoá thì mở lại không cần mật khẩu; tự tay khoá hoặc bỏ nhớ thì phải nhập.
    let tt = |k: &str| g("trang_thai", json!({}))[k].clone();
    assert!(goi(&w, "mo_nho", json!({})).is_err()); assert_eq!(tt("nho"), false);
    g("dat_nho", json!({ "bat": true })); assert_eq!(tt("tu_mo"), true);
    g("khoa_kho", json!({ "tay": false })); g("mo_nho", json!({})); assert_eq!(g("bi_mat", json!({ "id": id, "o": "mat_khau" })), "bi-mat-xyz");
    g("khoa_kho", json!({ "tay": true })); assert_eq!((tt("nho"), tt("tu_mo")), (json!(true), json!(false))); assert!(goi(&w, "mo_nho", json!({})).is_err());
    g("mo_kho", json!({ "matKhau": "mat-khau-chinh-1", "bangMa": false })); g("dat_nho", json!({ "bat": true })); assert_eq!(tt("tu_mo"), true);
    *nho::gia::O.lock().unwrap() = Some(vec![5; 32]); g("khoa_kho", json!({ "tay": false }));
    assert!(goi(&w, "mo_nho", json!({})).is_err(), "khoá sai không mở được"); assert_eq!(tt("dang_mo"), false);
    g("mo_kho", json!({ "matKhau": "mat-khau-chinh-1", "bangMa": false }));
    g("dat_nho", json!({ "bat": false })); assert_eq!(tt("nho"), false); assert!(nho::gia::O.lock().unwrap().is_none());
    assert!(goi(&w, "mo_link", json!({ "link": "file:///etc/passwd" })).is_err());

    // Vừa cập nhật trên Mac: mở được bằng khoá bản cũ đưa sang, dù Keychain của bản này còn trống.
    g("dat_nho", json!({ "bat": true })); *w.state::<May>().tiep.lock().unwrap() = Some(voi_kho(&w.state::<May>(), |k| Ok(*k.khoa())).unwrap());
    *nho::gia::O.lock().unwrap() = None; g("khoa_kho", json!({ "tay": false })); g("mo_nho", json!({}));
    assert!(nho::gia::O.lock().unwrap().is_some(), "cất lại để lần sau tự mở"); g("khoa_kho", json!({ "tay": false })); g("mo_nho", json!({}));

    // Đổi mật khẩu chính: sai mật khẩu cũ thì thôi; đổi xong mật khẩu cũ hết hiệu lực, mã khôi phục vẫn dùng được.
    let mo = |mk: &str, bang_ma: bool| { g("khoa_kho", json!({ "tay": false })); goi(&w, "mo_kho", json!({ "matKhau": mk, "bangMa": bang_ma })).is_ok() };
    let ma = ma.as_str().unwrap();
    assert!(goi(&w, "doi_mat_khau", json!({ "cu": "sai-mat-khau-1", "bangMa": false, "moi": "mat-khau-moi-22" })).is_err());
    assert!(goi(&w, "doi_mat_khau", json!({ "cu": "mat-khau-chinh-1", "bangMa": false, "moi": "ngan" })).unwrap_err().as_str().unwrap().contains("10 ký tự"));
    g("doi_mat_khau", json!({ "cu": "mat-khau-chinh-1", "bangMa": false, "moi": "mat-khau-moi-22" }));
    assert!(!mo("mat-khau-chinh-1", false)); assert!(mo(ma, true));
    g("doi_mat_khau", json!({ "cu": ma, "bangMa": true, "moi": "mat-khau-moi-33" })); assert!(!mo("mat-khau-moi-22", false)); assert!(mo("mat-khau-moi-33", false));
    // Mã khôi phục mới chỉ có hiệu lực sau khi Owner báo đã ghi.
    let ma2 = g("ma_khoi_phuc_moi", json!({ "matKhau": "mat-khau-moi-33" })); let ma2 = ma2.as_str().unwrap();
    assert!(!mo(ma2, true)); assert!(mo(ma, true)); g("xong_ma_moi", json!({})); assert!(!mo(ma, true)); assert!(mo(ma2, true));
    assert!(goi(&w, "xong_ma_moi", json!({})).is_err());

    // Excel: kèm mật khẩu phải nhập đúng mật khẩu chính; đọc lại ra đúng nội dung.
    let trang = json!([{ "loai": "tk", "ten": "Kênh TikTok", "cot": [["username", "Username"], ["mat_khau", "Mật khẩu"]] }]);
    assert!(goi(&w, "xuat_excel", json!({ "ngay": "2026-12-23", "trang": trang, "matKhau": "sai-mat-khau-1" })).is_err());
    assert_eq!(g("xuat_excel", json!({ "ngay": "2026-12-23", "trang": trang, "matKhau": "mat-khau-moi-33" }))["so"], 2);
    let doc = g("doc_danh_sach", json!({})); assert_eq!(doc["trang"][0]["dong"][0], json!(["Username", "Mật khẩu"])); assert!(doc.to_string().contains("bi-mat-xyz"));
    g("xuat_excel", json!({ "ngay": "2026-12-23", "trang": trang, "matKhau": null })); assert!(!g("doc_danh_sach", json!({})).to_string().contains("bi-mat-xyz"));
    assert!(goi(&w, "xuat_excel", json!({ "ngay": "../x", "trang": trang, "matKhau": null })).is_err());

    // Tệp sổ: xuất ở máy này, sang máy trống mở lên đủ hồ sơ; gộp vào sổ đang có.
    let so_ho_so = g("danh_sach", json!({})).as_array().unwrap().len();
    g("xuat_so", json!({ "ngay": "2026-12-23" })); assert_eq!(g("gop_tep_so", json!({})), json!({ "them": 0, "doi_mk": false, "doi_ma": false }));
    g("luu_nhieu", json!({ "ids": [id], "loai": "tk", "o": { "nhom": "Gà" }, "noi": { "may": "ĐT 01" } }));
    let d = thu_muc(w.app_handle()).unwrap(); g("khoa_kho", json!({ "tay": false })); std::fs::remove_dir_all(&d).unwrap();
    assert_eq!(tt("co_kho"), false); g("chon_tep_so", json!({}));
    std::fs::write(d.join("kho.db"), b"tep le").unwrap();
    assert!(goi(&w, "mo_tep_so", json!({ "matKhau": "mat-khau-chinh-1", "bangMa": false })).is_err()); assert_eq!(tt("co_kho"), false);
    g("mo_tep_so", json!({ "matKhau": ma2, "bangMa": true })); assert_eq!(tt("dang_mo"), true);
    // Cộng một: máy mới có thêm dòng tên máy của nó.
    assert_eq!(g("danh_sach", json!({})).as_array().unwrap().len(), so_ho_so + 1); assert_eq!(g("bi_mat", json!({ "id": id, "o": "mat_khau" })), "bi-mat-xyz");
    assert!(goi(&w, "mo_tep_so", json!({ "matKhau": ma2, "bangMa": true })).unwrap_err().as_str().unwrap().contains("đã có sổ"));
    assert!(std::fs::read_dir(&d).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().starts_with("kho-le-")), "tệp lẻ được để riêng, không xoá");
    assert!(!d.join("nhan.tam").exists() && !d.join("xuat.tam").exists());
    for x in ["sokenh", "xlsx"] { let _ = std::fs::remove_file(std::env::temp_dir().join(format!("sk-tep-{}.{x}", std::process::id()))); }
    g("dat_mau", json!({ "mau": "toi" }));
    assert!(goi(&w, "noi_hotmail", json!({})).unwrap_err().as_str().unwrap().contains("Cài đặt"));

    // Gmail: có mã thì đưa ra đúng một lần; khoá sổ là quên phiên; Gmail lỗi được nêu tên, không làm hỏng cả lượt.
    assert!(goi(&w, "noi_gmail", json!({})).unwrap_err().as_str().unwrap().contains("Google Drive"));
    assert_eq!(g("quet_ma", json!({ "dau": true })), json!({ "moi": [], "loi": [], "cu": [] }));
    let m = w.state::<May>();
    let gm = voi_kho(&m, |k| so::gan_mail(k, "chu@gmail.com", "1-a.apps.googleusercontent.com", "goc")).unwrap();
    assert_eq!(g("quet_ma", json!({ "dau": false }))["loi"][0]["id"], json!(gm)); assert!(goi(&w, "cho_ma", json!({ "id": gm, "giay": 1 })).is_err());
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let goc = format!("http://{}", l.local_addr().unwrap());
    std::thread::spawn(move || for s in l.incoming() {
        use std::io::{BufRead, BufReader, Write};
        let mut s = s.unwrap(); let mut r = BufReader::new(s.try_clone().unwrap()); let (mut dau, mut d) = (String::new(), String::new()); r.read_line(&mut dau).unwrap();
        let mut hong = false; while r.read_line(&mut d).unwrap() > 2 { hong |= d.contains("Bearer hong"); d.clear(); }
        if hong { write!(s, "HTTP/1.1 401 X\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}").unwrap(); continue; }
        let v = if dau.contains("/messages?") { json!({ "messages": [{ "id": "t1" }] }) } else { json!({ "internalDate": "1782260000000", "payload": { "mimeType": "text/plain", "headers": [{ "name": "To", "value": "a@hotmail.com" }, { "name": "Subject", "value": "Mã xác minh 482913" }], "body": {} } }) }.to_string();
        write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{v}", v.len()).unwrap();
    });
    let xin = |_: &str| Ok(dn::Token { truy_cap: "moi".into(), lam_moi: None, song_giay: 3600 }); let phien = m.phien.load(SeqCst); let quet = || quet_mot(&m, phien, &goc, &gm, &xin);
    let x = quet().unwrap(); assert_eq!((x.len(), x[0].ma.as_str(), x[0].dia_chi.as_str()), (1, "482913", "a@hotmail.com"));
    // Giao diện nạp lại (F5): mã đã đưa ra vẫn lấy lại được.
    assert_eq!(g("quet_ma", json!({ "dau": true }))["cu"][0]["ma"], "482913"); assert_eq!(g("quet_ma", json!({ "dau": false }))["cu"], json!([]));
    // Quyền ngắn hạn hết giữa chừng: tự xin lại, không báo lỗi, không đưa lại mã cũ.
    m.gmail.lock().unwrap().get_mut(&gm).unwrap().truy_cap = "hong".into(); assert!(quet().unwrap().is_empty()); assert_eq!(m.gmail.lock().unwrap()[&gm].truy_cap, "moi");
    g("khoa_kho", json!({ "tay": false })); assert!(m.gmail.lock().unwrap().is_empty()); assert!(quet().is_err()); assert!(m.gmail_hong.lock().unwrap().is_empty());
    // Khoá rồi mở lại trong lúc lượt quét cũ còn chạy: lượt cũ không được đánh dấu "đã đọc", lượt mới vẫn thấy mã.
    g("mo_kho", json!({ "matKhau": ma2, "bangMa": true })); assert!(quet().is_err() && m.gmail.lock().unwrap().is_empty());
    assert_eq!(quet_mot(&m, m.phien.load(SeqCst), &goc, &gm, &xin).unwrap().len(), 1);
}

/// Cho trình duyệt xem thử giao diện với lõi thật: SK_CONG=38200 cargo test -p so-kenh may_chu_xem_thu -- --ignored
#[test]
#[ignore]
fn may_chu_xem_thu() {
    use std::io::{BufRead, BufReader, Read, Write};
    let w = cua_so();
    let l = std::net::TcpListener::bind(format!("127.0.0.1:{}", std::env::var("SK_CONG").unwrap())).unwrap();
    for s in l.incoming() {
        let mut s = s.unwrap(); let mut r = BufReader::new(s.try_clone().unwrap());
        let (mut dau, mut dong, mut dai) = (String::new(), String::new(), 0);
        if r.read_line(&mut dau).is_err() { continue; }
        while r.read_line(&mut dong).unwrap_or(0) > 2 { if let Some(n) = dong.to_lowercase().strip_prefix("content-length:") { dai = n.trim().parse().unwrap(); } dong.clear(); }
        let mut b = vec![0; dai]; if r.read_exact(&mut b).is_err() { continue; }
        let lenh = dau.split(' ').nth(1).unwrap_or("").rsplit('/').next().unwrap_or("").to_string();
        let v: Value = serde_json::from_slice(&b).unwrap_or(json!({}));
        // Cửa sổ giả không có bộ cập nhật; và không ghi đè bộ nhớ tạm của người đang dùng máy.
        let r = match lenh.as_str() {
            "kiem_cap_nhat" => Ok(json!({ "ban": "9.9.9", "noi_dung": "Bản giả để xem thử" })),
            "cap_nhat" => Err(json!("bản xem thử không cập nhật được")),
            "chep" => Ok(Value::Null),
            // Gmail giả: SK_GMAIL=1 thì nối xong là có mã về; tệp SK_THEM xuất hiện thì có thêm một mã.
            "noi_gmail" => loi(voi_kho(&w.state::<May>(), |k| so::gan_mail(k, "nhan.ma@gmail.com", "1-a.apps.googleusercontent.com", "gia"))).map(Value::from).map_err(Value::from),
            "quet_ma" => loi((|| {
                static LAN: AtomicU64 = AtomicU64::new(0);
                let n = LAN.fetch_add(1, SeqCst); let m = w.state::<May>();
                let gm = voi_kho(&m, |k| so::danh_sach(k))?.into_iter().find(|b| b.gmail && b.ket_noi).context("chưa có Gmail")?.id;
                let thu = |phut: i64, den: &str, td: &str| Ok::<_, anyhow::Error>(thu::Thu { nguoi_gui: "register@account.tiktok.com".into(), tieu_de: td.into(), noi_dung: String::new(), den: vec![den.into()], luc: (time::OffsetDateTime::now_utc() - time::Duration::minutes(phut)).format(&time::format_description::well_known::Rfc3339)? });
                let ds = match n { 0 => vec![thu(14, "ga1@hotmail.com", "118204 is your verification code")?, thu(3, "la@hotmail.com", "Mã xác minh 905512")?], 3 => vec![thu(0, "ga2@hotmail.com", "482913 is your verification code")?], _ => vec![] };
                Ok(json!({ "moi": voi_kho(&m, |k| so::nhan_gmail(k, &gm, &ds))?, "loi": [], "cu": [] }))
            })()).map_err(Value::from),
            // Cửa sổ giả không mở được trang thật: mail tạm chờ 4 giây rồi có mã giả.
            "cho_ma" => { std::thread::sleep(Duration::from_secs(4)); Ok(json!([{ "ma": "739164", "nguoi_gui": "TikTok", "tieu_de": "Verification code", "luc": time::OffsetDateTime::now_utc().replace_nanosecond(0).unwrap().format(&time::format_description::well_known::Rfc3339).unwrap(), "chac": true, "gan": true }])) }
            "chep_bi_mat" => goi(&w, if v["o"] == "ma_2fa" { "ma_2fa" } else { "bi_mat" }, v).map(|_| Value::Null),
            l => goi(&w, l, v),
        };
        let kq = match r { Ok(v) => json!({ "ok": v }), Err(e) => json!({ "loi": e }) }.to_string();
        let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{kq}", kq.len());
    }
}
