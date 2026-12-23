import type { Loai } from "./lenh";
import { boDau, oCua } from "./loai";

/** Dấu ngăn: nếu dòng có địa chỉ mail thì lấy đúng dấu đứng ngay sau mail; không thì dò theo thứ tự hay gặp. */
function dauNgan(chu: string): string {
  const dong = chu.split("\n").map((d) => d.replace(/\r$/, "")).filter((d) => d.trim()).slice(0, 20), dau = dong.slice(0, 5).join("\n");
  if (dau.includes("\t")) return "\t";
  for (const d of dong) { const m = /[^\s|:;,]+@[\w.-]+?\.[a-z]{2,}(?:\.[a-z]{2,})?"?(-{2,}|\s*[|;:,]| +)/i.exec(d); if (m) return m[1].trim() || " "; }
  // Dấu nằm trong ngoặc kép là chữ của ô, không phải dấu ngăn.
  const ngoai = dau.replace(/"[^"\n]*"/g, "");
  return ["----", "|", ";", ","].find((c) => ngoai.includes(c)) ?? (dong.length > 0 && dong.every((d) => /^[^\s:]+:\S/.test(d) && !/^https?:/.test(d)) ? ":" : "\t");
}
/** Tách ô, hiểu dấu ngoặc kép của CSV và ô xuống dòng của Excel. */
export function tach(chu: string): string[][] {
  const ngan = dauNgan(chu), kep = ["\t", ";", ","].includes(ngan);
  if (!kep) return chu.split("\n").filter((d) => d.trim()).map((d) => { const s = d.replace(/\r$/, ""); return ngan === " " ? s.trim().split(/ +/) : s.split(ngan); });
  const ra: string[][] = []; let dong: string[] = [], o = "", i = 0;
  /** Dấu " mở ô chỉ tính khi có dấu đóng đứng ngay trước dấu ngăn hoặc cuối dòng, và đoạn ở giữa không trông như nhiều dòng của danh sách; không thì nó là một ký tự của mật khẩu. */
  const nhieuDong = (x: string) => x.includes("\n") && x.includes(ngan);
  const cuoiKep = (dauO: number) => { let j = dauO; for (j = chu.indexOf('"', j + 1); j >= 0; j = chu.indexOf('"', j + 2)) if (chu[j + 1] !== '"') return [ngan, "\r", "\n", undefined].includes(chu[j + 1]) && !nhieuDong(chu.slice(dauO + 1, j)) ? j : -1; return -1; };
  for (; i < chu.length; i++) {
    const c = chu[i];
    const het = c === '"' && o === "" ? cuoiKep(i) : -1;
    if (het >= 0) { o = chu.slice(i + 1, het).replaceAll('""', '"'); i = het; }
    else if (c === ngan) { dong.push(o); o = ""; }
    else if (c === "\n") { dong.push(o); ra.push(dong); dong = []; o = ""; }
    else if (c !== "\r") o += c;
  }
  dong.push(o); ra.push(dong);
  return ra.filter((d) => d.some((x) => x.trim()));
}
const TEN_KHAC: Record<string, string[]> = { username: ["user", "tai khoan", "nick", "id tiktok"], ten: ["ten"], mat_khau: ["pass", "password", "mk", "mat khau tiktok"], mail: ["mail", "email", "gmail", "hotmail"], dia_chi: ["mail", "email", "hotmail", "ip", "proxy"], mat_khau_mail: ["pass mail", "mk mail", "mat khau mail", "password mail"], khoa_2fa: ["2fa"], sdt: ["sdt", "phone", "dien thoai"], may: ["ma may", "ten may"], ip: ["ten ip"], gia: ["gia"], ngay_tao: ["ngay tao"], ghi_chu: ["note"] };
export const cotCua = (l: Loai) => [...oCua(l).map((o) => ({ k: o.k, ten: o.ten })), ...(l === "tk" ? [{ k: "mat_khau_mail", ten: "Mật khẩu mail" }] : [])];

export function doan(l: Loai, bang: string[][]): { cot: string[]; coDau: boolean; token: boolean } {
  const cot = cotCua(l), dau = bang[0] ?? [], rong = Math.max(0, ...bang.map((d) => d.length));
  const theoTen = dau.map((x) => { const t = boDau(x.trim()); return t ? cot.find((c) => boDau(c.ten) === t || c.k === t || TEN_KHAC[c.k]?.includes(t))?.k ?? "" : ""; });
  if (theoTen.filter(Boolean).length >= Math.min(2, rong)) return { cot: Array.from({ length: rong }, (_, i) => (theoTen.indexOf(theoTen[i]) === i ? theoTen[i] : "") ?? ""), coDau: true, token: false };
  // Không có dòng tiêu đề: đoán theo nội dung. Vài dòng lệch không làm hỏng cả cột; dòng đó sẽ bị báo lỗi khi nhập.
  const mau = bang.slice(0, 50);
  const la = (i: number, r: RegExp) => { const x = mau.map((d) => (d[i] ?? "").trim()).filter(Boolean); return x.length > 0 && x.filter((v) => r.test(v)).length >= x.length * 0.8; };
  const laMail = (i: number) => la(i, /^\S+@\S+\.\S+$/);
  // Token và mã ứng dụng của người bán: luôn bỏ qua, vì người bán có thể còn giữ và vẫn đọc được thư.
  const laToken = (i: number) => la(i, /^(\S{61,}|[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12})$/i), dai = laToken;
  const ra = Array<string>(rong).fill("");
  if (l === "mail") {
    const m = ra.findIndex((_, i) => laMail(i));
    if (m >= 0) {
      ra[m] = "dia_chi"; if (m + 1 < rong && !laMail(m + 1) && !dai(m + 1)) ra[m + 1] = "mat_khau";
      const kieu: [string, (i: number) => boolean][] = [["mail_khoi_phuc", laMail], ["sdt", (i) => la(i, /^\+?\d{9,12}$/)], ["ngay_mua", (i) => la(i, /^(\d{1,2}[/.-]\d{1,2}[/.-]\d{4}|\d{4}-\d{1,2}-\d{1,2})$/)], ["khoa_2fa", (i) => la(i, /^[A-Z2-7]{16,60}$/)]];
      for (let i = m + 2; i < rong; i++) if (!laToken(i)) ra[i] = kieu.find(([k, f]) => !ra.includes(k) && f(i))?.[0] ?? "";
    }
  }
  else if (l === "tk") { const m = ra.findIndex((_, i) => laMail(i)); if (m !== 0) { ra[0] = "username"; if (rong > 1 && m !== 1) ra[1] = "mat_khau"; } if (m >= 0) { ra[m] = "mail"; if (m + 1 < rong && !dai(m + 1)) ra[m + 1] = "mat_khau_mail"; } }
  else { ra[0] = "ten"; if (rong > 1) ra[1] = l === "may" ? "ma_may" : "dia_chi"; }
  return { cot: ra, coDau: false, token: ra.some((_, i) => laToken(i)) };
}
/** Excel lưu số điện thoại thành số thì mất số 0 đầu; lõi cũng trả lại y như vậy khi nhập. */
export const suaSdt = (v: string) => (/^[35789]\d{8}$/.test(v.trim()) ? "0" + v.trim() : v);
