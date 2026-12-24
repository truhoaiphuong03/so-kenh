#![cfg_attr(not(any(debug_assertions, feature = "tu-thu")), windows_subsystem = "windows")]
mod nho;
mod tam;
use anyhow::{anyhow, Context, Result};
use loi::{bang_tinh, dang_nhap as dn, drive::Drive, kenh, ket::{gop_khoa, ChiaKhoa, Khoa, KhoaMoi}, kho::{dong_bo_khoa, dong_bo_voi, mo_tu_xa, Kho, TEP_KHOA}, ma2fa, so, tep, thu};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashMap, HashSet}, path::PathBuf, sync::{atomic::{AtomicU64, Ordering::SeqCst}, Mutex}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;

#[derive(Default)]
struct May {
    kho: Mutex<Option<Kho>>, google: Mutex<Option<Google>>, dang_dong_bo: Mutex<()>, da_dua: Mutex<HashSet<String>>, da_tam: Mutex<std::collections::HashMap<String, tam::DaDua>>, luot_cho: AtomicU64, luot_chep: AtomicU64,
    gmail: Mutex<HashMap<String, PhienGmail>>, gmail_hong: Mutex<HashMap<String, (Instant, String, String)>>, dang_quet: Mutex<()>, phien: AtomicU64,
    /// Mã đã đưa ra từ lúc mở sổ, để giao diện nạp lại (F5) thì vẫn còn. Khoá sổ là quên.
    ma_gan: Mutex<Vec<so::MaMoi>>,
    /// Khoá do bản cũ đưa sang ngay sau khi cập nhật (Mac).
    tiep: Mutex<Option<Khoa>>,
    /// Chìa khoá mang mã khôi phục mới, chờ Owner báo đã ghi ra giấy mới có hiệu lực.
    khoa_cho: Mutex<Option<Vec<u8>>>,
    /// Tệp sổ vừa chọn, chờ nhập mật khẩu.
    tep_so: Mutex<Option<PathBuf>>,
}
/// Phiên đọc của một Gmail; chỉ nằm trong bộ nhớ, khoá sổ là quên.
#[derive(Clone)]
struct PhienGmail { goc: String, truy_cap: String, het: u64, luot_cuoi: u64, da_doc: HashSet<String> }
#[derive(Clone)]
struct Google { id: String, bi_mat: String, lam_moi: String }
type Kq<T> = std::result::Result<T, String>;
fn loi<T>(r: Result<T>) -> Kq<T> { r.map_err(|e| format!("{e:#}")) }

const SAI_MK: &str = "mật khẩu chính không đúng";
const SAI_MA: &str = "mã khôi phục không đúng";
const THU_MUC: &str = "So Kenh - Du lieu";
fn thu_muc<R: Runtime>(a: &AppHandle<R>) -> Result<PathBuf> { let p = a.path().app_data_dir()?; std::fs::create_dir_all(&p)?; Ok(p) }
fn mo_web<R: Runtime>(a: &AppHandle<R>, u: &str) -> Result<()> { a.opener().open_url(u, None::<&str>).map_err(|e| anyhow!("không mở được trình duyệt: {e}")) }

fn ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64 }
fn giay() -> u64 { ms() / 1000 }
fn voi_kho<T>(m: &May, f: impl FnOnce(&mut Kho) -> Result<T>) -> Result<T> {
    f(m.kho.lock().unwrap().as_mut().context("chưa mở kho")?)
}
/// Máy chưa có chìa khoá mà còn tệp dữ liệu lẻ (lần trước tắt ngang): để riêng ra, không ghi đè.
fn don_cho_kho_moi<R: Runtime>(a: &AppHandle<R>) -> Result<()> {
    let d = thu_muc(a)?;
    anyhow::ensure!(!d.join(TEP_KHOA).exists(), "máy này đã có sổ");
    let luc = ms();
    for duoi in ["", "-wal", "-shm"] { let f = d.join(format!("kho.db{duoi}")); if f.exists() { std::fs::rename(f, d.join(format!("kho-le-{luc}.db{duoi}")))?; } }
    Ok(())
}
fn dat_kho<R: Runtime>(a: &AppHandle<R>, m: &May, dek: Khoa) -> Result<()> {
    let mut k = Kho::mo(&thu_muc(a)?.join("kho.db"), dek)?;
    let may = format!("thiet_bi:{}", k.thiet_bi);
    if k.doc(&may, "ten")?.is_none() { k.ghi(&may, "ten", Some(if cfg!(windows) { "Máy Windows" } else { "MacBook" }))?; }
    // Mỗi ngày một bản sao lưu; hỏng (đầy ổ...) thì vẫn cho mở kho.
    let hom_nay = (giay() / 86400).to_string();
    if k.doc_cuc_bo("sao_luu_ngay")?.as_deref() != Some(&hom_nay) && k.sao_luu("hang-ngay").is_ok() { k.ghi_cuc_bo("sao_luu_ngay", &hom_nay)?; }
    let mut g = m.google.lock().unwrap();
    match &*g {
        // Google đã nối trước khi có kho (máy thứ hai) thì cất vào kho.
        Some(x) => k.ghi_cuc_bo("google", &json!([x.id, x.bi_mat, x.lam_moi]).to_string())?,
        None => if let Some(s) = k.doc_cuc_bo("google")? {
            let [id, bi_mat, lam_moi]: [String; 3] = serde_json::from_str(&s)?;
            *g = Some(Google { id, bi_mat, lam_moi });
        }
    }
    drop(g); // Không giữ hai ổ khoá một lúc, kẻo kẹt chéo với lệnh khác.
    *m.kho.lock().unwrap() = Some(k);
    Ok(())
}
fn mo_drive(m: &May) -> Result<Drive> {
    let g = m.google.lock().unwrap().clone().context("chưa kết nối Google Drive")?;
    Drive::mo(&dn::lam_moi(&dn::google(), &g.id, Some(&g.bi_mat), &g.lam_moi)?.truy_cap, THU_MUC)
}

