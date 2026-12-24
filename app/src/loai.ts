import type { BanGhi, Loai } from "./lenh";
// Ô của từng loại hồ sơ. Phải khớp LOAI trong loi/src/so.rs.
export type KieuO = "chu" | "bi_mat" | "ngay" | "tien" | "dai" | "chon" | "noi";
export type O = { k: string; ten: string; kieu?: KieuO; noi?: Loai; goi_y?: string; rong?: boolean };
export type Nhom = { ten: string; o: O[] };

export const TRANG_THAI: Record<string, string> = { dang_dung: "Đang dùng", can_xac_minh: "Cần xác minh", bi_khoa: "Bị khoá", ngung: "Ngưng" };
export const TEN_LOAI: Record<Loai, string> = { tk: "kênh", mail: "mail", may: "máy", ip: "IP" };
export const TEN_TRANG: Record<Loai, string> = { tk: "Kênh TikTok", mail: "Mail", may: "Máy", ip: "IP" };
export const CAC_LOAI = ["tk", "mail", "may", "ip"] as const satisfies Loai[];

export const NHOM: Record<Loai, Nhom[]> = {
  tk: [
    { ten: "Kênh", o: [{ k: "ten", ten: "Tên kênh" }, { k: "username", ten: "Username", goi_y: "@tenkenh hoặc dán link" }, { k: "trang_thai", ten: "Trạng thái", kieu: "chon" }, { k: "nhom", ten: "Nhóm" }, { k: "id_kenh", ten: "ID kênh" }, { k: "link", ten: "Link", goi_y: "https://" }] },
    { ten: "Nối với", o: [{ k: "mail", ten: "Mail đăng nhập", kieu: "noi", noi: "mail" }, { k: "mail_khoi_phuc", ten: "Mail khôi phục", kieu: "noi", noi: "mail" }, { k: "may", ten: "Máy", kieu: "noi", noi: "may" }, { k: "ip", ten: "IP", kieu: "noi", noi: "ip" }] },
    { ten: "Đăng nhập", o: [{ k: "mat_khau", ten: "Mật khẩu", kieu: "bi_mat" }, { k: "sdt", ten: "Số điện thoại" }, { k: "khoa_2fa", ten: "Khoá 2FA", kieu: "bi_mat", goi_y: "Dán khoá hoặc otpauth://" }, { k: "ma_khoi_phuc", ten: "Mã khôi phục", kieu: "bi_mat" }] },
    { ten: "Nguồn gốc", o: [{ k: "ngay_tao", ten: "Ngày tạo nick", kieu: "ngay" }, { k: "ngay_mua", ten: "Ngày mua", kieu: "ngay" }, { k: "noi_mua", ten: "Nơi mua" }, { k: "gia", ten: "Giá mua (đồng)", kieu: "tien" }] },
    { ten: "Ghi chú", o: [{ k: "ghi_chu", ten: "Ghi chú", kieu: "dai", rong: true }] },
  ],
  mail: [
    { ten: "Mail", o: [{ k: "dia_chi", ten: "Địa chỉ mail", goi_y: "ten@hotmail.com" }, { k: "trang_thai", ten: "Trạng thái", kieu: "chon" }, { k: "mat_khau", ten: "Mật khẩu", kieu: "bi_mat" }, { k: "sdt", ten: "Số điện thoại" }, { k: "mail_khoi_phuc", ten: "Mail khôi phục" }, { k: "khoa_2fa", ten: "Khoá 2FA", kieu: "bi_mat", goi_y: "Dán khoá hoặc otpauth://" }, { k: "ma_khoi_phuc", ten: "Mã khôi phục", kieu: "bi_mat" }] },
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
const LIEN_KET = ["mail", "mail_khoi_phuc", "may", "ip"];
/** Mã mail, máy, IP → các kênh đang dùng nó. */
export function nguoc(so: So) {
  const m = new Map<string, BanGhi[]>();
  for (const b of so.values()) if (b.loai === "tk" && !b.xoa) for (const id of new Set(LIEN_KET.map((k) => b.o[k]).filter(Boolean))) { const ds = m.get(id); if (ds) ds.push(b); else m.set(id, [b]); }
  return m;
}
export type DungBoi = (id: string) => BanGhi[];

/** Mã gửi về mail này app có thấy không: đọc thẳng, hoặc qua Gmail mà nó chuyển tiếp tới. */
export const nhanDuocMa = (so: So, b: BanGhi) => { const g = so.get(b.nhan_qua ?? ""); return b.ket_noi || !!tenMailTam(b.o.dia_chi) || (!!g && !g.xoa && g.ket_noi); };
export const laHotmail = (d = "") => /@(hotmail|outlook|live|msn)\./.test(d);
/** Mail tạm công khai: ai gõ đúng địa chỉ cũng đọc được thư. App chỉ đọc hộp này khi người dùng bấm lấy mã. */
export const MAIL_TAM = { mien: "fviainboxes.com", trang: "https://fviainboxes.com/" };
/** Phần trước @ của mail tạm, là chữ mà trang đó hỏi; rỗng nếu không phải mail tạm. */
export const tenMailTam = (d = "") => { const [ten, mien, ...du] = d.trim().split("@"); return !du.length && mien?.toLowerCase() === MAIL_TAM.mien ? ten : ""; };
export const boDau = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase();
/** Chữ để tìm: của chính hồ sơ và tên những thứ nó nối tới. */
export function chuTim(so: So, b: BanGhi) {
  const rieng = (x: BanGhi) => Object.entries(x.o).filter(([k]) => k !== "trang_thai" && (x.loai !== "tk" || !LIEN_KET.includes(k))).map((e) => e[1]);
  const lan = b.loai === "tk" ? LIEN_KET.map((k) => noiToi(so, b, k)).filter((x) => !!x) : [];
  return { ten: boDau(tenCua(b) + "\n" + (b.o.username ?? "")), rieng: boDau([...rieng(b), (b.o.sdt ?? "").replace(/\D/g, "")].join("\n")), lan: boDau(lan.flatMap((x) => [x.o.ten, x.o.dia_chi, x.o.ma_may]).filter(Boolean).join("\n")) };
}

/** 98200000 → "98,2 Tr", 1200 → "1,2 N". */
export const soGon = (n: number) => n.toLocaleString("vi-VN", { notation: "compact", maximumFractionDigits: 1 });
export const ngayVN = (s?: string) => s?.split("-").reverse().join("/") ?? "";
export const tienVN = (s?: string) => (s ? Number(s).toLocaleString("vi-VN") + " đ" : "");
export const gioVN = (ms: number) => new Date(ms).toLocaleString("vi-VN", { hour: "2-digit", minute: "2-digit", day: "2-digit", month: "2-digit", year: "numeric" });
export function conNgay(s: string) { const [n, t, d] = s.split("-").map(Number); const h = new Date(); return Math.round((Date.UTC(n, t - 1, d) - Date.UTC(h.getFullYear(), h.getMonth(), h.getDate())) / 864e5); }
export const hetHan = (s: string) => { const c = conNgay(s); return c < 0 ? `đã hết hạn ${-c} ngày` : c === 0 ? "hết hạn hôm nay" : `còn ${c} ngày`; };

/** Vì sao hồ sơ này hiện ra, khi chữ cần tìm không nằm trong tên. */
export function lyDo(so: So, b: BanGhi, tu: string[]): string {
  const ten = chuTim(so, b).ten, con = tu.filter((t) => !ten.includes(t));
  if (!con.length) return "";
  const co = (v?: string) => { const x = boDau(v ?? ""); return con.some((t) => x.includes(t) || x.replace(/\D/g, "").includes(t)); };
  const o = oCua(b.loai as Loai).find((o) => o.kieu !== "noi" && o.k !== "trang_thai" && co(b.o[o.k]));
  if (o) return `${o.ten}: ${o.kieu === "ngay" ? ngayVN(b.o[o.k]) : b.o[o.k].replace(/\s+/g, " ")}`;
  const k = LIEN_KET.find((k) => { const x = noiToi(so, b, k); return x && [x.o.ten, x.o.dia_chi, x.o.ma_may].some(co); });
  return k ? `${tenO("tk", k)}: ${tenCua(noiToi(so, b, k))}` : "";
}
/** Ô mực của hồ sơ trên trang Tổng quan. */
export const oMuc = (b: BanGhi, dungBoi: DungBoi) => { const t = tinhTrang(b); return b.loai === "tk" || t !== "dang_dung" ? t : dungBoi(b.id).length ? "dang_dung" : "trong"; };
/** Username trong một link hay @ten, giống cách lõi làm sạch. */
export const sachUser = (v: string) => v.trim().replace(/\/+$/, "").split("/").at(-1)!.split("?")[0].replace(/^@+/, "").toLowerCase();

/** Các đoạn cần tô khi tìm: không phân biệt dấu, mỗi từ một đoạn. */
export function doanSang(chu: string, tim: string): [number, number][] {
  const tu = boDau(tim).split(/\s+/).filter(Boolean);
  let c = "", i = 0; const goc: number[] = [];
  for (const k of chu) { const b = boDau(k); for (let j = 0; j < b.length; j++) goc.push(i); c += b; i += k.length; }
  const ra: [number, number][] = [];
  for (const t of tu) for (let p = c.indexOf(t); p >= 0; p = c.indexOf(t, p + t.length)) ra.push([goc[p], goc[p + t.length] ?? chu.length]);
  return ra.sort((a, b) => a[0] - b[0]).reduce<[number, number][]>((r, x) => { const y = r.at(-1); if (y && x[0] <= y[1]) y[1] = Math.max(y[1], x[1]); else r.push([...x]); return r; }, []);
}

export const tinhTrang = (b: BanGhi) => (TRANG_THAI[b.o.trang_thai] ? b.o.trang_thai : "dang_dung");
/** Kênh hoặc mail còn dùng: chưa ngưng và không bị khoá. */
export const conDung = (b: BanGhi) => !["ngung", "bi_khoa"].includes(b.o.trang_thai);
export const linkKenh = (b: BanGhi) => (b.loai !== "tk" ? "" : b.o.link || (b.o.username ? `https://www.tiktok.com/@${encodeURIComponent(b.o.username)}` : ""));

/** Điều kiện của từng bộ lọc. Tổng quan đếm và bảng lọc cùng dùng chỗ này nên số luôn khớp. */
export const LOC: Record<string, { ten: string; la: (b: BanGhi, so: So, dungBoi: DungBoi) => boolean }> = {
  chua_mail: { ten: "Chưa có mail", la: (b, so) => conDung(b) && !noiToi(so, b, "mail") },
  chua_may: { ten: "Chưa có máy", la: (b, so) => conDung(b) && !noiToi(so, b, "may") },
  chua_ip: { ten: "Chưa có IP", la: (b, so) => conDung(b) && !noiToi(so, b, "ip") },
  co_kenh: { ten: "Đã gắn kênh", la: (b, _, d) => tinhTrang(b) === "dang_dung" && d(b.id).length > 0 },
  con_trong: { ten: "Còn trống", la: (b, _, d) => tinhTrang(b) === "dang_dung" && !d(b.id).length },
  ket_noi: { ten: "Hotmail chưa nhận được mã", la: (b, so) => conDung(b) && laHotmail(b.o.dia_chi) && !nhanDuocMa(so, b) },
  het_han: { ten: "Hết hạn trong 7 ngày", la: (b) => !!b.o.het_han && conNgay(b.o.het_han) <= 7 },
  trung: { ten: "Mật khẩu cần chọn", la: (b) => b.trung.length > 0 },
};
