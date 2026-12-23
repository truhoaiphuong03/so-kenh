#![cfg_attr(not(any(debug_assertions, feature = "tu-thu")), windows_subsystem = "windows")]
mod nho;
use anyhow::{anyhow, Context, Result};
use loi::{dang_nhap as dn, drive::Drive, ket::ChiaKhoa, kho::{dong_bo_voi, Kho, KhoXa}, ma2fa, so, thu};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashSet}, path::PathBuf, sync::{atomic::{AtomicU64, Ordering::SeqCst}, Mutex}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;

#[derive(Default)]
struct May { kho: Mutex<Option<Kho>>, google: Mutex<Option<Google>>, dang_dong_bo: Mutex<()>, da_dua: Mutex<HashSet<String>>, luot_cho: AtomicU64, luot_chep: AtomicU64 }
#[derive(Clone)]
struct Google { id: String, bi_mat: String, lam_moi: String }
type Kq<T> = std::result::Result<T, String>;
fn loi<T>(r: Result<T>) -> Kq<T> { r.map_err(|e| format!("{e:#}")) }

/// Ghi ra tệp tạm rồi đổi tên, để tắt ngang không để lại tệp khoá dở.
fn ghi_chac(f: &std::path::Path, b: &[u8]) -> Result<()> {
    use std::io::Write;
    let tam = f.with_extension("tam");
    let mut t = std::fs::File::create(&tam)?;
    t.write_all(b)?; t.sync_all()?; drop(t);
    Ok(std::fs::rename(tam, f)?)
}
const SAI_MK: &str = "mật khẩu chính không đúng";
const TEP_KHOA: &str = "chia-khoa.json";
const THU_MUC: &str = "So Kenh - Du lieu";
fn thu_muc<R: Runtime>(a: &AppHandle<R>) -> Result<PathBuf> { let p = a.path().app_data_dir()?; std::fs::create_dir_all(&p)?; Ok(p) }
fn mo_web<R: Runtime>(a: &AppHandle<R>, u: &str) -> Result<()> { a.opener().open_url(u, None::<&str>).map_err(|e| anyhow!("không mở được trình duyệt: {e}")) }

fn giay() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() }
fn voi_kho<T>(m: &May, f: impl FnOnce(&mut Kho) -> Result<T>) -> Result<T> {
    f(m.kho.lock().unwrap().as_mut().context("chưa mở kho")?)
}
fn dat_kho<R: Runtime>(a: &AppHandle<R>, m: &May, dek: [u8; 32]) -> Result<()> {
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
        let k = m.kho.lock().unwrap(); let nho = nho::che_do(&thu_muc(&a)?);
        Ok(json!({ "nho": nho.is_some(), "tu_mo": nho.as_deref() == Some("mo"), "phien_ban": a.package_info().version.to_string(), "co_kho": thu_muc(&a)?.join(TEP_KHOA).exists(), "dang_mo": k.is_some(),
            "google": m.google.lock().unwrap().is_some(), "thiet_bi": k.as_ref().map(|k| k.thiet_bi.clone()) }))
    })())
}
#[tauri::command(async)]
fn khoa_kho<R: Runtime>(a: AppHandle<R>, m: State<May>, tay: bool) {
    // Tự tay khoá thì lần sau phải nhập mật khẩu chính, kể cả khi mở lại app.
    if let Ok(d) = thu_muc(&a) { if tay && nho::che_do(&d).is_some() && nho::dat_che_do(&d, false).is_err() { let _ = std::fs::remove_file(d.join(nho::TEP)); } }
    m.luot_cho.fetch_add(1, SeqCst);
    *m.kho.lock().unwrap() = None; *m.google.lock().unwrap() = None; m.da_dua.lock().unwrap().clear();
}

