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
    gan_mail(&mut k, "A@hotmail.com", "app", "token-kin").unwrap();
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

#[test]
fn dan_lai_danh_sach_thi_dien_o_trong_khong_ghi_de() {
    let (_t, mut k) = kho();
    // Mail thêm trước, chưa có mật khẩu; danh sách kênh mang theo mật khẩu mail.
    let m = luu(&mut k, None, "mail", &o(&[("dia_chi", "a@hotmail.com")])).unwrap();
    let r = nhap(&mut k, "tk", &[d(&[("username", "ga1"), ("mat_khau", "p1"), ("mail", "A@hotmail.com"), ("mat_khau_mail", "mp1")])]).unwrap();
    assert_eq!((r.them, r.bo_sung, r.khac.len()), (1, 0, 0));
    assert_eq!(bi_mat(&k, &m, "mat_khau").unwrap(), "mp1", "mật khẩu mail không được rơi mất");
    // Dán lại: điền máy và số điện thoại còn trống, giữ nguyên mật khẩu đang có và báo chỗ khác nhau.
    let r = nhap(&mut k, "tk", &[
        d(&[("username", "@GA1"), ("mat_khau", "p2"), ("sdt", "0901"), ("may", "ĐT 01"), ("mail", "a@hotmail.com"), ("mat_khau_mail", "x")]),
        d(&[("username", "ga1"), ("mat_khau", "p1")]), d(&[("username", "ga2")]),
    ]).unwrap();
    assert_eq!((r.them, r.bo_sung, r.bo_qua.len()), (1, 1, 1));
    let kh = |x: &str| Khac { ten: "ga1".into(), loai: "tk".into(), o: x.into() };
    assert_eq!(r.khac, [kh("mat_khau"), Khac { ten: "a@hotmail.com".into(), loai: "mail".into(), o: "mat_khau".into() }]);
    // Mail khác: là tài khoản khác, không điền ô nào.
    let r = nhap(&mut k, "tk", &[d(&[("username", "ga1"), ("mail", "khac@hotmail.com"), ("mat_khau", "p9"), ("noi_mua", "chợ"), ("ip", "HN-9")])]).unwrap();
    assert_eq!((r.them, r.bo_sung, r.bo_qua.len()), (0, 0, 1)); assert_eq!(r.khac, [kh("mail"), kh("mat_khau")]);
    assert!(danh_sach(&k).unwrap().iter().all(|b| !b.o.contains_key("noi_mua") && b.loai != "ip"));
    let ds = danh_sach(&k).unwrap(); let t = ds.iter().find(|b| b.o.get("username").is_some_and(|x| x == "ga1")).unwrap();
    assert_eq!(bi_mat(&k, &t.id, "mat_khau").unwrap(), "p1"); assert_eq!(t.o["mail"], m); assert_eq!(t.o["sdt"], "0901"); assert!(t.o["may"].starts_with("may:"));
    assert!(!ds.iter().any(|b| b.o.get("dia_chi").is_some_and(|x| x == "khac@hotmail.com")), "không tạo mail thừa");
    // Mail cũ đã xoá thì được nối sang mail trong danh sách.
    dat_xoa(&mut k, &m, true).unwrap();
    let r = nhap(&mut k, "tk", &[d(&[("username", "ga1"), ("mail", "moi@hotmail.com")])]).unwrap();
    assert_eq!((r.bo_sung, r.khac.len()), (1, 0)); assert_ne!(tim(&k, &t.id).o["mail"], m);
    // Một dòng hỏng thì không đổi gì, kể cả phần điền thêm.
    let r = nhap(&mut k, "tk", &[d(&[("username", "ga2"), ("sdt", "0902")]), d(&[("username", "ga3"), ("gia", "rẻ")])]).unwrap();
    assert_eq!((r.them, r.bo_sung, r.loi.len()), (0, 0, 1));
    assert!(!danh_sach(&k).unwrap().iter().any(|b| b.o.get("sdt").is_some_and(|x| x == "0902")));
}

