//! Kho xa trên Google Drive, quyền drive.file: chỉ thấy tệp do chính app tạo.
use crate::{dang_nhap::{loi_http, may_khach}, kho::KhoXa};
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::{cell::RefCell, collections::BTreeMap, io::Read};

/// `thu_muc[0]` là nơi ghi; đọc ở mọi thư mục của app, phòng khi hai máy cùng tạo một lúc.
pub struct Drive { goc: String, token: String, thu_muc: Vec<String>, ma_tep: RefCell<BTreeMap<String, String>>, lech: i64 }

/// Giờ máy trừ giờ máy chủ (giây), lấy từ tiêu đề Date.
fn do_lech(r: &ureq::Response) -> i64 {
    let xa = r.header("Date").and_then(|d| time::OffsetDateTime::parse(d, &time::format_description::well_known::Rfc2822).ok());
    xa.map_or(0, |x| (time::OffsetDateTime::now_utc() - x).whole_seconds())
}

fn tim(goc: &str, token: &str, q: &str) -> Result<(Vec<(String, String)>, i64)> {
    let (mut ra, mut trang) = (vec![], None::<String>);
    loop {
        let mut y = may_khach().get(&format!("{goc}/drive/v3/files")).set("Authorization", &format!("Bearer {token}")).query("q", q).query("orderBy", "createdTime").query("pageSize", "1000").query("fields", "nextPageToken,files(id,name)");
        if let Some(t) = &trang { y = y.query("pageToken", t); }
        let r = y.call().map_err(|e| loi_http("Đọc Drive", e))?;
        let lech = do_lech(&r);
        let v: Value = r.into_json()?;
        for f in v["files"].as_array().into_iter().flatten() { ra.push((f["name"].as_str().unwrap_or("").into(), f["id"].as_str().unwrap_or("").into())); }
        trang = v["nextPageToken"].as_str().map(Into::into);
        if trang.is_none() { return Ok((ra, lech)); }
    }
}

impl Drive {
    pub fn mo(token: &str, ten: &str) -> Result<Self> { Self::mo_tai("https://www.googleapis.com", token, ten) }
    /// `goc` đổi được để kiểm thử với máy chủ giả.
    pub fn mo_tai(goc: &str, token: &str, ten: &str) -> Result<Self> {
        // Tìm theo nhãn ẩn, không theo tên: Owner đổi tên thư mục vẫn tìm ra.
        let (co, lech) = tim(goc, token, "appProperties has { key='sokenh' and value='kho' } and mimeType='application/vnd.google-apps.folder' and trashed=false")?;
        let thu_muc: Vec<String> = if !co.is_empty() { co.into_iter().map(|f| f.1).collect() } else {
                let v: Value = may_khach().post(&format!("{goc}/drive/v3/files")).set("Authorization", &format!("Bearer {token}")).send_json(json!({"name": ten, "mimeType": "application/vnd.google-apps.folder", "appProperties": {"sokenh": "kho"}})).map_err(|e| loi_http("Tạo thư mục Drive", e))?.into_json()?;
                vec![v["id"].as_str().context("Drive không trả mã thư mục")?.into()]
        };
        let d = Drive { goc: goc.into(), token: token.into(), thu_muc, ma_tep: Default::default(), lech };
        d.liet_ke()?;
        Ok(d)
    }
    pub fn lech_gio(&self) -> i64 { self.lech }
}

impl KhoXa for Drive {
    fn liet_ke(&self) -> Result<Vec<String>> {
        let mut m = BTreeMap::new();
        // Trùng tên thì giữ tệp tạo trước; nội dung giống nhau vì gói không đổi.
        for tm in &self.thu_muc { for (ten, id) in tim(&self.goc, &self.token, &format!("'{tm}' in parents and trashed=false"))?.0 { m.entry(ten).or_insert(id); } }
        *self.ma_tep.borrow_mut() = m;
        Ok(self.ma_tep.borrow().keys().cloned().collect())
    }
    fn tai(&self, ten: &str) -> Result<Vec<u8>> {
        let id = self.ma_tep.borrow().get(ten).cloned().context("không thấy tệp trên Drive")?;
        let mut b = vec![];
        may_khach().get(&format!("{}/drive/v3/files/{id}", self.goc)).query("alt", "media").set("Authorization", &format!("Bearer {}", self.token)).call().map_err(|e| loi_http("Tải từ Drive", e))?.into_reader().take(64 << 20).read_to_end(&mut b)?;
        Ok(b)
    }
    fn dang(&self, ten: &str, du_lieu: &[u8]) -> Result<()> {
        if self.ma_tep.borrow().contains_key(ten) { return Ok(()); }
        let ranh = format!("sk{}", uuid::Uuid::now_v7().simple());
        let mut b = format!("--{ranh}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{}\r\n--{ranh}\r\nContent-Type: application/octet-stream\r\n\r\n", json!({"name": ten, "parents": [self.thu_muc[0]]})).into_bytes();
        b.extend_from_slice(du_lieu);
        b.extend_from_slice(format!("\r\n--{ranh}--").as_bytes());
        let v: Value = may_khach().post(&format!("{}/upload/drive/v3/files?uploadType=multipart&fields=id", self.goc)).set("Authorization", &format!("Bearer {}", self.token)).set("Content-Type", &format!("multipart/related; boundary={ranh}")).send_bytes(&b).map_err(|e| loi_http("Đăng lên Drive", e))?.into_json()?;
        self.ma_tep.borrow_mut().insert(ten.into(), v["id"].as_str().context("Drive không trả mã tệp")?.into());
        Ok(())
    }
}
