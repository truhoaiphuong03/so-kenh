//! Đọc Hotmail qua Microsoft Graph, Gmail qua Gmail API, và lọc mã OTP. Không lưu thư, không ghi mã ra log.
use crate::dang_nhap::{loi_http, may_khach};
use anyhow::{Context, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64U, Engine};
use regex::Regex;
use serde::Serialize;
use std::{sync::LazyLock, time::{Duration, Instant}};

/// `den` = các địa chỉ mà thư thật sự được gửi tới trước khi chuyển tiếp (chữ thường), chỉ có ở Gmail.
#[derive(Clone, Default)]
pub struct Thu { pub nguoi_gui: String, pub tieu_de: String, pub noi_dung: String, pub luc: String, pub den: Vec<String> }
/// `gan` = nằm gần chữ "mã/code"; `chac` = thư chỉ có đúng một mã như vậy.
#[derive(Serialize, Clone, Debug)]
pub struct UngVien { pub ma: String, pub nguoi_gui: String, pub tieu_de: String, pub luc: String, pub chac: bool, pub gan: bool }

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
            ra.push(Thu { nguoi_gui: s(&m["from"]["emailAddress"]["address"]), tieu_de: s(&m["subject"]), noi_dung: s(&m["body"]["content"]), luc: s(&m["receivedDateTime"]), den: vec![] });
        }
    }
    ra.sort_by(|a, b| b.luc.cmp(&a.luc));
    Ok(ra)
}

pub const GMAIL: &str = "https://gmail.googleapis.com/gmail/v1/users/me";
static DIA_CHI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)[a-z0-9._%=+/-]+@[a-z0-9-]+(?:\.[a-z0-9-]+)+").unwrap());
/// Các địa chỉ trong một dòng đầu thư, chữ thường. Có dấu cộng thì đưa cả bản đầy đủ lẫn bản gốc; ten+SRS=...@hotmail.com chỉ còn ten@hotmail.com.
fn cac_dia_chi(s: &str) -> impl Iterator<Item = String> + '_ {
    DIA_CHI.find_iter(s).flat_map(|m| {
        let d = m.as_str().to_lowercase();
        let goc = d.split_once('@').and_then(|(t, mien)| Some(format!("{}@{mien}", t.split_once('+')?.0)));
        match goc { Some(g) if d.contains("+srs=") => vec![g], Some(g) => vec![d, g], None => vec![d] }
    })
}
fn gmail_goi(url: &str, token: &str) -> ureq::Request { may_khach().get(url).set("Authorization", &format!("Bearer {token}")) }

pub fn dia_chi_gmail(goc: &str, token: &str) -> Result<String> {
    let v: serde_json::Value = gmail_goi(&format!("{goc}/profile"), token).call().map_err(|e| loi_http("Đọc tài khoản Gmail", e))?.into_json()?;
    Ok(v["emailAddress"].as_str().context("không thấy địa chỉ Gmail")?.to_lowercase())
}