#[test]
fn sua_nhieu_ho_so_mot_lan() {
    let (_t, mut k) = kho();
    let ids: Vec<String> = (0..3).map(|i| luu(&mut k, None, "tk", &o(&[("username", &format!("ga{i}"))])).unwrap()).collect();
    assert_eq!(luu_nhieu(&mut k, &ids, "tk", &o(&[("trang_thai", "ngung"), ("nhom", "Gà")]), &d(&[("may", "ĐT 09"), ("ip", "HN-9")])).unwrap(), 3);
    let ds = danh_sach(&k).unwrap();
    assert!(ids.iter().all(|i| { let b = tim(&k, i); b.o["trang_thai"] == "ngung" && b.o["may"] == tim(&k, &ids[0]).o["may"] }));
    assert_eq!(ds.iter().filter(|b| b.loai == "may").count(), 1, "chỉ tạo một máy");
    let mut hong = ids.clone(); hong.push("mail:1".into());
    assert!(luu_nhieu(&mut k, &hong, "tk", &o(&[("nhom", "X")]), &d(&[("may", "Máy thừa")])).is_err());
    assert!(tim(&k, &ids[0]).o["nhom"] == "Gà" && danh_sach(&k).unwrap().iter().filter(|b| b.loai == "may").count() == 1, "hỏng một thì không đổi cái nào");
    dat_xoa_nhieu(&mut k, &ids, true).unwrap(); assert!(ids.iter().all(|i| tim(&k, i).xoa));
    dat_xoa_nhieu(&mut k, &ids, false).unwrap(); assert!(ids.iter().all(|i| !tim(&k, i).xoa));
}

#[test]
fn excel_xuat_roi_doc_lai_khong_mat_gi() {
    use loi::bang_tinh::{doc, xuat, Trang};
    let (_t, mut k) = kho();
    let r = nhap(&mut k, "tk", &[d(&[("username", "ga1"), ("ten", "=1+1"), ("sdt", "0901234567"), ("id_kenh", "7012345678901234567"), ("mat_khau", "bi-mat-1"), ("mail", "a@hotmail.com"), ("ngay_mua", "3/12/2026"), ("gia", "150.000")])]).unwrap();
    assert_eq!(r.them, 1);
    let cot = |x: &[(&str, &str)]| x.iter().map(|c| (c.0.to_string(), c.1.to_string())).collect::<Vec<_>>();
    let tr = || vec![
        Trang { loai: "tk".into(), ten: "Kênh TikTok".into(), cot: cot(&[("username", "Username"), ("ten", "Tên kênh"), ("sdt", "Số điện thoại"), ("id_kenh", "ID kênh"), ("mat_khau", "Mật khẩu"), ("mail", "Mail đăng nhập"), ("ngay_mua", "Ngày mua"), ("gia", "Giá mua (đồng)"), ("trang_thai", "Trạng thái")]) },
        Trang { loai: "mail".into(), ten: "Mail".into(), cot: cot(&[("dia_chi", "Địa chỉ mail")]) },
    ];
    let (b, n) = xuat(&k, &tr(), true).unwrap(); assert_eq!(n, 2);
    let x = doc(b).unwrap().trang; assert_eq!((x[0].ten.as_str(), x[1].ten.as_str()), ("Kênh TikTok", "Mail"));
    assert_eq!(x[0].dong[1], ["ga1", "=1+1", "0901234567", "7012345678901234567", "bi-mat-1", "a@hotmail.com", "03/12/2026", "150000", "Đang dùng"]);
    assert_eq!(x[1].dong[1], ["a@hotmail.com"]);
    // Không chọn kèm mật khẩu thì cột đó không có trong tệp.
    let x = doc(xuat(&k, &tr(), false).unwrap().0).unwrap().trang; assert!(!x[0].dong[0].contains(&"Mật khẩu".to_string()) && !format!("{:?}", x[0].dong).contains("bi-mat-1"));
    assert!(xuat(&k, &[Trang { loai: "mail".into(), ten: "M".into(), cot: cot(&[("refresh_token", "x")]) }], true).is_err());
    assert!(doc(b"khong phai excel".to_vec()).is_err());
}