#[tauri::command(async)]
fn danh_sach(m: State<May>) -> Kq<Vec<so::BanGhi>> { loi(voi_kho(&m, |k| so::danh_sach(k))) }
#[tauri::command(async)]
fn luu(m: State<May>, id: Option<String>, loai: String, o: so::O, noi: Option<BTreeMap<String, String>>) -> Kq<String> { loi(voi_kho(&m, |k| so::luu_noi(k, id.as_deref(), &loai, &o, &noi.unwrap_or_default()))) }
#[tauri::command(async)]
fn dat_xoa(m: State<May>, id: String, xoa: bool) -> Kq<()> { loi(voi_kho(&m, |k| so::dat_xoa(k, &id, xoa))) }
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
    bang()?.set_text(&chu)?;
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
        let mut ds: Vec<(String, u64)> = d.filter_map(|e| { let e = e.ok()?; Some((e.file_name().into_string().ok()?, e.metadata().ok()?.len())) }).filter(|x| x.0.ends_with(".db")).collect();
        ds.sort_by(|x, y| y.0.cmp(&x.0));
        Ok(ds.into_iter().map(|(ten, co)| json!({ "luc": ten.get(..13).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0), "ten": ten, "co": co })).collect())
    })())
}
#[tauri::command(async)]
fn sao_luu(m: State<May>) -> Kq<()> { loi(voi_kho(&m, |k| k.sao_luu("tu-bam").map(|_| ()))) }
/// Mở một bản chép của bản sao lưu để đếm hồ sơ; không đụng dữ liệu đang dùng.
fn thu_ban_sao<R: Runtime>(a: &AppHandle<R>, ten: &str, mk: &str) -> Result<([u8; 32], PathBuf, usize)> {
    let dek = serde_json::from_slice::<ChiaKhoa>(&std::fs::read(thu_muc(a)?.join(TEP_KHOA))?)?.mo_bang_mat_khau(mk).map_err(|_| anyhow!(SAI_MK))?;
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
        let f = thu_muc(&a)?.join(TEP_KHOA);
        anyhow::ensure!(!f.exists(), "máy này đã có kho");
        let (ck, dek, ma) = ChiaKhoa::tao(&mat_khau)?;
        ghi_chac(&f, &serde_json::to_vec(&ck)?)?;
        dat_kho(&a, &m, dek)?;
        Ok(ma)
    })())
}

#[tauri::command(async)]
fn mo_kho<R: Runtime>(a: AppHandle<R>, m: State<May>, mat_khau: String, bang_ma: bool) -> Kq<()> {
    loi((|| {
        let ck: ChiaKhoa = serde_json::from_slice(&std::fs::read(thu_muc(&a)?.join(TEP_KHOA))?)?;
        dat_kho(&a, &m, if bang_ma { ck.mo_bang_ma(&mat_khau).map_err(|_| anyhow!("mã khôi phục không đúng"))? } else { ck.mo_bang_mat_khau(&mat_khau).map_err(|_| anyhow!(SAI_MK))? })
    })())
}

