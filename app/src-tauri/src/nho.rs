//! Nhớ khoá của sổ trên máy này: Keychain (Mac) hoặc Credential Manager (Windows). Không ghi khoá ra tệp,
//! không lưu mật khẩu chính. Tệp `nho-may-nay` chỉ ghi "mo" (tự mở) hoặc "khoa" (Owner vừa bấm Khoá sổ).
use anyhow::{anyhow, Result};
use std::path::Path;

pub const TEP: &str = "nho-may-nay";
pub fn che_do(d: &Path) -> Option<String> { std::fs::read_to_string(d.join(TEP)).ok() }
pub fn dat_che_do(d: &Path, tu_mo: bool) -> Result<()> { loi::tep::ghi_chac(&d.join(TEP), if tu_mo { &b"mo"[..] } else { &b"khoa"[..] }) }
pub fn thanh_khoa(b: Vec<u8>) -> Result<[u8; 32]> { b.try_into().map_err(|_| anyhow!("khoá đã nhớ bị hỏng")) }

#[cfg(not(test))]
pub use loi::nho::{cat, lay, quen};
// Bài kiểm không đụng Keychain thật của máy.
#[cfg(test)]
pub use gia::{cat, lay, quen};
#[cfg(test)]
pub mod gia {
    use anyhow::{Context, Result};
    pub static O: std::sync::Mutex<Option<Vec<u8>>> = std::sync::Mutex::new(None);
    pub fn cat(_: &str, _: &str, k: &[u8; 32]) -> Result<()> { *O.lock().unwrap() = Some(k.to_vec()); Ok(()) }
    pub fn lay(_: &str, _: &str) -> Result<Vec<u8>> { O.lock().unwrap().clone().context("chưa nhớ") }
    pub fn quen(_: &str, _: &str) -> Result<()> { *O.lock().unwrap() = None; Ok(()) }
}
