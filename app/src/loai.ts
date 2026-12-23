import type { BanGhi, Loai } from "./lenh";
// Ô của từng loại hồ sơ. Phải khớp LOAI trong loi/src/so.rs.
export type KieuO = "chu" | "bi_mat" | "ngay" | "tien" | "dai" | "chon" | "noi";
export type O = { k: string; ten: string; kieu?: KieuO; noi?: Loai; goi_y?: string; rong?: boolean };
export type Nhom = { ten: string; o: O[] };

export const TRANG_THAI: Record<string, string> = { dang_dung: "Đang dùng", can_xac_minh: "Cần xác minh", bi_khoa: "Bị khoá", ngung: "Ngưng" };
export const TEN_LOAI: Record<Loai, string> = { tk: "kênh TikTok", mail: "mail", may: "máy", ip: "IP" };

export const NHOM: Record<Loai, Nhom[]> = {
  tk: [
    { ten: "Kênh", o: [{ k: "ten", ten: "Tên kênh" }, { k: "username", ten: "Username", goi_y: "@tenkenh hoặc dán link" }, { k: "trang_thai", ten: "Trạng thái", kieu: "chon" }, { k: "nhom", ten: "Nhóm" }, { k: "id_kenh", ten: "ID kênh" }, { k: "link", ten: "Link", goi_y: "https://" }] },
    { ten: "Nối với", o: [{ k: "mail", ten: "Mail đăng nhập", kieu: "noi", noi: "mail" }, { k: "mail_khoi_phuc", ten: "Mail khôi phục", kieu: "noi", noi: "mail" }, { k: "may", ten: "Máy", kieu: "noi", noi: "may" }, { k: "ip", ten: "IP", kieu: "noi", noi: "ip" }] },
    { ten: "Đăng nhập", o: [{ k: "mat_khau", ten: "Mật khẩu", kieu: "bi_mat" }, { k: "sdt", ten: "Số điện thoại" }, { k: "khoa_2fa", ten: "Khoá 2FA", kieu: "bi_mat", goi_y: "Dán khoá hoặc otpauth://" }, { k: "ma_khoi_phuc", ten: "Mã khôi phục", kieu: "bi_mat" }] },
    { ten: "Nguồn gốc", o: [{ k: "ngay_tao", ten: "Ngày tạo nick", kieu: "ngay" }, { k: "ngay_mua", ten: "Ngày mua", kieu: "ngay" }, { k: "noi_mua", ten: "Nơi mua" }, { k: "gia", ten: "Giá mua (đồng)", kieu: "tien" }] },
    { ten: "Ghi chú", o: [{ k: "ghi_chu", ten: "Ghi chú", kieu: "dai", rong: true }] },
  ],
  mail: [
    { ten: "Mail", o: [{ k: "dia_chi", ten: "Địa chỉ mail", rong: true, goi_y: "ten@hotmail.com" }, { k: "mat_khau", ten: "Mật khẩu", kieu: "bi_mat" }, { k: "sdt", ten: "Số điện thoại" }, { k: "mail_khoi_phuc", ten: "Mail khôi phục" }, { k: "khoa_2fa", ten: "Khoá 2FA", kieu: "bi_mat", goi_y: "Dán khoá hoặc otpauth://" }, { k: "ma_khoi_phuc", ten: "Mã khôi phục", kieu: "bi_mat" }] },
    { ten: "Nguồn gốc", o: [{ k: "ngay_mua", ten: "Ngày mua", kieu: "ngay" }, { k: "noi_mua", ten: "Nơi mua" }, { k: "gia", ten: "Giá mua (đồng)", kieu: "tien" }] },
    { ten: "Ghi chú", o: [{ k: "ghi_chu", ten: "Ghi chú", kieu: "dai", rong: true }] },
  ],
  may: [
    { ten: "Máy", o: [{ k: "ten", ten: "Tên máy", goi_y: "Ví dụ: Điện thoại 03" }, { k: "ma_may", ten: "Mã máy" }, { k: "loai", ten: "Loại máy", goi_y: "Ví dụ: iPhone 11" }, { k: "vi_tri", ten: "Để ở đâu" }] },
    { ten: "Ghi chú", o: [{ k: "ghi_chu", ten: "Ghi chú", kieu: "dai", rong: true }] },
  ],
  ip: [
    { ten: "IP", o: [{ k: "ten", ten: "Tên IP", goi_y: "Ví dụ: HN-01" }, { k: "dia_chi", ten: "Địa chỉ", goi_y: "1.2.3.4:8080" }, { k: "tai_khoan", ten: "Tài khoản proxy" }, { k: "mat_khau", ten: "Mật khẩu proxy", kieu: "bi_mat" }, { k: "nha_cung_cap", ten: "Nhà cung cấp" }, { k: "het_han", ten: "Ngày hết hạn", kieu: "ngay" }] },
    { ten: "Ghi chú", o: [{ k: "ghi_chu", ten: "Ghi chú", kieu: "dai", rong: true }] },
  ],
};
const PHU: Record<string, string> = { xoa: "Đã xoá" };
export const oCua = (l: Loai) => NHOM[l].flatMap((n) => n.o);
export const tenO = (l: Loai, k: string) => oCua(l).find((o) => o.k === k)?.ten ?? PHU[k] ?? k;

