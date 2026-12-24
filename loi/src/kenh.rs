//! Tên, ảnh và số liệu công khai của một kênh TikTok, đọc từ khung nhúng mà TikTok cho trang khác dùng (tiktok.com/embed/@ten).
//! Không đăng nhập, không gửi gì của sổ ngoài username.
use crate::{dang_nhap::may_khach, so};
use anyhow::{bail, ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{io::Read, sync::LazyLock, time::Duration};

pub const TIKTOK: &str = "https://www.tiktok.com";
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Kenh { pub username: String, pub id: String, pub ten: String, pub fl: u64, pub dang_fl: u64, pub tim: u64, pub anh: Option<String> }

static DU_LIEU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<script[^>]*id="__FRONTITY_CONNECT_STATE__"[^>]*>(.*?)</script>"#).unwrap());
static MAY_ANH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([a-z0-9-]+\.)+tiktokcdn(-[a-z]+)?\.com$").unwrap());

/// `goc` = TIKTOK, hoặc máy chủ giả khi thử.
pub fn tim(goc: &str, username: &str) -> Result<Kenh> {
    let u = so::sach_username(username).context("hãy nhập username")?;
    ensure!(u.len() <= 64 && u.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'.'), "username “{u}” không đúng, chỉ gồm chữ không dấu, số, dấu chấm và gạch dưới");
    let r = match may_khach().get(&format!("{goc}/embed/@{u}")).timeout(Duration::from_secs(20)).call() {
        Ok(r) => r,
        Err(ureq::Error::Status(400 | 404, _)) => bail!("TikTok không cho xem kênh @{u}. Kiểm lại username; kênh mới, riêng tư hoặc bị khoá cũng có thể không thấy"),
        Err(ureq::Error::Status(ma, _)) => bail!("TikTok đang từ chối (lỗi {ma}), hãy thử lại sau"),
        Err(ureq::Error::Transport(t)) => bail!("chưa vào được TikTok: lỗi mạng {:?}", t.kind()),
    };
    let mut chu = vec![]; r.into_reader().take(4 << 20).read_to_end(&mut chu).context("chưa đọc được trang TikTok")?;
    let (mut k, link) = doc(&String::from_utf8_lossy(&chu), &u)?;
    k.anh = link.and_then(|l| anh(&l));
    Ok(k)
}

fn doc(html: &str, u: &str) -> Result<(Kenh, Option<String>)> {
    let la = || format!("trang TikTok đã đổi hoặc chặn, chưa đọc được kênh @{u}");
    let v: Value = serde_json::from_str(DU_LIEU.captures(html).with_context(la)?.get(1).unwrap().as_str()).with_context(la)?;
    let i = v["source"]["data"].as_object().and_then(|d| d.values().map(|x| &x["userInfo"]).find(|i| i["uniqueId"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(u)) && i["followerCount"].is_number())).with_context(la)?;
    // TikTok trả số thích kiểu 32 bit, kênh trên 2,1 tỷ lượt thích thì thành số âm.
    let so = |k: &str| { let n = i[k].as_i64().unwrap_or(0); (if n < 0 { n + (1 << 32) } else { n }).max(0) as u64 };
    let id = i["id"].as_str().map(String::from).or(i["id"].as_u64().map(|x| x.to_string())).unwrap_or_default();
    Ok((Kenh { username: u.into(), id, ten: i["nickname"].as_str().unwrap_or("").trim().into(), fl: so("followerCount"), dang_fl: so("followingCount"), tim: so("heartCount"), anh: None }, i["avatarThumbUrl"].as_str().map(String::from)))
}

/// Ảnh đại diện (100x100) thành data:. Hỏng thì thôi, vẫn có tên và số liệu.
fn anh(link: &str) -> Option<String> {
    let l = url::Url::parse(link).ok()?;
    if l.scheme() != "https" || !MAY_ANH.is_match(l.host_str()?) { return None; }
    let r = ureq::AgentBuilder::new().timeout(Duration::from_secs(10)).redirects(0).build().get(link).call().ok().filter(|r| r.status() == 200)?;
    let mut b = vec![]; r.into_reader().take(MAX_ANH + 1).read_to_end(&mut b).ok()?;
    thanh_data(&b)
}
const MAX_ANH: u64 = 100_000;
fn thanh_data(b: &[u8]) -> Option<String> {
    let kieu = match b { [0xff, 0xd8, 0xff, ..] => "jpeg", [0x89, b'P', b'N', b'G', ..] => "png", [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "webp", _ => return None };
    (b.len() as u64 <= MAX_ANH).then(|| format!("data:image/{kieu};base64,{}", B64.encode(b)))
}

#[cfg(test)]
mod kiem {
    use super::*;
    fn trang(i: &str) -> String { format!(r#"<html><script id="x">1</script><script id="__FRONTITY_CONNECT_STATE__" type="application/json">{{"source":{{"data":{{"/embed/@Ga.Con":{{"userInfo":{i}}},"strategy":{{}}}}}}}}</script></html>"#) }
    #[test]
    fn doc_khung_nhung() {
        let (k, l) = doc(&trang(r#"{"id":"6802456532350485506","uniqueId":"ga.con","nickname":" Gà \u0026 Con ","followerCount":1200,"followingCount":5,"heartCount":-1587308490,"avatarThumbUrl":"https:\u002F\u002Fp16-common-sign.tiktokcdn.com\u002Fa.jpeg"}"#), "ga.con").unwrap();
        assert_eq!(k, Kenh { username: "ga.con".into(), id: "6802456532350485506".into(), ten: "Gà & Con".into(), fl: 1200, dang_fl: 5, tim: 2_707_658_806, anh: None });
        assert_eq!(l.as_deref(), Some("https://p16-common-sign.tiktokcdn.com/a.jpeg"));
        // Trang lỗi chỉ có username, trang của kênh khác, trang chặn.
        assert!(doc(&trang(r#"{"uniqueId":"ga.con"}"#), "ga.con").is_err()); assert!(doc(&trang(r#"{"uniqueId":"khac","followerCount":1}"#), "ga.con").is_err()); assert!(doc("<html>", "ga.con").is_err());
    }
    #[test]
    fn anh_dai_dien() {
        assert_eq!(["p16-common-sign.tiktokcdn.com", "p16-sign.tiktokcdn-us.com", "tiktokcdn.com.xau.vn", "xautiktokcdn.com", "127.0.0.1"].map(|h| MAY_ANH.is_match(h)), [true, true, false, false, false]);
        assert!(thanh_data(&[0xff, 0xd8, 0xff, 0xe0]).unwrap().starts_with("data:image/jpeg;base64,")); assert!(thanh_data(b"<svg onload=1>").is_none()); assert!(thanh_data(&[&[0xff, 0xd8, 0xff][..], &vec![0; 100_000]].concat()).is_none());
        assert!(anh("http://p16-common-sign.tiktokcdn.com/a").is_none()); assert!(anh("https://127.0.0.1/a").is_none());
    }
    #[test]
    fn username_la_thi_khong_goi_mang() { for u in ["", "@", "gà con", "a/../b c", "a%2e"] { assert!(tim("http://127.0.0.1:1", u).is_err_and(|e| !format!("{e}").contains("mạng")), "{u}"); } }
}
