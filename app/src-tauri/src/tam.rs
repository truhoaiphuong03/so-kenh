//! Mail tạm fviainboxes.com: mở trang trong một cửa sổ riêng, tự điền tên mail và đọc thư đang hiện.
//! Chỉ chạy khi người dùng bấm, tối đa vài phút. Trang ngoài không gọi được lệnh nào của app (không có capability).
use anyhow::{bail, Context, Result};
use loi::thu::{self, Thu, UngVien};
use serde_json::Value;
use std::{sync::mpsc, time::{Duration, Instant}};
use tauri::{webview::NewWindowResponse, AppHandle, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

const MIEN: &str = "fviainboxes.com";
const CUA_SO: &str = "mail-tam";
/// Thư cũ hơn chừng này phút thì mã đã hết hạn, bỏ qua.
const CU: i64 = 10;

/// Phần trước @ nếu là mail tạm.
pub fn ten(dia_chi: &str) -> Option<&str> { dia_chi.trim().split_once('@').filter(|(t, m)| !t.is_empty() && m.eq_ignore_ascii_case(MIEN)).map(|x| x.0) }

/// "just now", "2 min ago", "a minute ago" → số phút; giờ, ngày hoặc kiểu lạ → None.
fn phut(t: &str) -> Option<i64> {
    let t = t.trim().to_lowercase();
    if t.contains("now") || t.contains("sec") { return Some(0); }
    let so: String = t.chars().skip_while(|c| !c.is_ascii_digit()).take_while(char::is_ascii_digit).collect();
    let chu = t.trim_start_matches(|c: char| !c.is_ascii_digit()).trim_start_matches(|c: char| c.is_ascii_digit()).trim_start().to_string();
    if so.is_empty() { return t.contains("minute").then_some(1); }
    (chu == "m" || chu.starts_with("m ") || chu.starts_with("min")).then(|| so.parse().ok()).flatten()
}

/// Kết quả của tam.js → thư. None = trang chưa sẵn sàng.
fn doc(chu: &str, dia_chi: &str, gio: time::OffsetDateTime) -> Result<Option<Vec<Thu>>> {
    let v: Value = serde_json::from_str(chu).context("trang trả về chữ lạ")?;
    // Tuỳ hệ, kết quả là chuỗi JSON nằm trong một chuỗi JSON.
    let v: Value = match &v { Value::String(s) => serde_json::from_str(s)?, _ => v };
    match v["buoc"].as_str() {
        // Bài thử cần biết đã vào tới hộp thư, kể cả khi hộp trống.
        Some("xem") => { #[cfg(feature = "tu-thu")] println!("TAM-XEM {} thư", v["thu"].as_array().map_or(0, Vec::len)); }
        Some("dien") => return Ok(Some(vec![])),
        Some("loi") => bail!("trang {MIEN} có thể đã đổi: {}", v["chu"].as_str().unwrap_or("")),
        _ => return Ok(None),
    }
    let s = |t: &Value, k: &str| t[k].as_str().unwrap_or("").to_string();
    let mut ra = vec![];
    for t in v["thu"].as_array().into_iter().flatten() {
        let Some(p) = phut(&s(t, "tuoi")).filter(|p| *p <= CU) else { continue };
        let luc = (gio - time::Duration::minutes(p)).replace_nanosecond(0)?.format(&time::format_description::well_known::Rfc3339)?;
        ra.push(Thu { nguoi_gui: s(t, "nguoi_gui"), tieu_de: s(t, "tieu_de"), noi_dung: s(t, "noi_dung"), luc, den: vec![dia_chi.into()] });
    }
    Ok(Some(ra))
}

/// Mở cửa sổ, chờ mã. `con` = còn được chờ (người dùng chưa bấm Dừng, sổ chưa khoá).
pub fn cho<R: Runtime>(a: &AppHandle<R>, dia_chi: &str, het: Instant, con: impl Fn() -> bool, bo_qua: impl Fn(&UngVien) -> bool) -> Result<Vec<UngVien>> {
    let js = include_str!("tam.js").replace("__TEN__", &Value::from(ten(dia_chi).context("không phải mail tạm")?).to_string());
    if let Some(w) = a.get_webview_window(CUA_SO) { let _ = w.destroy(); let h = Instant::now() + Duration::from_secs(3); while a.get_webview_window(CUA_SO).is_some() && Instant::now() < h { std::thread::sleep(Duration::from_millis(50)); } }
    let w = WebviewWindowBuilder::new(a, CUA_SO, WebviewUrl::External(format!("https://{MIEN}/").parse()?))
        .title(format!("Hộp thư {MIEN}")).inner_size(560.0, 720.0).focused(false).incognito(true).background_throttling(tauri::utils::config::BackgroundThrottlingPolicy::Disabled)
        // Quảng cáo trên trang không được mở cửa sổ mới, đổi trang hay tải tệp về.
        .on_navigation(|u| u.scheme() == "about" || (u.scheme() == "https" && u.host_str() == Some(MIEN)))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_download(|_, _| false)
        .build().context("không mở được cửa sổ hộp thư")?;
    let con_mo = || a.get_webview_window(CUA_SO).is_some();
    let mo_luc = Instant::now();
    let kq = thu::cho(|| {
        if !con_mo() { return Ok(vec![]); }
        let (gui, nhan) = mpsc::channel();
        w.eval_with_callback(js.clone(), move |s| { let _ = gui.send(s); })?;
        let x = nhan.recv_timeout(Duration::from_secs(5)).ok().map(|s| doc(&s, dia_chi, time::OffsetDateTime::now_utc())).transpose()?.flatten();
        anyhow::ensure!(x.is_some() || mo_luc.elapsed() < Duration::from_secs(25), "chưa mở được trang {MIEN}, hãy xem lại mạng hoặc cửa sổ hộp thư");
        Ok(x.unwrap_or_default())
    }, bo_qua, het, |d| {
        let xong = Instant::now() + d;
        while Instant::now() < xong {
            if !con() || !con_mo() || a.get_webview_window("main").is_none() { return false; }
            std::thread::sleep(Duration::from_millis(200));
        }
        true
    });
    let bi_dong = !con_mo();
    let _ = w.destroy();
    if bi_dong && con() && kq.as_ref().is_ok_and(Vec::is_empty) { bail!("cửa sổ hộp thư đã bị đóng"); }
    kq
}

#[cfg(test)]
mod kiem {
    use super::*;
    #[test]
    fn doc_trang_mail_tam() {
        assert_eq!(["a.b1@fviainboxes.com", "A@FviaInboxes.com", "a@hotmail.com", "@fviainboxes.com", "a@xfviainboxes.com"].map(ten), [Some("a.b1"), Some("A"), None, None, None]);
        assert_eq!(["just now", "30 sec ago", "2 min ago", "3m ago", "5m", "9 minutes ago", "a minute ago", "1 hour ago", "2 months ago", "3h ago", "Dec 24", ""].map(phut), [Some(0), Some(0), Some(2), Some(3), Some(5), Some(9), Some(1), None, None, None, None, None]);
        let gio = time::OffsetDateTime::from_unix_timestamp(1_798_090_000).unwrap();
        let khung = r#"<!doctype html><html><head><style>.a{width:600px}</style></head><body><div dir="ltr">Your verification code is 739164. Thu thu.</div></body></html>"#;
        let v = serde_json::json!({ "buoc": "xem", "thu": [
            { "nguoi_gui": "TikTok", "tieu_de": "Verification code", "tuoi": "2 min ago", "noi_dung": khung }, { "nguoi_gui": "TikTok", "tieu_de": "118204 is your verification code", "tuoi": "2 hours ago", "noi_dung": "" }] }).to_string();
        for chu in [v.clone(), Value::from(v).to_string()] {
            let ds = doc(&chu, "a@fviainboxes.com", gio).unwrap().unwrap();
            assert_eq!(ds.len(), 1); // thư cũ bị bỏ
            let u = thu::loc_ma(&ds[0]); assert_eq!((u[0].ma.as_str(), u[0].chac, u.len()), ("739164", true, 1));
            assert_eq!(ds[0].luc, "2026-12-24T05:24:40Z");
        }
        assert!(doc(r#"{"buoc":"tai"}"#, "a", gio).unwrap().is_none()); assert!(doc("null", "a", gio).unwrap().is_none()); assert!(doc(r#"{"buoc":"loi","chu":"x"}"#, "a", gio).is_err());
    }
}