fn ban<R: Runtime>(a: &AppHandle<R>) -> String { a.package_info().version.to_string() }
/// Mở bằng khoá đã nhớ trên máy này.
#[tauri::command(async)]
fn mo_nho<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<()> {
    loi((|| {
        anyhow::ensure!(nho::che_do(&thu_muc(&a)?).as_deref() == Some("mo"), "hãy nhập mật khẩu chính");
        dat_kho(&a, &m, nho::thanh_khoa(nho::lay(&a.config().identifier, &ban(&a))?)?)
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
fn lay_tu_drive<R: Runtime>(a: AppHandle<R>, m: State<May>, mat_khau: String) -> Kq<String> {
    loi((|| {
        let f = thu_muc(&a)?.join(TEP_KHOA);
        anyhow::ensure!(!f.exists(), "máy này đã có kho");
        let b = mo_drive(&m)?.tai(TEP_KHOA)?;
        let dek = serde_json::from_slice::<ChiaKhoa>(&b)?.mo_bang_mat_khau(&mat_khau).map_err(|_| anyhow!(SAI_MK))?;
        ghi_chac(&f, &b)?;
        dat_kho(&a, &m, dek)?;
        dong_bo_lam(&a, &m)
    })())
}

fn dong_bo_lam<R: Runtime>(a: &AppHandle<R>, m: &May) -> Result<String> {
    let _mot_luot = m.dang_dong_bo.try_lock().map_err(|_| anyhow!("đang đồng bộ rồi"))?;
    let d = mo_drive(m)?;
    let cua_may = std::fs::read(thu_muc(a)?.join(TEP_KHOA))?;
    if d.liet_ke()?.iter().any(|t| t == TEP_KHOA) {
        anyhow::ensure!(d.tai(TEP_KHOA)? == cua_may, "Drive đang giữ một kho khác với kho trên máy này");
    } else { d.dang(TEP_KHOA, &cua_may)?; }
    let (g, n) = dong_bo_voi(&d, &mut |f| voi_kho(m, f))?;
    let lech = d.lech_gio();
    let nhac = if lech.abs() > 120 { format!("\nĐồng hồ máy này lệch {} phút, hãy bật tự chỉnh giờ.", lech / 60) } else { String::new() };
    Ok(format!("Đã gửi {g} gói, nhận {n} thay đổi{nhac}"))
}
#[tauri::command(async)]
fn dong_bo<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<String> { loi(dong_bo_lam(&a, &m)) }

#[tauri::command(async)]
fn noi_hotmail<R: Runtime>(a: AppHandle<R>, m: State<May>) -> Kq<String> {
    loi((|| {
        let id = voi_kho(&m, |k| k.doc(so::CAI_DAT, "ms_client_id"))?.context("chưa có mã ứng dụng Microsoft, hãy nhập ở Cài đặt")?;
        let t = dn::dang_nhap(&dn::microsoft(), &id, None, |u| mo_web(&a, u), Duration::from_secs(300))?;
        let dc = thu::dia_chi(&t.truy_cap)?;
        voi_kho(&m, |k| so::gan_hotmail(k, &dc, &id, t.lam_moi.as_deref().context("Microsoft không trả token làm mới")?))
    })())
}

/// Chờ mã tối đa `giay` giây. Token mới xoay vòng chỉ giữ ở máy này; token gốc đã đồng bộ để máy kia dùng.
#[tauri::command(async)]
fn cho_ma(m: State<May>, id: String, giay: u64) -> Kq<Vec<thu::UngVien>> {
    loi((|| {
        let (mail, luot) = (id, m.luot_cho.fetch_add(1, SeqCst) + 1);
        let khoa = format!("ms:{mail}");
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
        Ok(ds)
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
    if kq == Ok(true) { a.restart() }
    #[cfg(target_os = "macos")]
    if let Some(k) = nho_lai { let _ = nho::cat(&a.config().identifier, &ban(&a), &k); }
    kq.and(Err("không có bản mới".into()))
}

fn gan_lenh<R: Runtime>(b: tauri::Builder<R>) -> tauri::Builder<R> {
    b.plugin(tauri_plugin_opener::init()).manage(May::default()).invoke_handler(tauri::generate_handler![
        trang_thai, tao_kho, mo_kho, mo_nho, dat_nho, khoa_kho, lay_tu_drive, noi_google, dong_bo, danh_sach, luu, dat_xoa, nhap, bi_mat, trung, lich_su, xem_cu, tra_lai, ma_2fa,
        chep, chep_bi_mat, mo_link, ds_sao_luu, sao_luu, thu_sao_luu, khoi_phuc_sao_luu, noi_hotmail, cho_ma, dung_cho, kiem_cap_nhat, cap_nhat])
}

fn main() {
    let app = gan_lenh(tauri::Builder::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(tauri::generate_context!())
        .expect("không mở được app");
    // Thử bộ cập nhật mà không cần cửa sổ (kiem-thu/tu-cap-nhat.sh).
    #[cfg(feature = "tu-thu")]
    {
        let h = app.handle();
        // Dữ liệu phải còn nguyên qua lần nâng cấp: bản đầu ghi, bản sau đọc lại.
        if let Ok(f) = std::env::var("SK_THU_KHO") {
            let v = h.package_info().version.to_string();
            let mut k = Kho::mo(std::path::Path::new(&f), [7; 32]).expect("mở kho thử");
            if k.doc("thu", "ghi_tu").unwrap().is_none() { k.ghi("thu", "ghi_tu", Some(&v)).unwrap(); }
            k.sao_luu("truoc-cap-nhat").unwrap();
            println!("BAN {v} DU-LIEU-TU {:?}", k.doc("thu", "ghi_tu").unwrap());
        }
        println!("BAN {} KET-QUA {:?}", h.package_info().version, tauri::async_runtime::block_on(cai(h)));
        std::process::exit(0);
    }
    #[cfg(not(feature = "tu-thu"))]
    app.run(|_, _| {});
}

#[cfg(test)]
mod kiem;
