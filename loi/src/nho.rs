//! Cất khoá của sổ vào kho mật khẩu của hệ điều hành: Keychain (Mac) hoặc Credential Manager (Windows).
#[cfg(target_os = "macos")]
mod that {
    use anyhow::Result;
    use security_framework::{os::macos::keychain::SecKeychain, passwords as p};
    // Mỗi bản app một mục riêng: macOS không cho bản mới đọc hay sửa mục do bản cũ tạo (đã thử 23/12).
    fn ten(ban: &str) -> String { format!("khoa-so-{ban}") }
    // Chặn hộp hỏi của macOS: sau khi cập nhật, chữ ký app đổi nên Keychain từ chối; khi đó app hỏi mật khẩu chính một lần.
    pub fn cat(dv: &str, ban: &str, k: &[u8; 32]) -> Result<()> {
        let _im = SecKeychain::disable_user_interaction()?;
        let _ = p::delete_generic_password(dv, &ten(ban));
        p::set_generic_password(dv, &ten(ban), k)?;
        anyhow::ensure!(p::get_generic_password(dv, &ten(ban))? == k, "cất xong không đọc lại được");
        Ok(())
    }
    pub fn lay(dv: &str, ban: &str) -> Result<Vec<u8>> { let _im = SecKeychain::disable_user_interaction()?; Ok(p::get_generic_password(dv, &ten(ban))?) }
    pub fn quen(dv: &str, ban: &str) -> Result<()> {
        let _im = SecKeychain::disable_user_interaction()?;
        match p::delete_generic_password(dv, &ten(ban)) { Err(e) if e.code() != -25300 => Err(e.into()), _ => Ok(()) }
    }
}
#[cfg(windows)]
mod that {
    use anyhow::Result;
    use keyring::{Entry, Error};
    fn o(dv: &str) -> Result<Entry> { Ok(Entry::new(dv, "khoa-so")?) }
    pub fn cat(dv: &str, ban: &str, k: &[u8; 32]) -> Result<()> { let _ = ban; Ok(o(dv)?.set_secret(k)?) }
    pub fn lay(dv: &str, ban: &str) -> Result<Vec<u8>> { let _ = ban; Ok(o(dv)?.get_secret()?) }
    pub fn quen(dv: &str, ban: &str) -> Result<()> { let _ = ban; match o(dv)?.delete_credential() { Err(Error::NoEntry) | Ok(()) => Ok(()), Err(e) => Err(e.into()) } }
}

#[cfg(any(target_os = "macos", windows))]
pub use that::{cat, lay, quen};

/// Kho mật khẩu thật của hệ điều hành, dùng tên riêng: SK_NHO=cat|lay|quen|vong cargo test -p loi nho_that -- --ignored --nocapture
#[test]
#[ignore]
#[cfg(any(target_os = "macos", windows))]
fn nho_that() {
    let dv = "click.hoaiphuong.sokenh.kiem-thu";
    let b = &std::env::var("SK_BAN").unwrap_or("1".into());
    match std::env::var("SK_NHO").as_deref() {
        Ok("cat") => println!("CAT {:?}", that::cat(dv, b, &[9; 32])),
        Ok("lay") => println!("LAY {:?}", that::lay(dv, b).map(|v| v == [9; 32])),
        Ok("quen") => println!("QUEN {:?}", that::quen(dv, b)),
        _ => { that::cat(dv, b, &[1; 32]).unwrap(); that::cat(dv, b, &[2; 32]).unwrap(); assert_eq!(that::lay(dv, b).unwrap(), [2; 32]); that::quen(dv, b).unwrap(); that::quen(dv, b).unwrap(); assert!(that::lay(dv, b).is_err()); println!("VONG DAT"); }
    }
}
