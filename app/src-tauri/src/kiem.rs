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
    g("dat_xoa", json!({ "id": id, "xoa": true }));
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
    assert!(goi(&w, "noi_hotmail", json!({})).unwrap_err().as_str().unwrap().contains("Cài đặt"));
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
            "chep_bi_mat" => goi(&w, if v["o"] == "ma_2fa" { "ma_2fa" } else { "bi_mat" }, v).map(|_| Value::Null),
            l => goi(&w, l, v),
        };
        let kq = match r { Ok(v) => json!({ "ok": v }), Err(e) => json!({ "loi": e }) }.to_string();
        let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{kq}", kq.len());
    }
}