#[tauri::command(async)]
fn trang_thai<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<Value> {
    loi((|| {
        let co_google = m.google.lock().unwrap().is_some();
        let k = m.kho.lock().unwrap(); let nho = nho::che_do(&thu_muc(&a)?);
        Ok(json!({ "nho": nho.is_some(), "tu_mo": nho.as_deref() == Some("mo"), "phien_ban": a.package_info().version.to_string(), "co_kho": thu_muc(&a)?.join(TEP_KHOA).exists(), "dang_mo": k.is_some(),
            "google": co_google, "he": std::env::consts::OS, "thiet_bi": k.as_ref().map(|k| k.thiet_bi.clone()) }))
    })())
}
#[tauri::command(async)]
fn khoa_kho<R: Runtime>(a: AppHandle<R>, m: State<May>, tay: bool) {
    // Tự tay khoá thì lần sau phải nhập mật khẩu chính, kể cả khi mở lại app.
    if let Ok(d) = thu_muc(&a) { if tay && nho::che_do(&d).is_some() && nho::dat_che_do(&d, false).is_err() { let _ = std::fs::remove_file(d.join(nho::TEP)); } }
    m.luot_cho.fetch_add(1, SeqCst); m.phien.fetch_add(1, SeqCst);
    *m.kho.lock().unwrap() = None; *m.google.lock().unwrap() = None; m.da_dua.lock().unwrap().clear(); m.da_tam.lock().unwrap().clear(); m.gmail.lock().unwrap().clear(); m.gmail_hong.lock().unwrap().clear(); m.ma_gan.lock().unwrap().clear();
}

#[tauri::command(async)]
fn danh_sach(m: State<May>) -> Kq<Vec<so::BanGhi>> { loi(voi_kho(&m, |k| so::danh_sach(k))) }
#[tauri::command(async)]
fn luu(m: State<May>, id: Option<String>, loai: String, o: so::O, noi: Option<BTreeMap<String, String>>) -> Kq<String> { loi(voi_kho(&m, |k| so::luu_noi(k, id.as_deref(), &loai, &o, &noi.unwrap_or_default()))) }
/// Tên, ảnh, số liệu công khai của một kênh. Chỉ gọi khi người dùng gõ username hoặc bấm cập nhật.
#[tauri::command(async)]
fn tim_kenh(username: String) -> Kq<kenh::Kenh> { loi(kenh::tim(kenh::TIKTOK, &username)) }
#[tauri::command(async)]
fn gan_kenh(m: State<May>, id: String, kenh: kenh::Kenh, dien: bool) -> Kq<()> { loi(voi_kho(&m, |k| so::gan_kenh(k, &id, &kenh, dien, (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as u64))) }
#[tauri::command(async)]
fn luu_nhieu(m: State<May>, ids: Vec<String>, loai: String, o: so::O, noi: BTreeMap<String, String>) -> Kq<usize> { loi(voi_kho(&m, |k| so::luu_nhieu(k, &ids, &loai, &o, &noi))) }
#[tauri::command(async)]
fn dat_xoa(m: State<May>, ids: Vec<String>, xoa: bool) -> Kq<()> { loi(voi_kho(&m, |k| so::dat_xoa_nhieu(k, &ids, xoa))) }
#[tauri::command(async)]
fn nhap(m: State<May>, loai: String, dong: Vec<BTreeMap<String, String>>) -> Kq<so::KetQuaNhap> { loi(voi_kho(&m, |k| so::nhap(k, &loai, &dong))) }
#[tauri::command(async)]
fn bi_mat(m: State<May>, id: String, o: String) -> Kq<String> { loi(voi_kho(&m, |k| so::bi_mat(k, &id, &o))) }
#[tauri::command(async)]
fn trung(m: State<May>, id: String, o: String) -> Kq<Vec<Option<String>>> { loi(voi_kho(&m, |k| so::trung(k, &id, &o))) }
#[tauri::command(async)]
fn lich_su(m: State<May>, id: Option<String>, truoc: Option<String>) -> Kq<Vec<so::Dong>> { loi(voi_kho(&m, |k| so::lich_su(k, id.as_deref(), truoc.as_deref()))) }
#[tauri::command(async)]
fn xem_cu(m: State<May>, hlc: String) -> Kq<Option<String>> { loi(voi_kho(&m, |k| so::xem_cu(k, &hlc))) }
#[tauri::command(async)]
fn tra_lai(m: State<May>, hlc: String) -> Kq<()> { loi(voi_kho(&m, |k| so::tra_lai(k, &hlc))) }

fn tinh_2fa(m: &May, id: &str) -> Result<(String, u64)> { ma2fa::ma(&voi_kho(m, |k| so::bi_mat(k, id, "khoa_2fa"))?, giay()) }
#[tauri::command(async)]
fn ma_2fa(m: State<May>, id: String) -> Kq<Value> { loi(tinh_2fa(&m, &id).map(|(ma, con)| json!({ "ma": ma, "con": con }))) }

/// Chép vào bộ nhớ tạm. Bí mật thì 30 giây sau tự xoá, nếu trong đó vẫn là nội dung app vừa chép.
fn chep_vao<R: Runtime>(a: &AppHandle<R>, chu: String, kin: bool) -> Result<()> {
    let bang = || arboard::Clipboard::new().context("không dùng được bộ nhớ tạm");
    // Bí mật thì xin hệ điều hành và app quản lý bộ nhớ tạm đừng lưu vào lịch sử (Win+V, Maccy...).
    let mut b = bang()?;
    let dat = b.set();
    #[cfg(target_os = "macos")]
    let dat = if kin { arboard::SetExtApple::exclude_from_history(dat) } else { dat };
    #[cfg(windows)]
    let dat = if kin { arboard::SetExtWindows::exclude_from_monitoring(dat) } else { dat };
    dat.text(&chu)?;
    drop(b);
    let luot = a.state::<May>().luot_chep.fetch_add(1, SeqCst) + 1;
    if kin {
        let a = a.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(30));
            if a.state::<May>().luot_chep.load(SeqCst) != luot { return; }
            if let Ok(mut b) = bang() { if b.get_text().is_ok_and(|x| x == chu) { let _ = b.clear(); } }
        });
    }
    Ok(())
}
#[tauri::command(async)]
fn chep<R: Runtime>(a: AppHandle<R>, chu: String, kin: bool) -> Kq<()> { loi(chep_vao(&a, chu, kin)) }
/// Chép thẳng từ kho, không đưa bí mật qua giao diện.
#[tauri::command(async)]
fn chep_bi_mat<R: Runtime>(a: AppHandle<R>, m: State<May>, id: String, o: String) -> Kq<()> {
    loi((|| { let v = if o == "ma_2fa" { tinh_2fa(&m, &id)?.0 } else { voi_kho(&m, |k| so::bi_mat(k, &id, &o))? }; chep_vao(&a, v, true) })())
}
#[tauri::command(async)]
fn mo_link<R: Runtime>(a: AppHandle<R>, link: String) -> Kq<()> { loi((|| { anyhow::ensure!(link.starts_with("https://"), "chỉ mở link https://"); mo_web(&a, &link) })()) }

