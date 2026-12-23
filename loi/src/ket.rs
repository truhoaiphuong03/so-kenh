//! Khoá kho (DEK) ngẫu nhiên, được bọc hai lần: bằng mật khẩu chính và bằng mã khôi phục.
use anyhow::{anyhow, ensure, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chacha20poly1305::{aead::{Aead, KeyInit, Payload}, XChaCha20Poly1305, XNonce};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};

pub type Khoa = [u8; 32];

pub fn ngau_nhien<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    OsRng.fill_bytes(&mut b);
    b
}

/// Kết quả = nonce (24 byte) + bản mã. `gan` buộc bản mã với nơi dùng nó.
pub fn ma_hoa(k: &Khoa, gan: &[u8], ro: &[u8]) -> Vec<u8> {
    let n = ngau_nhien::<24>();
    let mut ra = n.to_vec();
    ra.extend(XChaCha20Poly1305::new(k.into()).encrypt(XNonce::from_slice(&n), Payload { msg: ro, aad: gan }).expect("mã hoá"));
    ra
}

pub fn giai_ma(k: &Khoa, gan: &[u8], goi: &[u8]) -> Result<Vec<u8>> {
    ensure!(goi.len() > 24, "gói quá ngắn");
    XChaCha20Poly1305::new(k.into())
        .decrypt(XNonce::from_slice(&goi[..24]), Payload { msg: &goi[24..], aad: gan })
        .map_err(|_| anyhow!("sai khoá hoặc dữ liệu đã bị sửa"))
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
struct Boc { muoi: String, mem_kib: u32, vong: u32, goi: String }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct ChiaKhoa { phien_ban: u32, mat_khau: Boc, khoi_phuc: Boc }

fn dan_xuat(bi_mat: &str, muoi: &[u8], mem: u32, vong: u32) -> Result<Khoa> {
    // Chặn tệp bị sửa để ép dùng quá nhiều RAM hoặc tham số yếu.
    ensure!((19_456..=1_048_576).contains(&mem) && (1..=20).contains(&vong), "tham số khoá không hợp lệ");
    let p = Params::new(mem, vong, 1, Some(32)).map_err(|e| anyhow!("{e}"))?;
    let mut k = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, p).hash_password_into(bi_mat.as_bytes(), muoi, &mut k).map_err(|e| anyhow!("{e}"))?;
    Ok(k)
}

fn boc(dek: &Khoa, bi_mat: &str, vai: &str) -> Result<Boc> {
    let muoi = ngau_nhien::<16>();
    let (mem_kib, vong) = (65_536, 3);
    let k = dan_xuat(bi_mat, &muoi, mem_kib, vong)?;
    Ok(Boc { muoi: B64.encode(muoi), mem_kib, vong, goi: B64.encode(ma_hoa(&k, vai.as_bytes(), dek)) })
}

fn mo(b: &Boc, bi_mat: &str, vai: &str) -> Result<Khoa> {
    let k = dan_xuat(bi_mat, &B64.decode(&b.muoi)?, b.mem_kib, b.vong)?;
    giai_ma(&k, vai.as_bytes(), &B64.decode(&b.goi)?)?.try_into().map_err(|_| anyhow!("khoá sai độ dài"))
}

fn chuan_ma(m: &str) -> String {
    m.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_uppercase()
}

impl ChiaKhoa {
    /// Trả về (tệp chìa khoá, DEK, mã khôi phục để in ra giấy).
    pub fn tao(mat_khau: &str) -> Result<(Self, Khoa, String)> {
        ensure!(mat_khau.chars().count() >= 10, "mật khẩu chính cần ít nhất 10 ký tự");
        let dek = ngau_nhien::<32>();
        // 32 ký tự không dễ nhầm (bỏ 0 O 1 I) = 160 bit.
        const BANG: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        let ky_tu: Vec<char> = ngau_nhien::<32>().iter().map(|b| BANG[(b % 32) as usize] as char).collect();
        let ma = ky_tu.chunks(4).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-");
        let ck = ChiaKhoa { phien_ban: 1, mat_khau: boc(&dek, mat_khau, "mat-khau")?, khoi_phuc: boc(&dek, &chuan_ma(&ma), "khoi-phuc")? };
        Ok((ck, dek, ma))
    }
    pub fn mo_bang_mat_khau(&self, mk: &str) -> Result<Khoa> { mo(&self.mat_khau, mk, "mat-khau") }
    pub fn mo_bang_ma(&self, ma: &str) -> Result<Khoa> { mo(&self.khoi_phuc, &chuan_ma(ma), "khoi-phuc") }
}
