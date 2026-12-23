use loi::{ket::ngau_nhien, kho::*, ma2fa, so::*};
use std::collections::BTreeMap;

struct Tam(std::path::PathBuf);
impl Drop for Tam { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
fn kho() -> (Tam, Kho) {
    let p = std::env::temp_dir().join(format!("sk-so-{}", uuid::Uuid::now_v7())); std::fs::create_dir_all(&p).unwrap();
    let k = Kho::mo(&p.join("k.db"), ngau_nhien()).unwrap(); (Tam(p), k)
}
fn o(ds: &[(&str, &str)]) -> O { ds.iter().map(|(a, b)| (a.to_string(), Some(b.to_string()))).collect() }
fn d(ds: &[(&str, &str)]) -> BTreeMap<String, String> { ds.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }
fn tim(k: &Kho, id: &str) -> BanGhi { danh_sach(k).unwrap().into_iter().find(|b| b.id == id).unwrap() }

#[test]
fn ma_2fa_dung_theo_rfc_6238() {
    let s = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"; // "12345678901234567890"
    for (t, m) in [(59, "287082"), (1111111109, "081804"), (1234567890, "005924"), (20000000000, "353130")] { assert_eq!(ma2fa::ma(s, t).unwrap().0, m); }
    assert_eq!(ma2fa::ma("gezd gnbv gy3t qojq gezd gnbv gy3t qojq", 59).unwrap(), ("287082".into(), 1));
    assert_eq!(ma2fa::ma(&format!("otpauth://totp/TikTok:a?secret={s}&issuer=TikTok"), 59).unwrap().0, "287082");
    assert!(ma2fa::ma("abc1", 0).is_err());
    assert!(ma2fa::ma(&format!("otpauth://totp/a?secret={s}&digits=8"), 59).is_err());
}

#[test]
fn luu_sua_xoa_va_che_bi_mat() {
    let (_t, mut k) = kho();
    let m = luu(&mut k, None, "mail", &o(&[("dia_chi", " Ga@Hotmail.com "), ("mat_khau", " có cách ")])).unwrap();
    let t = luu(&mut k, None, "tk", &o(&[("username", "https://www.tiktok.com/@Ga.Con?x=1"), ("mail", &m), ("gia", "150.000đ"), ("ngay_mua", "3/12/2026")])).unwrap();
    let b = tim(&k, &t);
    assert_eq!((b.o["username"].as_str(), b.o["gia"].as_str(), b.o["ngay_mua"].as_str()), ("ga.con", "150000", "2026-12-03"));
    let b = tim(&k, &m);
    assert_eq!(b.o["dia_chi"], "ga@hotmail.com"); assert_eq!(b.co, ["mat_khau"]);
    assert!(!serde_json::to_string(&danh_sach(&k).unwrap()).unwrap().contains("có cách"));
    assert_eq!(bi_mat(&k, &m, "mat_khau").unwrap(), " có cách ", "mật khẩu giữ nguyên khoảng trắng");

    for sai in [&[("ngay_mua", "31/02/2026")][..], &[("gia", "rẻ")], &[("trang_thai", "x")], &[("la", "x")], &[("mail", "may:1")], &[("username", ""), ("ten", "")], &[("link", "javascript:1")], &[("khoa_2fa", "0189")]] {
        assert!(luu(&mut k, Some(&t), "tk", &o(sai)).is_err(), "{sai:?}");
    }
    assert!(luu(&mut k, None, "mail", &o(&[("dia_chi", "khongphaimail")])).is_err());
    assert!(luu(&mut k, None, "tk", &o(&[("ghi_chu", "x")])).is_err());

    // Lưu lại y hệt thì không sinh thêm lịch sử.
    let n = lich_su(&k, None, None).unwrap().len();
    luu(&mut k, Some(&t), "tk", &o(&[("gia", "150000")])).unwrap();
    assert_eq!(lich_su(&k, None, None).unwrap().len(), n);

    dat_xoa(&mut k, &t, true).unwrap(); assert!(tim(&k, &t).xoa);
    dat_xoa(&mut k, &t, false).unwrap(); assert!(!tim(&k, &t).xoa);
}

#[test]
fn lich_su_che_mat_khau_va_tra_lai_duoc() {
    let (_t, mut k) = kho();
    let m = luu(&mut k, None, "mail", &o(&[("dia_chi", "a@hotmail.com"), ("mat_khau", "cu-111")])).unwrap();
    luu(&mut k, Some(&m), "mail", &o(&[("mat_khau", "moi-222")])).unwrap();
    gan_hotmail(&mut k, "A@hotmail.com", "app", "token-kin").unwrap();
    assert_eq!(danh_sach(&k).unwrap().len(), 1, "nối vào mail có sẵn"); assert!(tim(&k, &m).ket_noi);
    let ls = lich_su(&k, Some(&m), None).unwrap();
    let chu = serde_json::to_string(&ls).unwrap();
    for x in ["cu-111", "moi-222", "token-kin", "refresh_token"] { assert!(!chu.contains(x), "lộ {x}"); }
    assert!(bi_mat(&k, &m, "refresh_token").is_err());
    let cu = ls.iter().filter(|d| d.o == "mat_khau").next_back().unwrap();
    assert_eq!(xem_cu(&k, &cu.hlc).unwrap().as_deref(), Some("cu-111"));
    tra_lai(&mut k, &cu.hlc).unwrap();
    assert_eq!(bi_mat(&k, &m, "mat_khau").unwrap(), "cu-111");
    let token = k.lich_su(Some(&m), None, 50).unwrap().into_iter().find(|t| t.o == "refresh_token").unwrap().hlc;
    assert!(xem_cu(&k, &token).is_err() && tra_lai(&mut k, &token).is_err());
}

#[test]
fn nhap_danh_sach_noi_mail_may_ip() {
    let (_t, mut k) = kho();
    let ds = [
        d(&[("username", "@ga1"), ("mat_khau", "p1"), ("mail", "A@hotmail.com"), ("mat_khau_mail", "pm"), ("may", "M01"), ("ip", "HN-1")]),
        d(&[("username", "ga2"), ("mail", "a@hotmail.com"), ("may", "m01")]),
        d(&[("username", "GA1")]), d(&[]),
    ];
    let r = nhap(&mut k, "tk", &ds).unwrap();
    assert_eq!((r.them, r.bo_qua.len(), r.loi.len()), (2, 1, 0), "{r:?}");
    let b = danh_sach(&k).unwrap();
    let dem = |l: &str| b.iter().filter(|x| x.loai == l).count();
    assert_eq!((dem("tk"), dem("mail"), dem("may"), dem("ip")), (2, 1, 1, 1));
    let tk: Vec<_> = b.iter().filter(|x| x.loai == "tk").collect();
    assert_eq!(tk[0].o["mail"], tk[1].o["mail"]);
    assert_eq!(bi_mat(&k, &tk[0].o["mail"], "mat_khau").unwrap(), "pm");
    // Một dòng lỗi: không nhập dòng nào, báo đúng dòng.
    let r = nhap(&mut k, "tk", &[d(&[("username", "ga3"), ("mail", "moi@x.com")]), d(&[("username", "ga4"), ("ngay_mua", "hôm qua")])]).unwrap();
    assert_eq!(r.them, 0); assert!(r.loi[0].starts_with("Dòng 2"));
    assert_eq!(danh_sach(&k).unwrap().len(), 5);
}

#[test]
fn mo_danh_sach_lon_van_nhanh() {
    let (_t, mut k) = kho();
    let ds: Vec<_> = (0..1000).map(|i| d(&[("username", &format!("kenh{i}")), ("mat_khau", "x"), ("mail", &format!("m{i}@hotmail.com")), ("nhom", "gà"), ("gia", "1000"), ("ngay_mua", "2026-01-02")])).collect();
    assert_eq!(nhap(&mut k, "tk", &ds).unwrap().them, 1000);
    let t = std::time::Instant::now();
    assert_eq!(danh_sach(&k).unwrap().len(), 2000);
    println!("đọc 2000 hồ sơ: {:?}", t.elapsed());
    assert!(t.elapsed().as_millis() < 1000);
}

#[test]
fn luu_kem_noi_hong_thi_khong_tao_thua() {
    let (_t, mut k) = kho();
    let noi = d(&[("mail", "Moi@hotmail.com"), ("may", "ĐT 1")]);
    assert!(luu_noi(&mut k, None, "tk", &o(&[("username", "a"), ("gia", "rẻ")]), &noi).is_err());
    assert_eq!(danh_sach(&k).unwrap().len(), 0);
    let a = luu_noi(&mut k, None, "tk", &o(&[("username", "a")]), &noi).unwrap();
    let b = luu_noi(&mut k, None, "tk", &o(&[("username", "b")]), &d(&[("mail", "moi@hotmail.com"), ("mail_khoi_phuc", "MOI@hotmail.com"), ("may", "đt 1")])).unwrap();
    assert_eq!(danh_sach(&k).unwrap().len(), 4);
    assert_eq!(tim(&k, &a).o["may"], tim(&k, &b).o["may"]);
    luu_noi(&mut k, Some(&a), "tk", &o(&[]), &d(&[("may", "")])).unwrap();
    assert!(!tim(&k, &a).o.contains_key("may"));
}