#[test]
fn nhap_khong_ghi_nham_sang_kenh_khac() {
    let (_t, mut k) = kho();
    // Tên hiển thị của A trùng username của dòng nhập.
    let a = luu(&mut k, None, "tk", &o(&[("username", "trangtraiga.cu"), ("ten", "gaviet")])).unwrap();
    let r = nhap(&mut k, "tk", &[d(&[("username", "gaviet"), ("mat_khau", "PB"), ("sdt", "901234567")])]).unwrap();
    assert_eq!((r.them, r.bo_sung), (1, 0)); assert!(bi_mat(&k, &a, "mat_khau").is_err() && !tim(&k, &a).o.contains_key("sdt"));
    let b = danh_sach(&k).unwrap().into_iter().find(|b| b.o.get("username").is_some_and(|x| x == "gaviet")).unwrap();
    assert_eq!((bi_mat(&k, &b.id, "mat_khau").unwrap().as_str(), b.o["sdt"].as_str()), ("PB", "0901234567"), "số 0 đầu được trả lại");
    // Không có username, cùng tên nhưng mail khác: không trộn hai tài khoản.
    let r = nhap(&mut k, "tk", &[d(&[("ten", "Ga Con"), ("mail", "a@x.com"), ("mat_khau", "PA")]), d(&[("ten", "Ga Con"), ("mail", "b@x.com"), ("mat_khau", "PB"), ("sdt", "0902")])]).unwrap();
    assert_eq!((r.them, r.bo_sung, r.bo_qua.len()), (1, 0, 1)); assert!(!danh_sach(&k).unwrap().iter().any(|b| b.o.get("sdt").is_some_and(|x| x == "0902")));
    // Hai kênh cùng tên: đòi username chứ không đoán.
    for u in ["x1", "x2"] { luu(&mut k, None, "tk", &o(&[("username", u), ("ten", "Trùng")])).unwrap(); }
    assert!(nhap(&mut k, "tk", &[d(&[("ten", "trùng"), ("mat_khau", "p")])]).unwrap().loi[0].contains("2 kênh cùng tên"));
    // Username rỗng sau khi làm sạch.
    let r = nhap(&mut k, "tk", &[d(&[("username", "@"), ("mat_khau", "1")]), d(&[("username", "https://www.tiktok.com/@"), ("mat_khau", "2")])]).unwrap(); assert_eq!((r.them, r.loi.len()), (0, 2));
    // Máy: tên trước, mã máy sau; mã máy của máy này không lẫn với tên của máy kia.
    let m1 = luu(&mut k, None, "may", &o(&[("ten", "ĐT 1"), ("ma_may", "S22")])).unwrap(); let m2 = luu(&mut k, None, "may", &o(&[("ten", "S22")])).unwrap();
    let t = luu_noi(&mut k, None, "tk", &o(&[("username", "z")]), &d(&[("may", "s22")])).unwrap(); assert_eq!(tim(&k, &t).o["may"], m2);
    nhap(&mut k, "tk", &[d(&[("username", "z2"), ("may", "S22")])]).unwrap(); assert!(danh_sach(&k).unwrap().iter().any(|b| b.o.get("username").is_some_and(|x| x == "z2") && b.o["may"] == m2));
    let r = nhap(&mut k, "may", &[d(&[("ten", "Khác"), ("ma_may", "S22"), ("vi_tri", "kệ")])]).unwrap(); assert_eq!(r.bo_qua.len(), 1); assert!(!tim(&k, &m1).o.contains_key("vi_tri"));
}