/// Thư Gmail nhận từ `tu_giay` (giờ Unix), kể cả Thư rác, trừ thư `da_doc` nói đã đọc. Trả về (mã thư, thư) và đã đọc đủ chưa.
pub fn gmail_moi(goc: &str, token: &str, tu_giay: u64, da_doc: impl Fn(&str) -> bool) -> Result<(Vec<(String, Thu)>, bool)> {
    let v: serde_json::Value = gmail_goi(&format!("{goc}/messages"), token).query("q", &format!("after:{tu_giay} -in:sent -in:drafts -in:trash"))
        .query("includeSpamTrash", "true").query("maxResults", "200").call().map_err(|e| loi_http("Đọc Gmail", e))?.into_json()?;
    let (mut ra, mut du) = (vec![], true);
    for id in v["messages"].as_array().into_iter().flatten().filter_map(|m| m["id"].as_str()).filter(|i| !da_doc(i)) {
        match gmail_goi(&format!("{goc}/messages/{id}"), token).query("format", "full").call() {
            Ok(r) => ra.push((id.to_string(), doc_gmail(&r.into_json()?))),
            // Thư vừa bị xoá thì bỏ qua. Lỗi khác: trả phần đã đọc trước, lượt sau đọc tiếp thư còn lại.
            Err(ureq::Error::Status(404, _)) => {}
            Err(e) if ra.is_empty() => return Err(loi_http("Đọc Gmail", e)),
            Err(_) => { du = false; break; }
        }
    }
    Ok((ra, du))
}
fn doc_gmail(v: &serde_json::Value) -> Thu {
    let dau = |ten: &str| v["payload"]["headers"].as_array().into_iter().flatten().filter(|h| h["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(ten))).filter_map(|h| h["value"].as_str()).collect::<Vec<_>>().join(", ");
    let mut den: Vec<String> = vec![];
    for ten in ["To", "Cc", "X-Forwarded-For", "Resent-From", "Return-Path"] {
        let d = dau(ten);
        // Return-Path thường là của người gửi; chỉ có dấu SRS mới là hộp thư đã chuyển tiếp.
        if ten == "Return-Path" && !d.contains("+SRS=") { continue; }
        for x in cac_dia_chi(&d) { if !den.contains(&x) { den.push(x); } }
    }
    let (mut chu, mut web) = (String::new(), String::new());
    phan_thu(&v["payload"], &mut chu, &mut web);
    let luc = v["internalDate"].as_str().and_then(|s| s.parse::<i64>().ok()).and_then(|m| time::OffsetDateTime::from_unix_timestamp(m / 1000).ok())
        .and_then(|t| t.format(&time::format_description::well_known::Rfc3339).ok()).unwrap_or_default();
    let tu = dau("From");
    Thu { nguoi_gui: DIA_CHI.find_iter(&tu).last().map_or(tu.clone(), |m| m.as_str().to_lowercase()), tieu_de: dau("Subject"), noi_dung: chu + &web, luc, den }
}
/// Gom phần chữ và phần web của thư; bỏ tệp đính kèm.
fn phan_thu(p: &serde_json::Value, chu: &mut String, web: &mut String) {
    if p["filename"].as_str().is_some_and(|f| !f.is_empty()) { return; }
    let vao = match p["mimeType"].as_str().unwrap_or("") { "text/plain" => Some(&mut *chu), "text/html" => Some(&mut *web), _ => None };
    if let (Some(vao), Some(d)) = (vao, p["body"]["data"].as_str()) {
        if let Ok(b) = B64U.decode(d.trim_end_matches('=')) { vao.push_str(&String::from_utf8_lossy(&b)); vao.push('\n'); }
    }
    for c in p["parts"].as_array().into_iter().flatten() { phan_thu(c, chu, web); }
}

static BO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<!--.*?-->|<(?:style|script|head)\b.*?</(?:style|script|head)>|<[^>]+>|https?://[^\s<>\x22]+").unwrap());
static KY_HIEU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&(#?\w+);").unwrap());
static TRANG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static SO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]+(?:[ -][0-9]+)*").unwrap());
static GOI_Y: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)one[- ]time|passcode|\bcode\b|\botp\b|\bmã\b").unwrap());
/// "Mã" và "code" không phải mã đăng nhập: bỏ đi trước khi xét chữ gần số.
const TEN_MA_KHAC: &str = r"\bmã\s+(?:số\s+(?:thuế|đơn|khách|giao)|giao\s+dịch|gd\b|đơn|vận\s+đơn|giảm|khuyến\s+mãi|ưu\s+đãi|khách\s+hàng|kh\b|sản\s+phẩm|sp\b|bưu|tham\s+chiếu|hoá\s+đơn|hóa\s+đơn|đặt\s+(?:chỗ|phòng|hàng|vé|xe|bàn)|yêu\s+cầu|qr\b|sinh\s+viên|nhân\s+viên)|\b(?:zip|postal|post|promo|promotion|discount|coupon|voucher|order|tracking|transaction|booking|reference|country|area|error|gift|product|qr|swift|status)\s+code";
static MA_KHAC: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("(?i){TEN_MA_KHAC}")).unwrap());
/// Cả tên lẫn số của mã khác: "Mã yêu cầu: 73519284".
static SO_MA_KHAC: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)(?:{TEN_MA_KHAC})(?:\s+(?:hàng|giá|điện))?(?:\s+(?:là|is))?[\s:#]{{0,6}}[0-9]+\b")).unwrap());
/// Chữ chỉ có trong thư gửi mã đăng nhập. Thư không có chữ nào như vậy thì số trong đó không được báo là mã.
static THU_MA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:verification|security|log[- ]?in|sign[- ]?in|confirmation|access|authentication|auth|single[- ]use|your(?:\s+\w+){0,2})\s+code\b|\bcode\s+(?:is|to\s+(?:verify|log|sign|confirm))\b|\bone[- ]time\b|\bpasscode\b|\botp\b|\bmã\s+(?:xác|bảo\s+mật|đăng\s+nhập|đăng\s+ký|của\s+bạn|pin\b|kích\s+hoạt)").unwrap());
static TIEU_DE_MA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)verif|security|log[- ]?in|sign[- ]?in|authenticat|\bcode\b|xác\s+(?:minh|thực)|đăng\s+nhập|bảo\s+mật|\bmã\b").unwrap());
/// Đứng ngay trước số: "code is", "Mã OTP:", "mã của bạn là".
static NGAY_TRUOC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:code|mã|otp|passcode)\b[^\d\n.?!:]{0,40}(?:\bis|\blà|:)\s*$").unwrap());
/// Số điện thoại hỗ trợ và số định danh có ghi rõ tên: bỏ hẳn, vì hay đứng sau câu "không chia sẻ mã này".
static SO_KHAC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:hotline|tổng\s+đài|call(?:\s+us)?|gọi|tel|phone|liên\s+hệ|sđt|điện\s+thoại|zalo|fax|(?:user|request|case|ticket|account|customer|transaction|order|reference|session)\s+id)\b(?:\s+(?:at|on|số|miễn\s+phí|hỗ\s+trợ|cskh))?[\s:(+.]{0,6}[0-9](?:[ .-]?[0-9])*").unwrap());
/// Số nhà và mã bưu chính ở chân thư: "Redmond, WA 98052", "1601 Willow Road".
static BANG_MY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[A-Z]{2}\s$").unwrap());
static SO_NHA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s(?:\w+\s){1,3}(?:road|rd|street|st|avenue|ave|blvd|boulevard|way|drive|parkway|pkwy)\b").unwrap());
/// Mã bị tách mỗi số một ô, hoặc hai nửa ba số ở hai ô.
static TACH_O: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n(?:(?:[0-9]\n){3,7}[0-9]|[0-9]{3}\n[0-9]{3})\n").unwrap());

/// Tiêu đề nói rõ là thư gửi mã.
pub fn la_thu_ma(t: &Thu) -> bool { TIEU_DE_MA.is_match(&MA_KHAC.replace_all(&t.tieu_de, " ")) }
/// Thư có nói tới mã đăng nhập, ở tiêu đề hay trong thư.
pub fn co_noi_toi_ma(t: &Thu) -> bool { THU_MA.is_match(&MA_KHAC.replace_all(&chu_tron(&format!("{}\n{}", t.tieu_de, t.noi_dung)), " ")) || la_thu_ma(t) }

/// Bỏ thẻ web. Chỗ có thẻ hay xuống dòng thành "\n" để hai số ở hai dòng không bị ghép làm một; khoảng trắng thừa gom lại để không đẩy chữ "mã" ra xa số.
fn chu_tron(s: &str) -> String {
    let s = BO.replace_all(s, "\n"); let s = KY_HIEU.replace_all(&s, |c: &regex::Captures| ky_hieu(&c[1]));
    let s = TRANG.replace_all(&s, |c: &regex::Captures| if c[0].contains(['\n', '\r']) { "\n" } else { " " }).into_owned();
    // Mã luôn ở phần đầu; cắt thư quá dài để không làm app khựng.
    let s: String = s.chars().take(40_000).collect();
    let s = SO_KHAC.replace_all(&s, " ");
    SO_MA_KHAC.replace_all(&s, " ").into_owned()
}
/// "#227", "#xE3", "atilde" → "ã". Ký hiệu khác thành khoảng trắng.
fn ky_hieu(t: &str) -> String {
    const CHU: [(&str, &str, &str); 10] = [("a", "acute grave tilde circ", "áàãâ"), ("e", "acute grave circ", "éèê"), ("i", "acute grave", "íì"), ("o", "acute grave tilde circ", "óòõô"), ("u", "acute grave", "úù"),
        ("A", "acute grave tilde circ", "ÁÀÃÂ"), ("E", "acute grave circ", "ÉÈÊ"), ("I", "acute grave", "ÍÌ"), ("O", "acute grave tilde circ", "ÓÒÕÔ"), ("U", "acute grave", "ÚÙ")];
    let c = if let Some(s) = t.strip_prefix('#') {
        s.strip_prefix(['x', 'X']).map_or_else(|| s.parse().ok(), |h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32)
    } else { CHU.iter().find_map(|(g, dau, ra)| { let d = t.strip_prefix(g)?; dau.split(' ').position(|x| x == d).and_then(|i| ra.chars().nth(i)) }) };
    c.filter(|c| c.is_alphanumeric() || ".:,-".contains(*c)).map_or(" ".into(), String::from)
}
fn la_nam(x: &str) -> bool { x.len() == 4 && (x.starts_with("19") || x.starts_with("20")) }
/// Các số có thể là mã trong một cụm như "482913", "482 913", "482913 10".
fn tach_so(n: &[&str]) -> Vec<String> {
    let lien = n.concat();
    if n.len() == 1 || (n.len() == 2 && n[0].len() == n[1].len() && n[0].len() >= 3) || (n.len() >= 4 && n.iter().all(|x| x.len() == 1)) { return vec![lien]; }
    // Số điện thoại viết rời.
    if (lien.starts_with('0') && (9..=11).contains(&lien.len())) || (n.len() > 2 && n.iter().all(|x| x.len() <= 4)) { return vec![]; }
    n.iter().map(|x| x.to_string()).collect()
}

/// `gan` = nằm gần chữ "mã/code"; `chac` = chỉ có đúng một mã như vậy, hoặc đúng một mã đứng ngay sau "mã là/code is".
pub fn loc_ma(t: &Thu) -> Vec<UngVien> {
    let chu = TACH_O.replace_all(&format!("\n{}\n", chu_tron(&format!("{}\n{}", t.tieu_de, t.noi_dung))), |c: &regex::Captures| format!("\n{}\n", c[0].replace('\n', ""))).into_owned();
    // (mã, gần, ngay trước)
    let mut ds: Vec<(String, bool, bool)> = vec![];
    for m in SO.find_iter(&chu) {
        let (mut truoc, mut sau) = (chu[..m.start()].chars().rev(), chu[m.end()..].chars());
        let (t1, t2, s1, s2) = (truoc.next(), truoc.next(), sau.next(), sau.next());
        let so = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        let mut n: Vec<&str> = m.as_str().split([' ', '-']).collect();
        // Số dính vào chữ, phần nghìn "550,000", ngày "24/12", giờ "10:15": chỉ bỏ nhóm số dính đó, giữ phần còn lại của cụm.
        if s1.is_some_and(|c| c.is_alphanumeric() || "/%@_".contains(c)) || (s1.is_some_and(|c| ".,:".contains(c)) && so(s2)) { n.pop(); }
        if !n.is_empty() && (t1.is_some_and(|c| c.is_alphanumeric() || "#+/.,$@_".contains(c)) || (t1 == Some(':') && so(t2))) { n.remove(0); }
        if n.is_empty() { continue; }
        let dau = chu[..m.start()].char_indices().rev().nth(49).map_or(0, |x| x.0);
        let cuoi = chu[m.end()..].char_indices().nth(60).map_or(chu.len(), |x| m.end() + x.0);
        let (a, b) = (MA_KHAC.replace_all(&chu[dau..m.start()], " "), MA_KHAC.replace_all(&chu[m.end()..cuoi], " "));
        let (gan, ngay) = (GOI_Y.is_match(&a) || GOI_Y.is_match(&b), NGAY_TRUOC.is_match(&a));
        for (i, ma) in tach_so(&n).into_iter().enumerate() {
            let ngay = ngay && i == 0;
            if !(4..=8).contains(&ma.len()) || (la_nam(&ma) && !ngay) || (ma.len() == 8 && !ngay && (ma.starts_with("1900") || ma.starts_with("1800"))) { continue; }
            if !ngay && ((ma.len() == 5 && BANG_MY.is_match(&chu[dau..m.start()])) || (ma.len() <= 5 && SO_NHA.is_match(&chu[m.end()..cuoi]))) { continue; }
            let day = ds.len() >= 200;
            match ds.iter_mut().find(|x| x.0 == ma) { Some(x) => { x.1 |= gan; x.2 |= ngay; } None if !day => ds.push((ma, gan, ngay)), None => {} }
        }
    }
    let (so_gan, so_ngay) = (ds.iter().filter(|x| x.1).count(), ds.iter().filter(|x| x.2).count());
    ds.sort_by_key(|x| (!x.2, !x.1));
    ds.into_iter().map(|(ma, gan, ngay)| UngVien { ma, gan, chac: if so_ngay > 0 { ngay && so_ngay == 1 } else { gan && so_gan == 1 }, nguoi_gui: t.nguoi_gui.clone(), tieu_de: t.tieu_de.clone(), luc: t.luc.clone() }).collect()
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