export type So = Map<string, BanGhi>;
export function tenCua(b?: BanGhi): string {
  if (!b) return "hồ sơ không còn";
  if (b.loai === "tk") return b.o.ten || "@" + b.o.username;
  if (b.loai === "mail") return b.o.dia_chi ?? "mail chưa có địa chỉ";
  return b.o.ten ?? b.o.ma_may ?? "chưa có tên";
}
/** Hồ sơ mà ô này đang nối tới; hồ sơ đã xoá coi như chưa nối. */
export const noiToi = (so: So, b: BanGhi, k: string) => { const x = so.get(b.o[k] ?? ""); return x && !x.xoa ? x : undefined; };
export const kenhDung = (so: So, id: string) => [...so.values()].filter((b) => b.loai === "tk" && !b.xoa && ["mail", "mail_khoi_phuc", "may", "ip"].some((k) => b.o[k] === id));

export const laHotmail = (d = "") => /@(hotmail|outlook|live|msn)\./.test(d);
export const boDau = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase();
/** Chữ để tìm: của chính hồ sơ và tên những thứ nó nối tới. */
export function chuTim(so: So, b: BanGhi) {
  const rieng = (x: BanGhi) => Object.entries(x.o).filter(([k]) => !["mail", "mail_khoi_phuc", "may", "ip", "trang_thai"].includes(k) || x.loai !== "tk").map((e) => e[1]);
  const lan = b.loai === "tk" ? ["mail", "mail_khoi_phuc", "may", "ip"].map((k) => noiToi(so, b, k)).filter((x) => !!x) : [];
  return boDau([...rieng(b), ...lan.flatMap((x) => [x.o.ten, x.o.dia_chi, x.o.ma_may])].filter(Boolean).join("\n"));
}

export const ngayVN = (s?: string) => s?.split("-").reverse().join("/") ?? "";
export const tienVN = (s?: string) => (s ? Number(s).toLocaleString("vi-VN") + " đ" : "");
export const gioVN = (ms: number) => new Date(ms).toLocaleString("vi-VN", { hour: "2-digit", minute: "2-digit", day: "2-digit", month: "2-digit", year: "numeric" });
export function conNgay(s: string) { const [n, t, d] = s.split("-").map(Number); const h = new Date(); return Math.round((Date.UTC(n, t - 1, d) - Date.UTC(h.getFullYear(), h.getMonth(), h.getDate())) / 864e5); }
export const hetHan = (s: string) => { const c = conNgay(s); return c < 0 ? `đã hết hạn ${-c} ngày` : c === 0 ? "hết hạn hôm nay" : `còn ${c} ngày`; };