fn muc_sao_luu<R: Runtime>(a: &AppHandle<R>, ten: &str) -> Result<PathBuf> {
    anyhow::ensure!(ten.ends_with(".db") && !ten.contains(['/', '\\']) && !ten.contains(".."), "tên bản sao lưu lạ");
    Ok(thu_muc(a)?.join("sao-luu").join(ten))
}
#[tauri::command(async)]
fn ds_sao_luu<R: Runtime>(a: AppHandle<R>) -> Kq<Vec<Value>> {
    loi((|| {
        let Ok(d) = std::fs::read_dir(thu_muc(&a)?.join("sao-luu")) else { return Ok(vec![]) };
        let mut ds: Vec<(String, u64)> = d.filter_map(|e| { let e = e.ok()?; Some((e.file_name().into_string().ok()?, e.metadata().ok()?.len())) }).filter(|x| x.0.ends_with(".db") && x.1 > 0).collect();
        ds.sort_by(|x, y| y.0.cmp(&x.0));
        Ok(ds.into_iter().map(|(ten, co)| json!({ "luc": ten.get(..13).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0), "ten": ten, "co": co })).collect())
    })())
}
#[tauri::command(async)]
fn sao_luu(m: State<May>) -> Kq<()> { loi(voi_kho(&m, |k| k.sao_luu("tu-bam").map(|_| ()))) }
/// Mở một bản chép của bản sao lưu để đếm hồ sơ; không đụng dữ liệu đang dùng.
fn thu_ban_sao<R: Runtime>(a: &AppHandle<R>, ten: &str, mk: &str) -> Result<([u8; 32], PathBuf, usize)> {
    let dek = mo_khoa(&std::fs::read(thu_muc(a)?.join(TEP_KHOA))?, mk, false)?;
    let tam = thu_muc(a)?.join("khoi-phuc.tam");
    std::fs::copy(muc_sao_luu(a, ten)?, &tam)?;
    let n = Kho::mo(&tam, dek).and_then(|k| Ok(so::danh_sach(&k)?.iter().filter(|b| !b.xoa && b.loai != "cai_dat" && b.loai != "thiet_bi").count())).inspect_err(|_| { let _ = std::fs::remove_file(&tam); })?;
    Ok((dek, tam, n))
}
#[tauri::command(async)]
fn thu_sao_luu<R: Runtime>(a: AppHandle<R>, ten: String, mat_khau: String) -> Kq<usize> {
    loi(thu_ban_sao(&a, &ten, &mat_khau).map(|(_, tam, n)| { let _ = std::fs::remove_file(tam); n }))
}
#[tauri::command(async)]
fn khoi_phuc_sao_luu<R: Runtime>(a: AppHandle<R>, m: State<May>, ten: String, mat_khau: String) -> Kq<usize> {
    loi((|| {
        let _mot_luot = m.dang_dong_bo.try_lock().map_err(|_| anyhow!("đang đồng bộ, hãy thử lại sau ít giây"))?;
        let (dek, tam, n) = thu_ban_sao(&a, &ten, &mat_khau)?;
        voi_kho(&m, |k| k.sao_luu("truoc-khoi-phuc").map(|_| ()))?;
        // Đóng kho rồi mới đổi tệp (đóng xong thì SQLite tự gộp và xoá tệp -wal).
        *m.kho.lock().unwrap() = None;
        let doi = std::fs::rename(&tam, thu_muc(&a)?.join("kho.db"));
        dat_kho(&a, &m, dek)?;
        doi?;
        Ok(n)
    })())
}

#[tauri::command(async)]
fn tao_kho<R: Runtime>(a: AppHandle<R>, m: State<May>, mat_khau: String) -> Kq<String> {
    loi((|| {
        let (ck, dek, ma) = ChiaKhoa::tao(&mat_khau)?;
        don_cho_kho_moi(&a)?;
        tep::ghi_chac(&thu_muc(&a)?.join(TEP_KHOA), &serde_json::to_vec(&ck)?)?;
        dat_kho(&a, &m, dek)?;
        Ok(ma)
    })())
}

#[tauri::command(async)]
fn mo_kho<R: Runtime>(a: AppHandle<R>, m: State<May>, mat_khau: String, bang_ma: bool) -> Kq<()> {
    loi((|| dat_kho(&a, &m, mo_khoa(&std::fs::read(thu_muc(&a)?.join(TEP_KHOA))?, &mat_khau, bang_ma)?))())
}

/// Mở chìa khoá bằng mật khẩu chính hoặc mã khôi phục.
fn mo_khoa(tep: &[u8], chu: &str, bang_ma: bool) -> Result<Khoa> {
    let c = ChiaKhoa::doc(tep)?;
    if bang_ma { c.mo_bang_ma(chu).map_err(|_| anyhow!(SAI_MA)) } else { c.mo_bang_mat_khau(chu).map_err(|_| anyhow!(SAI_MK)) }
}
/// Xác nhận người đang ngồi máy biết mật khẩu, và chìa khoá đúng là của sổ đang mở.
fn xac_nhan<R: Runtime>(a: &AppHandle<R>, m: &May, chu: &str, bang_ma: bool) -> Result<(Vec<u8>, Khoa)> {
    let cu = std::fs::read(thu_muc(a)?.join(TEP_KHOA))?;
    let dek = mo_khoa(&cu, chu, bang_ma)?;
    anyhow::ensure!(voi_kho(m, |k| Ok(*k.khoa() == dek))?, "chìa khoá không khớp với sổ đang mở");
    Ok((cu, dek))
}
#[tauri::command(async)]
fn doi_mat_khau<R: Runtime>(a: AppHandle<R>, m: State<May>, cu: String, bang_ma: bool, moi: String) -> Kq<()> {
    loi((|| {
        let _mot_luot = m.dang_dong_bo.lock().unwrap();
        let (tep, dek) = xac_nhan(&a, &m, &cu, bang_ma)?;
        let (b, _) = ChiaKhoa::doi(&tep, &dek, Some(&moi), false, ms())?;
        // Thử mở bằng mật khẩu mới trước khi thay tệp.
        anyhow::ensure!(mo_khoa(&b, &moi, false)? == dek, "tạo khoá mới bị lỗi, mật khẩu cũ vẫn dùng được");
        tep::ghi_chac(&thu_muc(&a)?.join(TEP_KHOA), &b)
    })())
}
/// Tạo mã khôi phục mới nhưng chưa dùng; mã cũ còn hiệu lực tới khi gọi `xong_ma_moi`.
#[tauri::command(async)]
fn ma_khoi_phuc_moi<R: Runtime>(a: AppHandle<R>, m: State<May>, mat_khau: String) -> Kq<String> {
    loi((|| {
        let (tep, dek) = xac_nhan(&a, &m, &mat_khau, false)?;
        let (b, ma) = ChiaKhoa::doi(&tep, &dek, None, true, ms())?;
        *m.khoa_cho.lock().unwrap() = Some(b);
        ma.context("không tạo được mã")
    })())
}
#[tauri::command(async)]
fn xong_ma_moi<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<()> {
    loi((|| {
        let _mot_luot = m.dang_dong_bo.lock().unwrap();
        let cho = m.khoa_cho.lock().unwrap().clone().context("hãy tạo mã lại từ đầu")?;
        let f = thu_muc(&a)?.join(TEP_KHOA);
        let khoa = voi_kho(&m, |k| Ok(*k.khoa()))?;
        // Gộp chứ không đè: trong lúc Owner ghi mã, mật khẩu chính có thể vừa đổi ở máy kia.
        let moi = gop_khoa(&std::fs::read(&f)?, &cho, &khoa)?.filter(|x| x.ma).context("mã khôi phục vừa được đổi ở máy kia, hãy tạo mã lại")?;
        tep::ghi_chac(&f, &moi.tep)?;
        *m.khoa_cho.lock().unwrap() = None;
        Ok(())
    })())
}

