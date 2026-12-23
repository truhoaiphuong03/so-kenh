//! Mã 2FA theo giờ (RFC 6238, SHA-1, 6 số, 30 giây) như Google Authenticator.
use anyhow::{ensure, Context, Result};
use hmac::{Hmac, Mac};

/// Nhận khoá trần ("JBSW Y3DP...") hoặc cả đường dẫn otpauth://.
fn khoa(s: &str) -> Result<Vec<u8>> {
    let s = s.trim();
    let tran = if s.starts_with("otpauth://") {
        let u = url::Url::parse(s).context("đường dẫn 2FA không đọc được")?;
        for (k, mac_dinh) in [("algorithm", "SHA1"), ("digits", "6"), ("period", "30")] {
            ensure!(u.query_pairs().find(|q| q.0 == k).is_none_or(|q| q.1.eq_ignore_ascii_case(mac_dinh)), "kiểu 2FA này chưa hỗ trợ ({k})");
        }
        u.query_pairs().find(|q| q.0 == "secret").context("đường dẫn 2FA thiếu khoá")?.1.into_owned()
    } else { s.to_string() };
    let (mut ra, mut dem, mut bit) = (vec![], 0u32, 0u32);
    for c in tran.chars().filter(|c| !c.is_whitespace() && *c != '-' && *c != '=') {
        let v = match c.to_ascii_uppercase() { c @ 'A'..='Z' => c as u32 - 65, c @ '2'..='7' => c as u32 - 24, _ => anyhow::bail!("khoá 2FA chỉ gồm chữ A–Z và số 2–7") };
        dem = (dem << 5) | v; bit += 5;
        if bit >= 8 { bit -= 8; ra.push((dem >> bit) as u8); dem &= (1 << bit) - 1; }
    }
    ensure!(ra.len() >= 10, "khoá 2FA quá ngắn");
    Ok(ra)
}
pub fn kiem(s: &str) -> Result<()> { khoa(s).map(|_| ()) }

/// (mã 6 số, còn bao nhiêu giây).
pub fn ma(s: &str, giay: u64) -> Result<(String, u64)> {
    let mut m = Hmac::<sha1::Sha1>::new_from_slice(&khoa(s)?)?;
    m.update(&(giay / 30).to_be_bytes());
    let h = m.finalize().into_bytes();
    let i = (h[19] & 15) as usize;
    let n = u32::from_be_bytes([h[i] & 0x7f, h[i + 1], h[i + 2], h[i + 3]]);
    Ok((format!("{:06}", n % 1_000_000), 30 - giay % 30))
}
