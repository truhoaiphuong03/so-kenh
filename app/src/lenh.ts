// Mọi lệnh gọi xuống lõi Rust nằm ở đây.
export type Loai = "tk" | "mail" | "may" | "ip";
export type BanGhi = { id: string; loai: Loai | "cai_dat" | "thiet_bi"; o: Record<string, string>; co: string[]; trung: string[]; xoa: boolean; ket_noi: boolean; gmail: boolean; nhan_qua: string | null; so_lieu: SoLieu | null; anh: string | null; sua_luc: number };
/** Số liệu công khai trên TikTok: người theo dõi, đang theo dõi, lượt thích; `luc` = lúc lấy. */
export type SoLieu = { u: string; fl: number; dang_fl: number; tim: number; luc: number };
export type Kenh = { username: string; id: string; ten: string; fl: number; dang_fl: number; tim: number; anh: string | null };
export type TrangThai = { phien_ban: string; co_kho: boolean; dang_mo: boolean; google: boolean; thiet_bi: string | null; nho: boolean; tu_mo: boolean; he: string };
export type DongLichSu = { hlc: string; id: string; o: string; gia_tri: string | null; bi_mat: boolean; may: string; luc: number };
export type UngVien = { ma: string; nguoi_gui: string; tieu_de: string; luc: string; chac: boolean };
/** Mã vừa về Gmail; `mail` trống khi địa chỉ nhận chưa có trong sổ. */
export type MaMoi = { ma: string; nguoi_gui: string; tieu_de: string; luc: string; chac: boolean; mail: string | null; dia_chi: string };
export type SaoLuu = { ten: string; luc: number; co: number };
export type KetQuaNhap = { them: number; bo_sung: number; bo_qua: string[]; khac: { ten: string; loai: Loai; o: string }[]; loi: string[] };
/** Máy kia vừa đổi mật khẩu chính / tạo mã khôi phục mới, và máy này đã nhận theo. */
export type DoiKhoa = { doi_mk: boolean; doi_ma: boolean };
export type KetQuaDongBo = { gui: number; nhan: number; lech_phut: number } & DoiKhoa;
export type DanhSachTep = { ten: string; chu?: string; trang?: { ten: string; dong: string[][]; le: [number, number][] }[]; bo?: string[] };
/** Một trang của tệp Excel: loại hồ sơ, tên trang, các cột [ô, tiêu đề]. */
export type TrangExcel = { loai: Loai; ten: string; cot: [string, string][] };

declare global { interface Window { __TAURI__?: { core: { invoke: (l: string, t?: object) => Promise<unknown> } } } }

async function goi<T>(lenh: string, t: object = {}): Promise<T> {
  if (window.__TAURI__) return (await window.__TAURI__.core.invoke(lenh, t)) as T;
  if (import.meta.env.DEV) {
    const k = await (await fetch(`/lenh/${lenh}`, { method: "POST", body: JSON.stringify(t) })).json();
    if ("loi" in k) throw k.loi;
    return k.ok as T;
  }
  throw "Hãy mở bằng app Sổ Kênh";
}