/// Hộp chọn tệp của hệ điều hành; None = người dùng bấm Huỷ. `luu` = tên gợi ý khi lưu.
#[cfg(not(test))]
fn chon_tep<R: Runtime>(a: &AppHandle<R>, luu: Option<&str>, loai: &str, duoi: &[&str]) -> Result<Option<PathBuf>> {
    use tauri_plugin_dialog::DialogExt;
    let mut h = a.dialog().file().add_filter(loai, duoi);
    if let Some(w) = a.get_webview_window("main") { h = h.set_parent(&w); }
    let f = match luu { Some(ten) => h.set_file_name(ten).blocking_save_file(), None => h.blocking_pick_file() };
    Ok(f.map(|x| x.into_path()).transpose()?)
}
#[cfg(test)]
use kiem::chon_tep;
fn ten_tep(ngay: &str, duoi: &str) -> Result<String> {
    anyhow::ensure!(ngay.len() == 10 && ngay.chars().all(|c| c.is_ascii_digit() || c == '-'), "ngày lạ");
    Ok(format!("So-Kenh-{ngay}.{duoi}"))
}
fn ten_cua(f: &std::path::Path) -> String { f.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default() }

#[tauri::command(async)]
fn xuat_so<R: Runtime>(a: AppHandle<R>, m: State<May>, ngay: String) -> Kq<Option<String>> {
    loi((|| {
        let Some(f) = chon_tep(&a, Some(&ten_tep(&ngay, "sokenh")?), "Sổ Kênh", &["sokenh"])? else { return Ok(None) };
        let d = thu_muc(&a)?;
        let ck = std::fs::read(d.join(TEP_KHOA))?;
        voi_kho(&m, |k| tep::dong(k, &ck, &d.join("xuat.tam"), &f))?;
        Ok(Some(ten_cua(&f)))
    })())
}
/// Ghi phần dữ liệu của tệp sổ ra chỗ nháp, làm việc với nó rồi dọn.
fn voi_tep_so<R: Runtime, T>(a: &AppHandle<R>, db: &[u8], f: impl FnOnce(&std::path::Path) -> Result<T>) -> Result<T> {
    let tam = thu_muc(a)?.join("nhan.tam");
    let don = || for duoi in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(tam.with_file_name(format!("nhan.tam{duoi}"))); };
    don();
    std::fs::write(&tam, db)?;
    let r = f(&tam);
    don();
    r
}
#[tauri::command(async)]
fn chon_tep_so<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<Option<String>> {
    loi((|| {
        let Some(f) = chon_tep(&a, None, "Sổ Kênh", &["sokenh"])? else { return Ok(None) };
        tep::mo(&f)?;
        let ten = ten_cua(&f);
        *m.tep_so.lock().unwrap() = Some(f);
        Ok(Some(ten))
    })())
}
/// Máy chưa có sổ: lấy nguyên sổ từ tệp vừa chọn.
#[tauri::command(async)]
fn mo_tep_so<R: Runtime>(a: AppHandle<R>, m: State<May>, mat_khau: String, bang_ma: bool) -> Kq<()> {
    loi((|| {
        let (ck, db) = tep::mo(&m.tep_so.lock().unwrap().clone().context("hãy chọn tệp sổ")?)?;
        let dek = mo_khoa(&ck, &mat_khau, bang_ma)?;
        don_cho_kho_moi(&a)?;
        let d = thu_muc(&a)?;
        voi_tep_so(&a, &db, |tam| { Kho::kiem_tep(tam, &dek)?; drop(Kho::mo(tam, dek)?); Ok(std::fs::rename(tam, d.join("kho.db"))?) })?;
        tep::ghi_chac(&d.join(TEP_KHOA), &ck)?;
        dat_kho(&a, &m, dek)
    })())
}
/// Máy đã có sổ: gộp phần máy kia ghi thêm.
#[tauri::command(async)]
fn gop_tep_so<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<Option<Value>> {
    loi((|| {
        let Some(f) = chon_tep(&a, None, "Sổ Kênh", &["sokenh"])? else { return Ok(None) };
        let _mot_luot = m.dang_dong_bo.lock().unwrap();
        let (ck, db) = tep::mo(&f)?;
        let (tk, khoa) = (thu_muc(&a)?.join(TEP_KHOA), voi_kho(&m, |k| Ok(*k.khoa()))?);
        let moi = gop_khoa(&std::fs::read(&tk)?, &ck, &khoa).context("không gộp được tệp này")?;
        let n = voi_tep_so(&a, &db, |tam| voi_kho(&m, |k| k.gop(tam)))?;
        if let Some(x) = &moi { tep::ghi_chac(&tk, &x.tep)?; }
        Ok(Some(ket_qua(json!({ "them": n }), &moi)))
    })())
}
/// Kèm vào kết quả: máy kia vừa đổi mật khẩu chính hay mã khôi phục, để nhắc Owner.
fn ket_qua(mut v: Value, moi: &Option<KhoaMoi>) -> Value {
    v["doi_mk"] = moi.as_ref().is_some_and(|x| x.mat_khau).into();
    v["doi_ma"] = moi.as_ref().is_some_and(|x| x.ma).into();
    v
}