#[test]
fn gia_tien_khong_bi_nhan_len() {
    let (_t, mut k) = kho();
    let t = luu(&mut k, None, "tk", &o(&[("username", "a")])).unwrap();
    for (v, dung) in [("33333.33", "33333"), ("12.5", "12"), ("1500000.00", "1500000"), ("1.500.000,00", "1500000"), ("200,000.00", "200000"), ("150.000đ", "150000"), ("1 500 000 ₫", "1500000"), ("0", "0"), ("150000", "150000")] {
        luu(&mut k, Some(&t), "tk", &o(&[("gia", v)])).unwrap(); assert_eq!(tim(&k, &t).o["gia"], dung, "{v}");
    }
    for v in ["33333.333333333336", "1.500000", "150.000000", "200,0000", "1.50.000", "1.500.00", ".5", "12.", "-5", "150k", "1234.567"] { assert!(luu(&mut k, Some(&t), "tk", &o(&[("gia", v)])).is_err(), "{v}"); }
}

#[test]
fn excel_la_thi_noi_ro_trang_nao() {
    use loi::bang_tinh::doc;
    use rust_xlsxwriter::{Format, Formula, Workbook};
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("Danh sach").unwrap();
    ws.write_string(0, 0, "Username").unwrap(); ws.write_string(1, 0, "ga1").unwrap();
    ws.write_number_with_format(1, 1, 1_000_000.0 / 30.0, &Format::new().set_num_format("#,##0")).unwrap();
    ws.write_number_with_format(1, 2, 0.0, &Format::new().set_num_format("dd/mm/yyyy")).unwrap(); ws.write_string(1, 3, "x").unwrap();
    ws.set_formula_result_default("");
    for i in 2..25_000 { ws.write_formula(i, 0, Formula::new("=\"\"").set_result("")).unwrap(); }
    let ws = wb.add_worksheet().set_name("Dài").unwrap(); for i in 0..20_001 { ws.write_string(i, 0, "x").unwrap(); }
    let ws = wb.add_worksheet().set_name("Rộng").unwrap(); ws.write_string(0, 0, "a").unwrap(); ws.write_string(0, 250, "b").unwrap();
    let r = doc(wb.save_to_buffer().unwrap()).unwrap();
    assert_eq!(r.trang.len(), 1); assert_eq!(r.trang[0].dong, [vec!["Username", "", "", ""], vec!["ga1", "33333.333333333336", "", "x"]]);
    assert!(r.bo.len() == 2 && r.bo[0].contains("Dài") && r.bo[0].contains("20.000 dòng") && r.bo[1].contains("Rộng") && r.bo[1].contains("251"), "{:?}", r.bo);
    let (_t, mut k) = kho(); luu(&mut k, None, "tk", &o(&[("username", "a"), ("ghi_chu", &"x".repeat(32_768))])).unwrap();
    let e = loi::bang_tinh::xuat(&k, &[loi::bang_tinh::Trang { loai: "tk".into(), ten: "Kênh".into(), cot: vec![("ghi_chu".into(), "Ghi chú".into())] }], false).unwrap_err().to_string(); assert!(e.contains("Ghi chú") && e.contains("Kênh"), "{e}");
}

