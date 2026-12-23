//! Tệp .sokenh: cả quyển sổ (vẫn mã hoá) kèm chìa khoá đã bọc, để mang sang máy khác hoặc cất ra ổ rời.
//! Bố cục: dấu nhận dạng, độ dài chìa khoá, chìa khoá, dữ liệu, SHA-256 của tất cả phần trước.
use crate::kho::Kho;
use anyhow::{ensure, Context, Result};
use sha2::{Digest, Sha256};
use std::{io::Write, path::Path};

const DAU: &[u8] = b"SOKENH1\n";

/// Ghi ra tệp tạm cạnh đó, đọc lại thấy đúng rồi mới đổi tên: đầy ổ hay tắt ngang thì tệp cũ vẫn còn.
pub fn ghi_chac(f: &Path, b: &[u8]) -> Result<()> {
    let mut ten = f.file_name().context("đường dẫn lạ")?.to_owned(); ten.push(".tam");
    let tam = f.with_file_name(ten);
    let r = (|| {
        let mut t = std::fs::File::create(&tam)?;
        t.write_all(b)?; t.sync_all()?; drop(t);
        ensure!(std::fs::read(&tam)? == b, "ghi xong đọc lại thấy sai");
        Ok(std::fs::rename(&tam, f)?)
    })();
    if r.is_err() { let _ = std::fs::remove_file(&tam); }
    r
}
/// `tam` = chỗ nháp trong thư mục của app; `ra` = nơi người dùng chọn, có thể là USB.
pub fn dong(k: &Kho, chia_khoa: &[u8], tam: &Path, ra: &Path) -> Result<()> {
    let r = k.chep_sach(tam).and_then(|_| Ok(std::fs::read(tam)?));
    let _ = std::fs::remove_file(tam);
    let mut b = [DAU, &(chia_khoa.len() as u32).to_le_bytes(), chia_khoa, &r?].concat();
    b.extend(Sha256::digest(&b));
    ghi_chac(ra, &b).context("không ghi được tệp vào chỗ đã chọn")
}
/// Trả về (chìa khoá, dữ liệu).
pub fn mo(f: &Path) -> Result<(Vec<u8>, Vec<u8>)> {
    const HONG: &str = "tệp bị hỏng hoặc chép chưa xong, hãy xuất lại từ máy kia";
    let b = std::fs::read(f).context("không đọc được tệp")?;
    ensure!(b.starts_with(DAU), "đây không phải tệp sổ của Sổ Kênh");
    let (than, dau) = b.split_at(b.len().checked_sub(32).context(HONG)?);
    ensure!(Sha256::digest(than)[..] == *dau, HONG);
    let r = than.get(DAU.len()..).context(HONG)?;
    let dai = u32::from_le_bytes(r.get(..4).context(HONG)?.try_into()?) as usize;
    let r = &r[4..];
    ensure!(dai < r.len(), HONG);
    Ok((r[..dai].into(), r[dai..].into()))
}