/// Xuất Excel. Kèm mật khẩu thì phải nhập lại mật khẩu chính.
#[tauri::command(async)]
fn xuat_excel<R: Runtime>(a: AppHandle<R>, m: State<May>, ngay: String, trang: Vec<bang_tinh::Trang>, mat_khau: Option<String>) -> Kq<Option<Value>> {
    loi((|| {
        if let Some(mk) = &mat_khau { xac_nhan(&a, &m, mk, false)?; }
        let Some(f) = chon_tep(&a, Some(&ten_tep(&ngay, "xlsx")?), "Excel", &["xlsx"])? else { return Ok(None) };
        let (b, n) = voi_kho(&m, |k| bang_tinh::xuat(k, &trang, mat_khau.is_some()))?;
        tep::ghi_chac(&f, &b).context("không ghi được tệp, có thể tệp đang mở trong Excel")?;
        Ok(Some(json!({ "ten": ten_cua(&f), "so": n })))
    })())
}
/// Mở danh sách để nhập: Excel trả về các trang, tệp chữ trả về nguyên văn.
#[tauri::command(async)]
fn doc_danh_sach<R: Runtime>(a: AppHandle<R>) -> Kq<Option<Value>> {
    loi((|| {
        let Some(f) = chon_tep(&a, None, "Excel, CSV hoặc tệp chữ", &["xlsx", "xls", "xlsm", "ods", "csv", "tsv", "txt"])? else { return Ok(None) };
        anyhow::ensure!(std::fs::metadata(&f)?.len() <= 20 << 20, "tệp quá lớn, hãy tách ra dưới 20 MB");
        let (ten, b) = (ten_cua(&f), std::fs::read(&f)?);
        if ["csv", "tsv", "txt"].contains(&f.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default().as_str()) {
            let chu = match b.strip_prefix(&[0xff, 0xfe]) {
                Some(x) => String::from_utf16(&x.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()).ok(),
                None => String::from_utf8(b).ok(),
            }.context("không đọc được chữ trong tệp, hãy lưu lại thành Excel (.xlsx) rồi thử lại")?;
            return Ok(Some(json!({ "ten": ten, "chu": chu.trim_start_matches('\u{feff}') })));
        }
        let x = bang_tinh::doc(b)?;
        Ok(Some(json!({ "ten": ten, "trang": x.trang, "bo": x.bo })))
    })())
}

#[tauri::command(async)]
fn dat_mau<R: Runtime>(a: AppHandle<R>, mau: String) -> Kq<()> {
    let t = match mau.as_str() { "sang" => Some(tauri::Theme::Light), "toi" => Some(tauri::Theme::Dark), _ => None };
    a.get_webview_window("main").map_or(Ok(()), |w| w.set_theme(t).map_err(|e| e.to_string()))
}

fn ban<R: Runtime>(a: &AppHandle<R>) -> String { a.package_info().version.to_string() }
/// Mở bằng khoá đã nhớ trên máy này.
#[tauri::command(async)]
fn mo_nho<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<()> {
    loi((|| {
        anyhow::ensure!(nho::che_do(&thu_muc(&a)?).as_deref() == Some("mo"), "hãy nhập mật khẩu chính");
        // Vừa cập nhật trên Mac: khoá do bản cũ đưa sang, cất lại vào Keychain của bản này.
        let k = match m.tiep.lock().unwrap().take() {
            Some(k) => { let _ = nho::cat(&a.config().identifier, &ban(&a), &k); k }
            None => nho::thanh_khoa(nho::lay(&a.config().identifier, &ban(&a))?)?,
        };
        dat_kho(&a, &m, k)
    })())
}
#[tauri::command(async)]
fn dat_nho<R: Runtime>(a: AppHandle<R>, m: State<May>, bat: bool) -> Kq<()> {
    loi((|| {
        let (d, dv) = (thu_muc(&a)?, a.config().identifier.clone());
        if bat { let k = voi_kho(&m, |k| Ok(*k.khoa()))?; nho::cat(&dv, &ban(&a), &k).context("máy không cho nhớ")?; return nho::dat_che_do(&d, true); }
        if nho::che_do(&d).is_none() { return Ok(()); }
        std::fs::remove_file(d.join(nho::TEP))?;
        nho::quen(&dv, &ban(&a))
    })())
}

#[tauri::command(async)]
fn noi_google<R: Runtime>(a: AppHandle<R>, m: State<May>, id: String, bi_mat: String) -> Kq<()> {
    loi((|| {
        let (id, bi_mat) = (id.trim().to_string(), bi_mat.trim().to_string());
        let t = dn::dang_nhap(&dn::google(), &id, Some(&bi_mat), |u| mo_web(&a, u), Duration::from_secs(300))?;
        let g = Google { id, bi_mat, lam_moi: t.lam_moi.unwrap() };
        if let Some(k) = m.kho.lock().unwrap().as_ref() { k.ghi_cuc_bo("google", &json!([g.id, g.bi_mat, g.lam_moi]).to_string())?; }
        *m.google.lock().unwrap() = Some(g);
        Ok(())
    })())
}

/// Máy thứ hai: lấy chìa khoá từ Drive, mở bằng mật khẩu chính, rồi nhận dữ liệu.
#[tauri::command(async)]
fn lay_tu_drive<R: Runtime>(a: AppHandle<R>, m: State<May>, mat_khau: String, bang_ma: bool) -> Kq<Value> {
    loi((|| {
        let (b, dek) = mo_tu_xa(&mo_drive(&m)?, &mat_khau, bang_ma)?.context("trên Drive chưa có sổ nào, hãy nối Google Drive ở máy kia trước")?.context(if bang_ma { SAI_MA } else { SAI_MK })?;
        don_cho_kho_moi(&a)?;
        tep::ghi_chac(&thu_muc(&a)?.join(TEP_KHOA), &b)?;
        dat_kho(&a, &m, dek)?;
        // Sổ đã nằm trên máy và đang mở: rớt mạng từ đây không phải là hỏng, vào sổ rồi app tự đồng bộ tiếp.
        Ok(dong_bo_lam(&a, &m).unwrap_or_else(|_| ket_qua(json!({ "gui": 0, "nhan": 0, "lech_phut": 0 }), &None)))
    })())
}

fn dong_bo_lam<R: Runtime>(a: &AppHandle<R>, m: &May) -> Result<Value> {
    let _mot_luot = m.dang_dong_bo.try_lock().map_err(|_| anyhow!("đang đồng bộ rồi"))?;
    let (d, f) = (mo_drive(m)?, thu_muc(a)?.join(TEP_KHOA));
    let khoa = voi_kho(m, |k| Ok(*k.khoa()))?;
    let doi = dong_bo_khoa(&d, &std::fs::read(&f)?, &khoa)?;
    if let Some(x) = &doi { tep::ghi_chac(&f, &x.tep)?; }
    let (gui, nhan) = dong_bo_voi(&d, &mut |f| voi_kho(m, f))?;
    let lech = d.lech_gio();
    Ok(ket_qua(json!({ "gui": gui, "nhan": nhan, "lech_phut": if lech.abs() > 120 { lech / 60 } else { 0 } }), &doi))
}
#[tauri::command(async)]
fn dong_bo<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<Value> { loi(dong_bo_lam(&a, &m)) }

