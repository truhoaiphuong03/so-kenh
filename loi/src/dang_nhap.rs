//! OAuth cho app máy tính: trình duyệt hệ thống + PKCE + cổng nội bộ. App không thấy mật khẩu.
use crate::ket::ngau_nhien;
use anyhow::{anyhow, bail, Context, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64U, Engine};
use sha2::{Digest, Sha256};
use std::{io::{Read, Write}, net::TcpListener, time::{Duration, Instant}};
use url::Url;

#[derive(Clone)]
pub struct NhaCungCap { pub uy_quyen: String, pub token: String, pub quyen: &'static str, pub may_chu: &'static str, pub them: &'static [(&'static str, &'static str)] }

pub fn microsoft() -> NhaCungCap {
    NhaCungCap {
        uy_quyen: "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize".into(),
        token: "https://login.microsoftonline.com/consumers/oauth2/v2.0/token".into(),
        quyen: "offline_access https://graph.microsoft.com/User.Read https://graph.microsoft.com/Mail.Read",
        // Microsoft bỏ qua số cổng khi địa chỉ trả về là http://localhost.
        may_chu: "localhost", them: &[("prompt", "select_account")],
    }
}
pub fn google() -> NhaCungCap {
    NhaCungCap {
        uy_quyen: "https://accounts.google.com/o/oauth2/v2/auth".into(),
        token: "https://oauth2.googleapis.com/token".into(),
        quyen: "https://www.googleapis.com/auth/drive.file",
        may_chu: "127.0.0.1", them: &[("access_type", "offline"), ("prompt", "consent")],
    }
}

/// Chỉ đọc Gmail. Tách khỏi quyền Drive: Owner cho phép riêng, gỡ riêng.
pub fn gmail() -> NhaCungCap { NhaCungCap { quyen: "https://www.googleapis.com/auth/gmail.readonly", them: &[("access_type", "offline"), ("prompt", "select_account consent")], ..google() } }

#[derive(Clone)]
pub struct Token { pub truy_cap: String, pub lam_moi: Option<String>, pub song_giay: u64 }

pub fn may_khach() -> ureq::Agent { ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).build() }

/// Chỉ lấy mã lỗi, không đưa token hay nội dung trả về vào thông báo.
pub fn loi_http(viec: &str, e: ureq::Error) -> anyhow::Error {
    match e {
        ureq::Error::Status(ma, r) => {
            let v: serde_json::Value = r.into_json().unwrap_or_default();
            let ten = v["error"].as_str().or(v["error"]["code"].as_str()).or(v["error"]["status"].as_str()).unwrap_or("");
            anyhow!("{viec}: máy chủ trả lỗi {ma} {ten}")
        }
        ureq::Error::Transport(t) => anyhow!("{viec}: lỗi mạng {:?}", t.kind()),
    }
}

fn xin_token(n: &NhaCungCap, form: &[(&str, &str)]) -> Result<Token> {
    let v: serde_json::Value = may_khach().post(&n.token).send_form(form).map_err(|e| loi_http("Lấy token", e))?.into_json()?;
    Ok(Token { truy_cap: v["access_token"].as_str().context("thiếu access_token")?.into(), lam_moi: v["refresh_token"].as_str().map(Into::into), song_giay: v["expires_in"].as_u64().unwrap_or(3000) })
}

pub fn dang_nhap(n: &NhaCungCap, client_id: &str, client_secret: Option<&str>, mo_trinh_duyet: impl FnOnce(&str) -> Result<()>, cho: Duration) -> Result<Token> {
    let nghe = TcpListener::bind("127.0.0.1:0")?;
    nghe.set_nonblocking(true)?;
    let ve = format!("http://{}:{}", n.may_chu, nghe.local_addr()?.port());
    let (kiem, state) = (B64U.encode(ngau_nhien::<48>()), B64U.encode(ngau_nhien::<24>()));
    let thu_thach = B64U.encode(Sha256::digest(&kiem));
    let mut u = Url::parse(&n.uy_quyen)?;
    u.query_pairs_mut().extend_pairs([("client_id", client_id), ("response_type", "code"), ("redirect_uri", &ve), ("scope", n.quyen), ("state", &state), ("code_challenge", &thu_thach), ("code_challenge_method", "S256")]).extend_pairs(n.them.iter().copied());
    mo_trinh_duyet(u.as_str())?;
    let ma = cho_ma_ve(&nghe, &state, cho)?;
    let mut form = vec![("client_id", client_id), ("grant_type", "authorization_code"), ("code", &ma), ("redirect_uri", &ve), ("code_verifier", &kiem)];
    if let Some(s) = client_secret { form.push(("client_secret", s)); }
    let t = xin_token(n, &form)?;
    if t.lam_moi.is_none() { bail!("không nhận được quyền dùng lâu dài (refresh token)"); }
    Ok(t)
}

fn cho_ma_ve(nghe: &TcpListener, state: &str, cho: Duration) -> Result<String> {
    let het = Instant::now() + cho;
    while Instant::now() < het {
        let Ok((mut s, _)) = nghe.accept() else { std::thread::sleep(Duration::from_millis(100)); continue };
        s.set_nonblocking(false)?;
        s.set_read_timeout(Some(Duration::from_secs(3)))?;
        let mut b = Vec::new();
        let mut khuc = [0u8; 2048];
        while !b.windows(4).any(|w| w == b"\r\n\r\n") && b.len() < 32_768 {
            match s.read(&mut khuc) { Ok(0) | Err(_) => break, Ok(k) => b.extend_from_slice(&khuc[..k]) }
        }
        let y = String::from_utf8_lossy(&b).into_owned();
        let duong = y.split_whitespace().nth(1).unwrap_or("/");
        let Ok(u) = Url::parse(&format!("http://x{duong}")) else { continue };
        let lay = |k: &str| u.query_pairs().find(|p| p.0 == k).map(|p| p.1.into_owned());
        // Yêu cầu lạ (favicon, trang khác gọi vào) thì bỏ qua, vẫn chờ tiếp.
        if lay("state").as_deref() != Some(state) { let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); continue; }
        let than = "<meta charset=utf-8><p>Xong. Bạn có thể đóng trang này và quay lại Sổ Kênh.</p>";
        let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{than}", than.len());
        if let Some(e) = lay("error") { bail!("đăng nhập bị từ chối: {e}"); }
        return lay("code").context("thiếu mã đăng nhập");
    }
    bail!("hết giờ chờ đăng nhập")
}

pub fn lam_moi(n: &NhaCungCap, client_id: &str, client_secret: Option<&str>, refresh: &str) -> Result<Token> {
    let mut form = vec![("client_id", client_id), ("grant_type", "refresh_token"), ("refresh_token", refresh)];
    if let Some(s) = client_secret { form.push(("client_secret", s)); }
    xin_token(n, &form)
}
