#![cfg_attr(not(any(debug_assertions, feature = "tu-thu")), windows_subsystem = "windows")]
use anyhow::{anyhow, Context, Result};
use loi::{dang_nhap as dn, drive::Drive, ket::ChiaKhoa, kho::{dong_bo_voi, Kho, KhoXa}, thu};
use serde_json::{json, Value};
use std::{collections::HashSet, path::PathBuf, sync::Mutex, time::{Duration, Instant}};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;

#[derive(Default)]
struct May { kho: Mutex<Option<Kho>>, google: Mutex<Option<Google>>, dang_dong_bo: Mutex<()>, da_dua: Mutex<HashSet<String>> }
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
const TEP_KHOA: &str = "chia-khoa.json";
const THU_MUC: &str = "So Kenh - Du lieu thu";
fn thu_muc(a: &AppHandle) -> Result<PathBuf> { let p = a.path().app_data_dir()?; std::fs::create_dir_all(&p)?; Ok(p) }
fn mo_web(a: &AppHandle, u: &str) -> Result<()> { a.opener().open_url(u, None::<&str>).map_err(|e| anyhow!("không mở được trình duyệt: {e}")) }

fn voi_kho<T>(m: &May, f: impl FnOnce(&mut Kho) -> Result<T>) -> Result<T> {
    f(m.kho.lock().unwrap().as_mut().context("chưa mở kho")?)
}
fn dat_kho(a: &AppHandle, m: &May, dek: [u8; 32]) -> Result<()> {
    let k = Kho::mo(&thu_muc(a)?.join("kho.db"), dek)?;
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
fn trang_thai(a: AppHandle, m: State<May>) -> Kq<Value> {
    loi((|| {
        let hotmail: Vec<String> = match m.kho.lock().unwrap().as_ref() {
            Some(k) => k.tat_ca()?.into_iter().filter(|x| x.1 == "refresh_token" && x.2.is_some()).map(|x| x.0).collect(),
            None => vec![],
        };
        Ok(json!({ "phien_ban": a.package_info().version.to_string(), "co_kho": thu_muc(&a)?.join(TEP_KHOA).exists(),
            "dang_mo": m.kho.lock().unwrap().is_some(), "google": m.google.lock().unwrap().is_some(), "hotmail": hotmail }))
    })())
}

#[tauri::command(async)]
fn tao_kho(a: AppHandle, m: State<May>, mat_khau: String) -> Kq<String> {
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
fn mo_kho(a: AppHandle, m: State<May>, mat_khau: String, bang_ma: bool) -> Kq<()> {
    loi((|| {
        let ck: ChiaKhoa = serde_json::from_slice(&std::fs::read(thu_muc(&a)?.join(TEP_KHOA))?)?;
        dat_kho(&a, &m, if bang_ma { ck.mo_bang_ma(&mat_khau)? } else { ck.mo_bang_mat_khau(&mat_khau)? })
    })())
}

#[tauri::command(async)]
fn noi_google(a: AppHandle, m: State<May>, id: String, bi_mat: String) -> Kq<()> {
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
fn lay_tu_drive(a: AppHandle, m: State<May>, mat_khau: String) -> Kq<String> {
    loi((|| {
        let f = thu_muc(&a)?.join(TEP_KHOA);
        anyhow::ensure!(!f.exists(), "máy này đã có kho");
        let b = mo_drive(&m)?.tai(TEP_KHOA)?;
        let dek = serde_json::from_slice::<ChiaKhoa>(&b)?.mo_bang_mat_khau(&mat_khau)?;
        ghi_chac(&f, &b)?;
        dat_kho(&a, &m, dek)?;
        dong_bo_lam(&a, &m)
    })())
}

fn dong_bo_lam(a: &AppHandle, m: &May) -> Result<String> {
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
fn dong_bo(a: AppHandle, m: State<May>) -> Kq<String> { loi(dong_bo_lam(&a, &m)) }

#[tauri::command(async)]
fn doc_thu(m: State<May>) -> Kq<Value> { loi(voi_kho(&m, |k| Ok(json!({ "gia_tri": k.doc("thu", "ghi_chu")?, "trung": k.trung("thu", "ghi_chu")? })))) }
#[tauri::command(async)]
fn ghi_thu(m: State<May>, gia_tri: String) -> Kq<()> { loi(voi_kho(&m, |k| k.ghi("thu", "ghi_chu", Some(&gia_tri)))) }

#[tauri::command(async)]
fn noi_hotmail(a: AppHandle, m: State<May>, id: String) -> Kq<String> {
    loi((|| {
        voi_kho(&m, |_| Ok(()))?;
        let id = id.trim();
        let t = dn::dang_nhap(&dn::microsoft(), id, None, |u| mo_web(&a, u), Duration::from_secs(300))?;
        let dc = thu::dia_chi(&t.truy_cap)?;
        voi_kho(&m, |k| { k.ghi(&dc, "client_id", Some(id))?; k.ghi(&dc, "refresh_token", t.lam_moi.as_deref()) })?;
        Ok(dc)
    })())
}

/// Chờ mã tối đa `giay` giây. Token mới xoay vòng chỉ giữ ở máy này; token gốc đã đồng bộ để máy kia dùng.
#[tauri::command(async)]
fn cho_ma(m: State<May>, mail: String, giay: u64) -> Kq<Vec<thu::UngVien>> {
    loi((|| {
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
        let ds = thu::cho(|| thu::thu_moi(thu::GRAPH, &t.truy_cap, &tu), |u| m.da_dua.lock().unwrap().contains(&ten(u)), het, std::thread::sleep)?;
        m.da_dua.lock().unwrap().extend(ds.iter().filter(|u| u.chac).map(ten));
        Ok(ds)
    })())
}

#[tauri::command]
async fn kiem_cap_nhat(a: AppHandle) -> Kq<Option<Value>> {
    let u = a.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    Ok(u.map(|u| json!({ "ban": u.version, "noi_dung": u.body })))
}
async fn cai(a: &AppHandle) -> Kq<bool> {
    let Some(u) = a.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())? else { return Ok(false) };
    u.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    Ok(true)
}
#[tauri::command]
async fn cap_nhat(a: AppHandle) -> Kq<()> {
    // Kho chưa mở thì không sao lưu được: bắt mở trước, trừ khi máy chưa có kho.
    if loi(thu_muc(&a))?.join(TEP_KHOA).exists() {
        loi(voi_kho(&a.state::<May>(), |k| k.sao_luu("truoc-cap-nhat").map(|_| ())).context("hãy mở kho để app sao lưu trước khi cập nhật"))?;
    }
    if cai(&a).await? { a.restart() } Err("không có bản mới".into()) }

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(May::default())
        .invoke_handler(tauri::generate_handler![trang_thai, tao_kho, mo_kho, noi_google, lay_tu_drive, dong_bo, doc_thu, ghi_thu, noi_hotmail, cho_ma, kiem_cap_nhat, cap_nhat])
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