#[tauri::command(async)]
fn noi_hotmail<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<String> {
    loi((|| {
        let id = voi_kho(&m, |k| k.doc(so::CAI_DAT, "ms_client_id"))?.context("chưa có mã ứng dụng Microsoft, hãy nhập ở Cài đặt")?;
        let t = dn::dang_nhap(&dn::microsoft(), &id, None, |u| mo_web(&a, u), Duration::from_secs(300))?;
        let dc = thu::dia_chi(&t.truy_cap)?;
        voi_kho(&m, |k| so::gan_mail(k, &dc, &id, t.lam_moi.as_deref().context("Microsoft không trả token làm mới")?))
    })())
}

/// Có mã mà Owner đang ở app khác: nhấp nháy trên Dock / thanh tác vụ.
fn nhap_nhay<R: Runtime>(a: &AppHandle<R>, co: bool) {
    if let Some(w) = a.get_webview_window("main").filter(|w| co && !w.is_focused().unwrap_or(true)) { let _ = w.request_user_attention(Some(tauri::UserAttentionType::Critical)); }
}
/// Chờ mã tối đa `giay` giây. Token mới xoay vòng chỉ giữ ở máy này; token gốc đã đồng bộ để máy kia dùng.
#[tauri::command(async)]
fn cho_ma<R: Runtime>(a: AppHandle<R>, m: State<May>, id: String, giay: u64, khac: bool, kp: Option<bool>) -> Kq<Vec<thu::UngVien>> {
    loi((|| {
        let (mail, luot) = (id, m.luot_cho.fetch_add(1, SeqCst) + 1);
        let kp = kp.unwrap_or(false);
        // Mail tạm: đọc ngay trên trang của họ. `kp` = lấy mã Microsoft gửi về mail khôi phục của mail này.
        if let Some(dc) = voi_kho(&m, |k| k.doc(&mail, if kp { "mail_khoi_phuc" } else { "dia_chi" }))?.filter(|d| tam::ten(d).is_some()) {
            let mail = if kp { format!("kp:{mail}") } else { mail };
            // Bấm từ hồ sơ là lượt mới: mã còn trong hộp vẫn hiện lại. "Chờ mã khác" thì bỏ mã đã đưa và mã cũ hơn.
            let da = { let mut g = m.da_tam.lock().unwrap(); if !khac { g.remove(&mail); } g.get(&mail).cloned() };
            let ds = tam::cho(&a, &dc, Instant::now() + Duration::from_secs(giay.min(300)), || m.luot_cho.load(SeqCst) == luot, da.as_ref())?;
            if m.luot_cho.load(SeqCst) != luot { return Ok(vec![]); }
            if ds.iter().any(|u| u.chac) {
                let mut ma = da.map(|d| d.ma).unwrap_or_default(); ma.extend(ds.iter().map(|u| u.ma.clone()));
                m.da_tam.lock().unwrap().insert(mail, tam::DaDua { ma, luc: time::OffsetDateTime::now_utc() });
            }
            nhap_nhay(&a, !ds.is_empty());
            return Ok(ds);
        }
        anyhow::ensure!(!kp, "mail khôi phục không phải @fviainboxes.com, app chưa đọc được");
        let khoa = format!("ms:{mail}");
        anyhow::ensure!(voi_kho(&m, |k| k.doc(&mail, "google_id"))?.is_none(), "Gmail được canh sẵn, mã tự hiện ở Lấy mã");
        let (id, goc, rieng) = voi_kho(&m, |k| Ok((k.doc(&mail, "client_id")?.context("thiếu mã ứng dụng")?, k.doc(&mail, "refresh_token")?.context("chưa kết nối")?, k.doc_cuc_bo(&khoa)?)))?;
        // Lưu kèm token gốc: nếu mail được kết nối lại thì bỏ token riêng cũ.
        let cu = rieng.and_then(|s| serde_json::from_str::<[String; 2]>(&s).ok()).filter(|x| x[0] == goc).map(|x| x[1].clone());
        let xin = |r: &str| dn::lam_moi(&dn::microsoft(), &id, None, r);
        let t = match &cu { Some(r) => xin(r).or_else(|_| xin(&goc))?, None => xin(&goc)? };
        if let Some(r) = &t.lam_moi { voi_kho(&m, |k| k.ghi_cuc_bo(&khoa, &json!([goc, r]).to_string()))?; }
        let tu = (time::OffsetDateTime::now_utc() - time::Duration::minutes(2)).replace_nanosecond(0)?.format(&time::format_description::well_known::Rfc3339)?;
        let het = Instant::now() + Duration::from_secs(giay.min(300));
        let ten = |u: &thu::UngVien| format!("{mail}|{}|{}", u.ma, u.luc);
        let ds = thu::cho(|| thu::thu_moi(thu::GRAPH, &t.truy_cap, &tu), |u| m.da_dua.lock().unwrap().contains(&ten(u)), het, |d| {
            let xong = Instant::now() + d;
            while Instant::now() < xong { if m.luot_cho.load(SeqCst) != luot { return false; } std::thread::sleep(Duration::from_millis(200)); }
            true
        })?;
        m.da_dua.lock().unwrap().extend(ds.iter().filter(|u| u.chac).map(ten));
        nhap_nhay(&a, !ds.is_empty());
        Ok(ds)
    })())
}

#[tauri::command(async)]
fn noi_gmail<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<String> {
    loi((|| {
        let g = m.google.lock().unwrap().clone().context("hãy nối Google Drive ở Cài đặt trước, Gmail dùng chung mã Google đó")?;
        let t = dn::dang_nhap(&dn::gmail(), &g.id, Some(&g.bi_mat), |u| mo_web(&a, u), Duration::from_secs(300))?;
        let dc = thu::dia_chi_gmail(thu::GMAIL, &t.truy_cap).map_err(noi_ro_gmail)?;
        voi_kho(&m, |k| so::gan_mail(k, &dc, &g.id, t.lam_moi.as_deref().context("Google không trả token làm mới")?))
    })())
}
#[tauri::command(async)]
fn ngat_mail(m: State<May>, id: String) -> Kq<()> { loi(voi_kho(&m, |k| { m.gmail.lock().unwrap().remove(&id); so::ngat_mail(k, &id) })) }

