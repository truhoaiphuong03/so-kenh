//! Đọc Hotmail qua Microsoft Graph và lọc mã OTP. Không lưu thư, không ghi mã ra log.
use crate::dang_nhap::{loi_http, may_khach};
use anyhow::{Context, Result};
use regex::Regex;
use serde::Serialize;
use std::{sync::LazyLock, time::{Duration, Instant}};

pub struct Thu { pub nguoi_gui: String, pub tieu_de: String, pub noi_dung: String, pub luc: String }
#[derive(Serialize, Clone, Debug)]
pub struct UngVien { pub ma: String, pub nguoi_gui: String, pub tieu_de: String, pub luc: String, pub chac: bool }

pub const GRAPH: &str = "https://graph.microsoft.com/v1.0";

pub fn dia_chi(token: &str) -> Result<String> {
    let v: serde_json::Value = may_khach().get(&format!("{GRAPH}/me")).set("Authorization", &format!("Bearer {token}")).call().map_err(|e| loi_http("Đọc tài khoản", e))?.into_json()?;
    Ok(v["mail"].as_str().or(v["userPrincipalName"].as_str()).context("không thấy địa chỉ mail")?.to_lowercase())
}

/// Thư mới từ `tu_luc` (ISO 8601, UTC) ở Hộp thư đến và Thư rác.
pub fn thu_moi(goc: &str, token: &str, tu_luc: &str) -> Result<Vec<Thu>> {
    let mut ra = vec![];
    for muc in ["inbox", "junkemail"] {
        let v: serde_json::Value = may_khach().get(&format!("{goc}/me/mailFolders/{muc}/messages"))
            .set("Authorization", &format!("Bearer {token}")).set("Prefer", "outlook.body-content-type=\"text\"")
            .query("$filter", &format!("receivedDateTime ge {tu_luc}")).query("$orderby", "receivedDateTime desc")
            .query("$top", "10").query("$select", "subject,from,receivedDateTime,body")
            .call().map_err(|e| loi_http("Đọc thư", e))?.into_json()?;
        for m in v["value"].as_array().into_iter().flatten() {
            let s = |x: &serde_json::Value| x.as_str().unwrap_or("").to_string();
            ra.push(Thu { nguoi_gui: s(&m["from"]["emailAddress"]["address"]), tieu_de: s(&m["subject"]), noi_dung: s(&m["body"]["content"]), luc: s(&m["receivedDateTime"]) });
        }
    }
    ra.sort_by(|a, b| b.luc.cmp(&a.luc));
    Ok(ra)
}

static BO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<(?:style|script|head)\b.*?</(?:style|script|head)>|<[^>]+>|https?://\S+|&#?\w+;").unwrap());
static SO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]+(?:[ -][0-9]+)*").unwrap());
static GOI_Y: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)verification code|security code|login code|one[- ]time|passcode|\bcode\b|\botp\b|mã xác (?:minh|nhận|thực)|mã bảo mật|mã đăng nhập|\bmã\b").unwrap());

/// `chac` = nằm gần chữ "mã/code" và chỉ có đúng một mã như vậy trong thư.
pub fn loc_ma(t: &Thu) -> Vec<UngVien> {
    let chu = BO.replace_all(&format!("{}\n{}", t.tieu_de, t.noi_dung), " ").into_owned();
    let mut ds: Vec<(String, bool)> = vec![];
    for m in SO.find_iter(&chu) {
        let truoc = chu[..m.start()].chars().next_back();
        let sau = chu[m.end()..].chars().next();
        if truoc.is_some_and(|c| c.is_alphanumeric() || "#+/.,$@_".contains(c)) || sau.is_some_and(|c| c.is_alphanumeric() || "/%@_".contains(c)) { continue; }
        let ma: String = m.as_str().chars().filter(char::is_ascii_digit).collect();
        // Chấp nhận "123 456"; bỏ số điện thoại và chuỗi nhiều nhóm.
        if !(4..=8).contains(&ma.len()) || m.as_str().split([' ', '-']).count() > 2 { continue; }
        if ma.len() == 4 && (ma.starts_with("19") || ma.starts_with("20")) { continue; }
        let dau = chu[..m.start()].char_indices().rev().nth(49).map_or(0, |x| x.0);
        let cuoi = chu[m.end()..].char_indices().nth(60).map_or(chu.len(), |x| m.end() + x.0);
        let gan = GOI_Y.is_match(&chu[dau..m.start()]) || GOI_Y.is_match(&chu[m.end()..cuoi]);
        match ds.iter_mut().find(|x| x.0 == ma) { Some(x) => x.1 |= gan, None => ds.push((ma, gan)) }
    }
    let mot = ds.iter().filter(|x| x.1).count() == 1;
    ds.sort_by_key(|x| !x.1);
    ds.into_iter().map(|(ma, gan)| UngVien { ma, chac: gan && mot, nguoi_gui: t.nguoi_gui.clone(), tieu_de: t.tieu_de.clone(), luc: t.luc.clone() }).collect()
}

/// Chỉ dừng sớm khi chắc là mã; số lạ trong thư khác không được chặn việc chờ. Mạng chập chờn thì thử tiếp.
/// `nghi` trả về false = người dùng bấm dừng.
/// `bo_qua` = mã đã đưa ra lần trước, để lần chờ sau không trả lại mã cũ.
pub fn cho(mut lay: impl FnMut() -> Result<Vec<Thu>>, bo_qua: impl Fn(&UngVien) -> bool, het: Instant, mut nghi: impl FnMut(Duration) -> bool) -> Result<Vec<UngVien>> {
    let (mut ds, mut loi_lien) = (vec![], 0);
    loop {
        match lay() {
            Ok(v) => { loi_lien = 0; ds = v.iter().flat_map(loc_ma).filter(|u| !bo_qua(u)).collect(); }
            Err(e) => { loi_lien += 1; if loi_lien >= 4 { return Err(e); } }
        }
        ds.sort_by_key(|u: &UngVien| !u.chac);
        if ds.first().is_some_and(|u| u.chac) || Instant::now() >= het { return Ok(ds); }
        if !nghi(Duration::from_secs(if loi_lien > 0 { 10 } else { 3 })) { return Ok(vec![]); }
    }
}