#[test]
fn nhap_khong_mat_gi_im_lang() {
    use loi::bang_tinh::doc;
    use rust_xlsxwriter::Workbook;
    let (_t, mut k) = kho();
    // Mật khẩu mail không kèm địa chỉ: điền vào mail đang nối; chưa nối mail nào thì báo lỗi.
    nhap(&mut k, "tk", &[d(&[("username", "ga1"), ("mail", "a@x.com")]), d(&[("username", "ga2")])]).unwrap();
    let r = nhap(&mut k, "tk", &[d(&[("username", "ga1"), ("mat_khau_mail", "MM")])]).unwrap(); assert_eq!((r.bo_sung, r.loi.len()), (1, 0));
    let m = danh_sach(&k).unwrap().into_iter().find(|b| b.loai == "mail").unwrap().id; assert_eq!(bi_mat(&k, &m, "mat_khau").unwrap(), "MM");
    for u in ["ga2", "moi"] { assert!(nhap(&mut k, "tk", &[d(&[("username", u), ("mat_khau_mail", "MM")])]).unwrap().loi[0].contains("thiếu địa chỉ mail")); }
    // Hồ sơ đã xoá: không sửa được; sửa nhiều thì bỏ qua và đếm đúng.
    let g: Vec<String> = ["ga1", "ga2"].iter().map(|u| danh_sach(&k).unwrap().into_iter().find(|b| b.o.get("username").is_some_and(|x| x == u)).unwrap().id).collect();
    dat_xoa(&mut k, &g[0], true).unwrap();
    assert!(luu(&mut k, Some(&g[0]), "tk", &o(&[("nhom", "A")])).is_err()); assert_eq!(luu_nhieu(&mut k, &g, "tk", &o(&[("nhom", "A")]), &d(&[])).unwrap(), 1);
    assert_eq!(luu_nhieu(&mut k, &g[..1], "tk", &o(&[]), &d(&[("may", "MAY MOI")])).unwrap(), 0); assert!(!danh_sach(&k).unwrap().iter().any(|b| b.loai == "may"), "không tạo máy thừa");
    // Excel: số lẻ giữ nguyên, số quá 15 chữ số thì để trống và nói ra.
    let mut wb = Workbook::new(); let ws = wb.add_worksheet().set_name("A").unwrap();
    ws.write_string(0, 0, "x").unwrap(); ws.write_number(0, 1, 1234.5678).unwrap(); ws.write_number(0, 2, 7123456789012345678.0).unwrap(); ws.write_string(0, 3, "y").unwrap();
    let r = doc(wb.save_to_buffer().unwrap()).unwrap(); assert_eq!(r.trang[0].dong[0], ["x", "1234.5678", "", "y"]); assert_eq!(r.trang[0].le, [(0, 1)]); assert!(r.bo[0].contains("15 chữ số"));
}

/// Máy A xoá mật khẩu, máy B đổi mật khẩu: nhập lại danh sách cũ không được tự chọn thay người dùng.
#[test]
fn nhap_khong_de_len_o_dang_trung() {
    struct Xa(std::cell::RefCell<BTreeMap<String, Vec<u8>>>);
    impl KhoXa for Xa {
        fn liet_ke(&self) -> anyhow::Result<Vec<String>> { Ok(self.0.borrow().keys().cloned().collect()) }
        fn tai(&self, t: &str) -> anyhow::Result<Vec<u8>> { Ok(self.0.borrow()[t].clone()) }
        fn dang(&self, t: &str, d: &[u8]) -> anyhow::Result<()> { self.0.borrow_mut().insert(t.into(), d.into()); Ok(()) }
    }
    let (t, _) = kho(); let (kh, xa) = (ngau_nhien(), Xa(Default::default()));
    let (mut a, mut b) = (Kho::mo(&t.0.join("a"), kh).unwrap(), Kho::mo(&t.0.join("b"), kh).unwrap());
    let id = luu(&mut a, None, "tk", &o(&[("username", "ga1"), ("mat_khau", "CU")])).unwrap(); a.dong_bo(&xa).unwrap(); b.dong_bo(&xa).unwrap();
    luu(&mut b, Some(&id), "tk", &o(&[("mat_khau", "MOI-O-B")])).unwrap(); std::thread::sleep(std::time::Duration::from_millis(5));
    luu(&mut a, Some(&id), "tk", &O::from([("mat_khau".into(), None)])).unwrap();
    for _ in 0..2 { a.dong_bo(&xa).unwrap(); b.dong_bo(&xa).unwrap(); }
    assert_eq!(tim(&a, &id).trung, ["mat_khau"]);
    let r = nhap(&mut a, "tk", &[d(&[("username", "ga1"), ("mat_khau", "CU")])]).unwrap();
    assert_eq!((r.bo_sung, r.khac.len()), (0, 1)); assert_eq!(tim(&a, &id).trung, ["mat_khau"], "vẫn chờ chọn");
}