/// Đổi lỗi của Google thành việc Owner cần làm.
fn noi_ro_gmail(e: anyhow::Error) -> anyhow::Error {
    let s = format!("{e:#}");
    if s.contains("invalid_client") { anyhow!("mã Google (Client ID, Client secret) trên máy này không còn đúng") }
    else if s.contains("invalid_grant") || s.contains("lỗi 401") { anyhow!("Google đã thu lại quyền đọc, hãy kết nối lại Gmail này") }
    else if s.contains("lỗi 403") { anyhow!("Google chưa cho đọc thư. Hãy kết nối lại và đánh dấu ô cho phép đọc Gmail; nếu vẫn lỗi thì Gmail API chưa được bật") }
    else { e }
}
/// Mở kho cho lượt quét của đúng lần mở sổ này. Sổ đã khoá (kể cả mở lại rồi) thì không ghi gì vào bộ nhớ, để lượt quét mới nhận lại mã.
fn voi_phien<T>(m: &May, phien: u64, f: impl FnOnce(&mut Kho) -> Result<T>) -> Result<T> { voi_kho(m, |k| { anyhow::ensure!(m.phien.load(SeqCst) == phien, "sổ vừa khoá"); f(k) }) }
/// Đọc một Gmail. Chỉ ghi nhớ thư đã đọc khi mã đã sẵn sàng đưa ra, để lỗi giữa chừng không làm mất mã.
fn quet_mot(m: &May, phien: u64, goc_api: &str, id: &str, xin: &dyn Fn(&str) -> Result<dn::Token>) -> Result<Vec<so::MaMoi>> {
    let goc = voi_phien(m, phien, |k| k.doc(id, "refresh_token"))?.context("chưa kết nối")?;
    let cu = m.gmail.lock().unwrap().get(id).cloned();
    let doi = |cu: Option<PhienGmail>| -> Result<PhienGmail> {
        let t = xin(&goc)?;
        let (luot_cuoi, da_doc) = cu.map_or((giay(), HashSet::new()), |x| (x.luot_cuoi, x.da_doc));
        Ok(PhienGmail { goc: goc.clone(), truy_cap: t.truy_cap, het: giay() + t.song_giay.saturating_sub(120), luot_cuoi, da_doc })
    };
    // Kết nối lại thì token gốc đổi: xin quyền mới nhưng vẫn nhớ thư đã đọc.
    let (mut p, moi_xin) = match cu { Some(p) if p.goc == goc && giay() < p.het => (p, false), cu => (doi(cu)?, true) };
    // Lùi 15 phút; máy ngủ hay app bị tạm dừng lâu hơn thì lùi tới lượt đọc cuối, tối đa 6 giờ.
    let luc = giay(); let tu = (luc - 900).min(p.luot_cuoi.saturating_sub(120)).max(luc - 6 * 3600);
    let doc = |p: &PhienGmail| thu::gmail_moi(goc_api, &p.truy_cap, tu, |i| p.da_doc.contains(i));
    let mut r = doc(&p);
    // Quyền đọc ngắn hạn hết sớm hơn dự tính: xin lại một lần rồi mới coi là lỗi.
    if !moi_xin && r.as_ref().is_err_and(|e| format!("{e:#}").contains("lỗi 401")) { p = doi(Some(p))?; r = doc(&p); }
    // Ghi trong lúc giữ kho: sổ vừa khoá thì dừng, không để token nằm lại trong bộ nhớ.
    voi_phien(m, phien, |k| {
        let ra = r.and_then(|(x, du)| { let (ma, ds): (Vec<_>, Vec<_>) = x.into_iter().unzip(); let ra = so::nhan_gmail(k, id, &ds)?; p.da_doc.extend(ma); let mut g = m.ma_gan.lock().unwrap(); g.extend(ra.iter().cloned()); let thua = g.len().saturating_sub(30); g.drain(..thua); if du { p.luot_cuoi = luc; } Ok(ra) });
        m.gmail.lock().unwrap().insert(id.into(), p);
        ra
    })
}
/// Như `quet_mot`, nhưng Gmail đang lỗi thì 30 giây mới thử lại, không làm chậm các Gmail khác. Kết nối lại thì thử ngay.
fn quet_co_nghi(m: &May, phien: u64, id: &str) -> Result<Vec<so::MaMoi>> {
    let (ung_dung, goc) = voi_phien(m, phien, |k| Ok((k.doc(id, "google_id")?.unwrap_or_default(), k.doc(id, "refresh_token")?.unwrap_or_default())))?;
    if let Some((luc, g, chu)) = m.gmail_hong.lock().unwrap().get(id) { if *g == goc && luc.elapsed() < Duration::from_secs(30) { return Err(anyhow!("{chu}")); } }
    let r = quet_mot(m, phien, thu::GMAIL, id, &|goc| {
        let g = m.google.lock().unwrap().clone().context("máy này chưa nối Google Drive")?;
        anyhow::ensure!(g.id == ung_dung, "Gmail này được nối bằng mã Google khác, hãy kết nối lại");
        dn::lam_moi(&dn::gmail(), &g.id, Some(&g.bi_mat), goc)
    }).map_err(noi_ro_gmail);
    voi_phien(m, phien, |_| {
        let mut h = m.gmail_hong.lock().unwrap();
        match &r { Ok(_) => { h.remove(id); } Err(e) => { h.insert(id.into(), (Instant::now(), goc, format!("{e:#}"))); } }
        Ok(())
    })?;
    r
}
/// Xem mọi Gmail đã kết nối một lượt. Trả về mã mới và Gmail nào đang lỗi. `dau` = giao diện vừa mở: kèm các mã đã đưa ra trước đó.
#[tauri::command(async)]
fn quet_ma<R: Runtime>(a: AppHandle<R>, m: State<May>, dau: bool) -> Kq<Value> {
    loi((|| {
        let Ok(_mot) = m.dang_quet.try_lock() else { return Ok(json!({ "moi": [], "loi": [], "cu": null })) };
        let phien = m.phien.load(SeqCst);
        let cu = if dau { m.ma_gan.lock().unwrap().clone() } else { vec![] };
        let ds: Vec<String> = voi_phien(&m, phien, |k| so::danh_sach(k))?.into_iter().filter(|b| !b.xoa && b.ket_noi && b.gmail).map(|b| b.id).collect();
        let (mut moi, mut hong) = (vec![], vec![]);
        for id in ds { match quet_co_nghi(&m, phien, &id) { Ok(x) => moi.extend(x), Err(e) => hong.push(json!({ "id": id, "chu": format!("{e:#}") })) } }
        if let Some(w) = a.get_webview_window("main").filter(|w| !moi.is_empty() && !w.is_focused().unwrap_or(true)) { let _ = w.request_user_attention(Some(tauri::UserAttentionType::Informational)); }
        Ok(json!({ "moi": moi, "loi": hong, "cu": cu }))
    })())
}

#[tauri::command(async)]
fn dung_cho(m: State<May>) { m.luot_cho.fetch_add(1, SeqCst); }

