//! Khoá kho (DEK) ngẫu nhiên, được bọc hai lần: bằng mật khẩu chính và bằng mã khôi phục.
use anyhow::{anyhow, ensure, Context, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chacha20poly1305::{aead::{Aead, KeyInit, Payload}, XChaCha20Poly1305, XNonce};
use hmac::{Hmac, Mac};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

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

/// Giờ đổi gần nhất của từng phần. `goc` = dấu của tệp lúc tạo sổ; `dau` do khoá kho ký, nên sửa tệp trên Drive không giả được.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
struct Doi { mk: u64, ma: u64, goc: String, dau: String }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct ChiaKhoa {
    phien_ban: u32, mat_khau: Boc, khoi_phuc: Boc,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    doi: Option<Doi>,
}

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

fn bam(b: &[u8]) -> String { B64.encode(Sha256::digest(b)) }
fn kiem_mk(mk: &str) -> Result<()> { ensure!(mk.chars().count() >= 10, "mật khẩu chính cần ít nhất 10 ký tự"); Ok(()) }
fn tao_ma() -> String {
    // 32 ký tự không dễ nhầm (bỏ 0 O 1 I) = 160 bit.
    const BANG: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let ky_tu: Vec<char> = ngau_nhien::<32>().iter().map(|b| BANG[(b % 32) as usize] as char).collect();
    ky_tu.chunks(4).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-")
}

impl ChiaKhoa {
    /// Trả về (tệp chìa khoá, DEK, mã khôi phục để in ra giấy).
    pub fn tao(mat_khau: &str) -> Result<(Self, Khoa, String)> {
        kiem_mk(mat_khau)?;
        let (dek, ma) = (ngau_nhien::<32>(), tao_ma());
        let ck = ChiaKhoa { phien_ban: 1, mat_khau: boc(&dek, mat_khau, "mat-khau")?, khoi_phuc: boc(&dek, &chuan_ma(&ma), "khoi-phuc")?, doi: None };
        Ok((ck, dek, ma))
    }
    pub fn doc(tep: &[u8]) -> Result<Self> {
        let c: Self = serde_json::from_slice(tep).context("tệp chìa khoá bị hỏng")?;
        ensure!(c.phien_ban == 1, "chìa khoá do app mới hơn tạo ra, hãy cập nhật app này");
        Ok(c)
    }
    pub fn mo_bang_mat_khau(&self, mk: &str) -> Result<Khoa> { mo(&self.mat_khau, mk, "mat-khau") }
    pub fn mo_bang_ma(&self, ma: &str) -> Result<Khoa> { mo(&self.khoi_phuc, &chuan_ma(ma), "khoi-phuc") }

    /// Giờ đổi (mili giây) của mật khẩu chính và của mã khôi phục; 0 = từ lúc tạo sổ.
    pub fn gio(&self) -> (u64, u64) { self.doi.as_ref().map_or((0, 0), |d| (d.mk, d.ma)) }
    fn goc(&self, tep: &[u8]) -> String { self.doi.as_ref().map_or_else(|| bam(tep), |d| d.goc.clone()) }
    fn ky(&self, dek: &Khoa, (mk, ma): (u64, u64), goc: &str) -> Result<String> {
        let m = |k: &[u8], b: &[u8]| { let mut m = <Hmac<Sha256> as Mac>::new_from_slice(k).expect("HMAC nhận khoá mọi độ dài"); m.update(b); m.finalize().into_bytes() };
        Ok(B64.encode(m(&m(dek, b"so-kenh chia-khoa"), &serde_json::to_vec(&(mk, ma, goc, &self.mat_khau, &self.khoi_phuc))?)))
    }
    /// Cùng nội dung thì luôn ra cùng một tệp, để hai máy tự gộp vẫn ra giống nhau.
    fn dong(mut self, dek: &Khoa, gio: (u64, u64), goc: String) -> Result<Vec<u8>> {
        let dau = self.ky(dek, gio, &goc)?;
        self.doi = Some(Doi { mk: gio.0, ma: gio.1, goc, dau });
        Ok(serde_json::to_vec(&self)?)
    }

    /// Đổi mật khẩu chính và/hoặc tạo mã khôi phục mới. Khoá kho giữ nguyên, nên dữ liệu và bản sao lưu cũ vẫn mở được.
    pub fn doi(tep: &[u8], dek: &Khoa, mk_moi: Option<&str>, ma_moi: bool, bay_gio: u64) -> Result<(Vec<u8>, Option<String>)> {
        let mut c = Self::doc(tep)?;
        let (goc, mut gio) = (c.goc(tep), c.gio());
        if let Some(mk) = mk_moi { kiem_mk(mk)?; c.mat_khau = boc(dek, mk, "mat-khau")?; gio.0 = bay_gio.max(gio.0 + 1); }
        let ma = ma_moi.then(tao_ma);
        if let Some(m) = &ma { c.khoi_phuc = boc(dek, &chuan_ma(m), "khoi-phuc")?; gio.1 = bay_gio.max(gio.1 + 1); }
        Ok((c.dong(dek, gio, goc)?, ma))
    }
}

/// Kết quả gộp: tệp mới cho máy này, và phần nào vừa đổi so với trước.
#[derive(Debug, PartialEq, Clone)]
pub struct KhoaMoi { pub tep: Vec<u8>, pub mat_khau: bool, pub ma: bool }

/// Gộp chìa khoá ở nơi khác vào chìa khoá của máy này: mật khẩu chính và mã khôi phục đều lấy bản đổi sau.
/// None = máy này đã mới nhất. Lỗi nếu là chìa khoá của sổ khác hoặc bị sửa.
pub fn gop_khoa(cua_may: &[u8], noi_khac: &[u8], dek: &Khoa) -> Result<Option<KhoaMoi>> {
    if cua_may == noi_khac { return Ok(None); }
    let (may, kia) = (ChiaKhoa::doc(cua_may)?, ChiaKhoa::doc(noi_khac)?);
    let cung = match &kia.doi { None => bam(noi_khac) == may.goc(cua_may), Some(d) => kia.ky(dek, kia.gio(), &d.goc)? == d.dau };
    ensure!(cung, "đó là chìa khoá của một sổ khác");
    // Trùng giờ (đồng hồ từng chạy sai) thì so nội dung, để hai máy cùng chọn một bản.
    let hon = |k: u64, m: u64, bk: &Boc, bm: &Boc| -> Result<bool> { Ok(bk != bm && (k, bam(&serde_json::to_vec(bk)?)) > (m, bam(&serde_json::to_vec(bm)?))) };
    let (gm, gk) = (may.gio(), kia.gio());
    let (mat_khau, ma) = (hon(gk.0, gm.0, &kia.mat_khau, &may.mat_khau)?, hon(gk.1, gm.1, &kia.khoi_phuc, &may.khoi_phuc)?);
    if !mat_khau && !ma { return Ok(None); }
    let goc = may.goc(cua_may);
    let gio = (if mat_khau { gk.0 } else { gm.0 }, if ma { gk.1 } else { gm.1 });
    let moi = ChiaKhoa { phien_ban: 1, mat_khau: if mat_khau { kia.mat_khau } else { may.mat_khau }, khoi_phuc: if ma { kia.khoi_phuc } else { may.khoi_phuc }, doi: None };
    Ok(Some(KhoaMoi { tep: moi.dong(dek, gio, goc)?, mat_khau, ma }))
}
/// Tên tệp chìa khoá trên kho xa: có giờ đổi từng phần và dấu nội dung.
pub fn ten_khoa(tep: &[u8]) -> Result<String> {
    let (mk, ma) = ChiaKhoa::doc(tep)?.gio();
    let dau: String = Sha256::digest(tep)[..6].iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("chia-khoa-{mk:013}-{ma:013}-{dau}.json"))
}