/** Ngày hôm nay theo giờ máy, kiểu 2026-12-23. */
export const homNay = () => { const d = new Date(); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`; };

export const lenh = {
  trangThai: () => goi<TrangThai>("trang_thai"),
  taoKho: (matKhau: string) => goi<string>("tao_kho", { matKhau }),
  moKho: (matKhau: string, bangMa: boolean) => goi<void>("mo_kho", { matKhau, bangMa }),
  moNho: () => goi<void>("mo_nho"),
  // Đã tự tắt nhớ thì lần đăng nhập sau ô "Nhớ" để trống sẵn.
  datNho: (bat: boolean) => { localStorage.setItem("khong_nho", bat ? "" : "1"); return goi<void>("dat_nho", { bat }); },
  khoaKho: (tay: boolean) => goi<void>("khoa_kho", { tay }),
  layTuDrive: (matKhau: string, bangMa: boolean) => goi<KetQuaDongBo>("lay_tu_drive", { matKhau, bangMa }),
  noiGoogle: (id: string, biMat: string) => goi<void>("noi_google", { id, biMat }),
  dongBo: () => goi<KetQuaDongBo>("dong_bo"),
  danhSach: () => goi<BanGhi[]>("danh_sach"),
  luu: (id: string | null, loai: string, o: Record<string, string | null>, noi: Record<string, string> = {}) => goi<string>("luu", { id, loai, o, noi }),
  luuNhieu: (ids: string[], loai: string, o: Record<string, string | null>, noi: Record<string, string> = {}) => goi<number>("luu_nhieu", { ids, loai, o, noi }),
  datXoa: (ids: string[], xoa: boolean) => goi<void>("dat_xoa", { ids, xoa }),
  nhap: (loai: Loai, dong: Record<string, string>[]) => goi<KetQuaNhap>("nhap", { loai, dong }),
  docDanhSach: () => goi<DanhSachTep | null>("doc_danh_sach"),
  biMat: (id: string, o: string) => goi<string>("bi_mat", { id, o }),
  trung: (id: string, o: string) => goi<(string | null)[]>("trung", { id, o }),
  lichSu: (id: string | null, truoc: string | null) => goi<DongLichSu[]>("lich_su", { id, truoc }),
  xemCu: (hlc: string) => goi<string | null>("xem_cu", { hlc }),
  traLai: (hlc: string) => goi<void>("tra_lai", { hlc }),
  ma2fa: (id: string) => goi<{ ma: string; con: number }>("ma_2fa", { id }),
  chep: (chu: string, kin = false) => goi<void>("chep", { chu, kin }),
  chepBiMat: (id: string, o: string) => goi<void>("chep_bi_mat", { id, o }),
  moLink: (link: string) => goi<void>("mo_link", { link }),
  dsSaoLuu: () => goi<SaoLuu[]>("ds_sao_luu"),
  saoLuu: () => goi<void>("sao_luu"),
  thuSaoLuu: (ten: string, matKhau: string) => goi<number>("thu_sao_luu", { ten, matKhau }),
  khoiPhuc: (ten: string, matKhau: string) => goi<number>("khoi_phuc_sao_luu", { ten, matKhau }),
  noiHotmail: () => goi<string>("noi_hotmail"),
  noiGmail: () => goi<string>("noi_gmail"),
  ngatMail: (id: string) => goi<void>("ngat_mail", { id }),
  /** `cu` là null khi một lượt quét khác còn đang chạy. */
  quetMa: (dau: boolean) => goi<{ moi: MaMoi[]; loi: { id: string; chu: string }[]; cu: MaMoi[] | null }>("quet_ma", { dau }),
  timKenh: (username: string) => goi<Kenh>("tim_kenh", { username }),
  ganKenh: (id: string, kenh: Kenh, dien: boolean) => goi<null>("gan_kenh", { id, kenh, dien }),
  /** `kp` = mã gửi về mail khôi phục của mail này. */
  choMa: (id: string, khac: boolean, kp = false) => goi<UngVien[]>("cho_ma", { id, giay: 300, khac, kp }),
  dungCho: () => goi<void>("dung_cho"),
  kiemCapNhat: () => goi<{ ban: string; noi_dung: string | null } | null>("kiem_cap_nhat"),
  capNhat: () => goi<void>("cap_nhat"),
  doiMatKhau: (cu: string, bangMa: boolean, moi: string) => goi<void>("doi_mat_khau", { cu, bangMa, moi }),
  maKhoiPhucMoi: (matKhau: string) => goi<string>("ma_khoi_phuc_moi", { matKhau }),
  xongMaMoi: () => goi<void>("xong_ma_moi"),
  // Các lệnh mở hộp chọn tệp trả về null khi bấm Huỷ.
  xuatSo: () => goi<string | null>("xuat_so", { ngay: homNay() }),
  chonTepSo: () => goi<string | null>("chon_tep_so"),
  moTepSo: (matKhau: string, bangMa: boolean) => goi<void>("mo_tep_so", { matKhau, bangMa }),
  gopTepSo: () => goi<({ them: number } & DoiKhoa) | null>("gop_tep_so"),
  xuatExcel: (trang: TrangExcel[], matKhau: string | null) => goi<{ ten: string; so: number } | null>("xuat_excel", { ngay: homNay(), trang, matKhau }),
  datMau: (mau: string) => goi<void>("dat_mau", { mau }),
};