#[tauri::command]
async fn kiem_cap_nhat<R: Runtime>(a: AppHandle<R>) -> Kq<Option<Value>> {
    let u = a.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    Ok(u.map(|u| json!({ "ban": u.version, "noi_dung": u.body })))
}
async fn cai<R: Runtime>(a: &AppHandle<R>) -> Kq<bool> {
    let Some(u) = a.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())? else { return Ok(false) };
    u.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    Ok(true)
}
/// Mac: tự mở bản vừa cài và đưa khoá qua ống dẫn, vì Keychain không cho bản mới đọc mục của bản cũ. Khoá không ghi ra đĩa.
#[cfg(target_os = "macos")]
fn mo_ban_moi<R: Runtime>(a: &AppHandle<R>, k: &Khoa) -> Result<()> {
    use std::{io::Write, process::{Command, Stdio}};
    let mut c = Command::new(tauri::process::current_binary(&a.env())?).env("SK_TIEP", "1").stdin(Stdio::piped()).spawn()?;
    Ok(c.stdin.take().context("không có ống dẫn")?.write_all(k)?)
}
fn nhan_tiep() -> Option<Khoa> {
    use std::io::Read;
    std::env::var_os("SK_TIEP")?;
    std::env::remove_var("SK_TIEP");
    let (g, n) = std::sync::mpsc::channel();
    std::thread::spawn(move || { let mut b = [0; 32]; if std::io::stdin().read_exact(&mut b).is_ok() { let _ = g.send(b); } });
    n.recv_timeout(Duration::from_secs(5)).ok()
}
#[tauri::command]
async fn cap_nhat<R: Runtime>(a: AppHandle<R>) -> Kq<()> {
    // Kho chưa mở thì không sao lưu được: bắt mở trước, trừ khi máy chưa có kho.
    if loi(thu_muc(&a))?.join(TEP_KHOA).exists() {
        loi(voi_kho(&a.state::<May>(), |k| k.sao_luu("truoc-cap-nhat").map(|_| ())).context("hãy mở kho để app sao lưu trước khi cập nhật"))?;
    }
    // Mac: bản mới không đọc được mục Keychain của bản này, nên tự dọn trước khi cài; cài hỏng thì cất lại.
    #[cfg(target_os = "macos")]
    let nho_lai = nho::che_do(&loi(thu_muc(&a))?).and_then(|_| voi_kho(&a.state::<May>(), |k| Ok(*k.khoa())).ok()).inspect(|_| { let _ = nho::quen(&a.config().identifier, &ban(&a)); });
    let kq = cai(&a).await;
    if kq == Ok(true) {
        #[cfg(target_os = "macos")]
        if let Some(k) = nho_lai { *a.state::<May>().kho.lock().unwrap() = None; if mo_ban_moi(&a, &k).is_ok() { a.cleanup_before_exit(); std::process::exit(0) } }
        a.restart()
    }
    #[cfg(target_os = "macos")]
    if let Some(k) = nho_lai { let _ = nho::cat(&a.config().identifier, &ban(&a), &k); }
    kq.and(Err("không có bản mới".into()))
}

fn gan_lenh<R: Runtime>(b: tauri::Builder<R>) -> tauri::Builder<R> {
    b.plugin(tauri_plugin_opener::init()).plugin(tauri_plugin_dialog::init()).manage(May::default()).invoke_handler(tauri::generate_handler![
        trang_thai, tao_kho, mo_kho, mo_nho, dat_nho, khoa_kho, lay_tu_drive, noi_google, dong_bo, danh_sach, tim_kenh, gan_kenh, luu, luu_nhieu, dat_xoa, nhap, bi_mat, trung, lich_su, xem_cu, tra_lai, ma_2fa,
        chep, chep_bi_mat, mo_link, ds_sao_luu, sao_luu, thu_sao_luu, khoi_phuc_sao_luu, noi_hotmail, noi_gmail, ngat_mail, quet_ma, cho_ma, dung_cho, kiem_cap_nhat, cap_nhat,
        doi_mat_khau, ma_khoi_phuc_moi, xong_ma_moi, xuat_so, chon_tep_so, mo_tep_so, gop_tep_so, xuat_excel, doc_danh_sach, dat_mau])
}

fn main() {
    let app = gan_lenh(tauri::Builder::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(tauri::generate_context!())
        .expect("không mở được app");
    *app.state::<May>().tiep.lock().unwrap() = nhan_tiep();
    // Thử bộ cập nhật mà không cần cửa sổ (kiem-thu/tu-cap-nhat.sh).
    #[cfg(feature = "tu-thu")]
    {
        let h = app.handle();
        // Thử đọc mail tạm trên trang thật (kiem-thu/mail-tam.sh).
        if let Ok(dc) = std::env::var("SK_THU_TAM") {
            let h = h.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(1)); let t = Instant::now();
                let giay = std::env::var("SK_THU_GIAY").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
                let kq = tam::cho(&h, &dc, t + Duration::from_secs(giay), || true, None);
                println!("TAM {:.1}s {:?} con-cua-so {}", t.elapsed().as_secs_f32(), kq.map(|d| d.into_iter().map(|u| (u.ma, u.chac, u.tieu_de)).collect::<Vec<_>>()), { std::thread::sleep(Duration::from_secs(1)); h.get_webview_window("mail-tam").is_some() });
                std::process::exit(0);
            });
            app.run(|_, _| {}); return;
        }
        if let Some(k) = *h.state::<May>().tiep.lock().unwrap() { println!("BAN {} NHAN-KHOA {}", h.package_info().version, k == [7; 32]); std::process::exit(0); }
        // Dữ liệu phải còn nguyên qua lần nâng cấp: bản đầu ghi, bản sau đọc lại.
        if let Ok(f) = std::env::var("SK_THU_KHO") {
            let v = h.package_info().version.to_string();
            let mut k = Kho::mo(std::path::Path::new(&f), [7; 32]).expect("mở kho thử");
            if k.doc("thu", "ghi_tu").unwrap().is_none() { k.ghi("thu", "ghi_tu", Some(&v)).unwrap(); }
            k.sao_luu("truoc-cap-nhat").unwrap();
            println!("BAN {v} DU-LIEU-TU {:?}", k.doc("thu", "ghi_tu").unwrap());
        }
        let kq = tauri::async_runtime::block_on(cai(h));
        println!("BAN {} KET-QUA {kq:?}", h.package_info().version);
        // Đưa khoá sang bản vừa cài như lúc cập nhật thật; bản đó tự in kết quả.
        #[cfg(target_os = "macos")]
        if kq == Ok(true) { mo_ban_moi(h, &[7; 32]).unwrap(); std::thread::sleep(Duration::from_secs(3)); }
        std::process::exit(0);
    }
    #[cfg(not(feature = "tu-thu"))]
    app.run(|_, _| {});
}

#[cfg(test)]
mod kiem;