#[test]
fn gan_anh_va_so_lieu_tiktok() {
    let (_t, mut k) = kho();
    let x = |u: &str, fl: u64| loi::kenh::Kenh { username: u.into(), id: "680".into(), ten: "Gà Con".into(), fl, dang_fl: 2, tim: 3, anh: Some("data:image/jpeg;base64,AAAA".into()) };
    let id = luu(&mut k, None, "tk", &o(&[("username", "@GaCon")])).unwrap();
    let luc = tim(&k, &id).sua_luc;
    gan_kenh(&mut k, &id, &x("gacon", 1200), true, 5).unwrap();
    let b = tim(&k, &id);
    assert_eq!((b.o["ten"].as_str(), b.o["id_kenh"].as_str(), b.so_lieu.as_ref().unwrap()["fl"].as_u64(), b.anh.as_deref()), ("Gà Con", "680", Some(1200), Some("data:image/jpeg;base64,AAAA")));
    assert!(!b.o.contains_key("anh") && !b.o.contains_key("so_lieu"));
    // Tên người dùng tự đặt được giữ; cập nhật số liệu không tính là sửa hồ sơ, không hiện ở Lịch sử, ảnh cũ không ghi thêm.
    luu(&mut k, Some(&id), "tk", &o(&[("ten", "Tên của tôi")])).unwrap();
    let (sua, dong) = (tim(&k, &id).sua_luc, k.lich_su(Some(&id), None, 200).unwrap().len());
    assert!(sua >= luc);
    gan_kenh(&mut k, &id, &x("gacon", 1300), true, 6).unwrap();
    let b = tim(&k, &id);
    assert_eq!((b.o["ten"].as_str(), b.so_lieu.unwrap()["fl"].as_u64(), b.sua_luc), ("Tên của tôi", Some(1300), sua));
    assert_eq!(k.lich_su(Some(&id), None, 200).unwrap().len(), dong);
    assert_eq!(k.lich_su(None, None, 500).unwrap().iter().filter(|t| t.ban_ghi.starts_with("kenh_tt:") && t.o == "anh").count(), 1);
    assert!(lich_su(&k, None, None).unwrap().iter().all(|d| d.id == id));
    assert!(lich_su(&k, Some(&id), None).unwrap().iter().all(|d| d.o != "anh" && d.o != "so_lieu"));
    // Người dùng cố ý để trống tên thì không điền lại.
    let y = luu(&mut k, None, "tk", &o(&[("username", "trong")])).unwrap(); gan_kenh(&mut k, &y, &x("trong", 1), false, 6).unwrap();
    let b = tim(&k, &y); assert!(!b.o.contains_key("ten") && b.so_lieu.is_some());
    // Đổi username: số liệu và ảnh của kênh cũ không còn hiện, và không gắn nhầm kênh cũ vào nữa.
    luu(&mut k, Some(&id), "tk", &o(&[("username", "khac")])).unwrap();
    let b = tim(&k, &id); assert!(b.so_lieu.is_none() && b.anh.is_none());
    assert!(gan_kenh(&mut k, &id, &x("gacon", 1), true, 7).is_err());
    dat_xoa(&mut k, &id, true).unwrap(); assert!(gan_kenh(&mut k, &id, &x("khac", 1), true, 8).is_err());
    let m = luu(&mut k, None, "mail", &o(&[("dia_chi", "a@b.vn")])).unwrap(); assert!(gan_kenh(&mut k, &m, &x("gacon", 1), true, 9).is_err());
}
