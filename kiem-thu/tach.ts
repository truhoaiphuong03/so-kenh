// Kiểm phần tự nhận danh sách: cd app && npm run thu
import { doan, suaSdt, tach } from "../app/src/tach";
import { boDau, doanSang, sachUser, soGon, tenMailTam } from "../app/src/loai";
import TAM from "../app/src-tauri/src/tam.js?raw";
const TK = "M.C5" + "a1B2$!*".repeat(30), CID = "9e5f94bc-e8a4-4e73-b8be-63364c29d753", S = "GEZDGNBVGY3TQOJQ";
const ca: [string, "mail" | "tk", string, string[], string[]][] = [
  ["gạch đứng + token", "mail", `a1@hotmail.com|Pa:ss-1|${TK}|${CID}\nb2@outlook.com|p,2;x|${TK}|${CID}`, ["dia_chi", "mat_khau", "", ""], ["b2@outlook.com", "p,2;x", TK, CID]],
  ["hai chấm", "mail", "a1@hotmail.com:pass1\nb2@hotmail.com:pass2\n", ["dia_chi", "mat_khau"], ["b2@hotmail.com", "pass2"]],
  ["bốn gạch", "mail", "a1@hotmail.com----pass1----kp@gmail.com\r\nb2@hotmail.com----pa|ss2----kp2@gmail.com", ["dia_chi", "mat_khau", "mail_khoi_phuc"], ["b2@hotmail.com", "pa|ss2", "kp2@gmail.com"]],
  ["khoảng trắng", "mail", "a1@hotmail.com   pass1\nb2@outlook.com.vn pass2", ["dia_chi", "mat_khau"], ["b2@outlook.com.vn", "pass2"]],
  ["Excel", "mail", "a1@hotmail.com\tpass1\t0912345678\t03/12/2026\nb2@hotmail.com\t\"pa\"\"2\"\t0912345679\t04/12/2026", ["dia_chi", "mat_khau", "sdt", "ngay_mua"], ["b2@hotmail.com", 'pa"2', "0912345679", "04/12/2026"]],
  ["số thứ tự + 2FA", "mail", `1|a1@hotmail.com|p1|${S}\n2|b2@hotmail.com|p2|${S}`, ["", "dia_chi", "mat_khau", "khoa_2fa"], ["2", "b2@hotmail.com", "p2", S]],
  ["có tiêu đề", "mail", "Email,Password\na1@hotmail.com,p1\nb2@hotmail.com,p2", ["dia_chi", "mat_khau"], ["b2@hotmail.com", "p2"]],
  ["một dòng hỏng", "mail", ["a@h.com|1", "b@h.com|2", "c@h.com|3", "d@h.com|4", "hong|5", "e@h.com|6"].join("\n"), ["dia_chi", "mat_khau"], ["e@h.com", "6"]],
  ["TikTok user:pass", "tk", "user1:pass1\nuser2:pass2", ["username", "mat_khau"], ["user2", "pass2"]],
  ["TikTok kèm mail", "tk", "user1|p1|a@hotmail.com|mp1\nuser2|p2|b@hotmail.com|mp2", ["username", "mat_khau", "mail", "mat_khau_mail"], ["user2", "p2", "b@hotmail.com", "mp2"]],
];
let hong = 0;
for (const [ten, l, chu, cot, cuoi] of ca) {
  const b = tach(chu), d = doan(l, b), dat = JSON.stringify(d.cot) === JSON.stringify(cot) && JSON.stringify(b.at(-1)) === JSON.stringify(cuoi);
  if (!dat) hong++; console.log(dat ? "ĐẠT " : "HỎNG", ten, dat ? "" : JSON.stringify([d.cot, b.at(-1)]));
}
if (doan("mail", tach(ca[0][2])).token !== true) { hong++; console.log("HỎNG không nhận ra token"); }
const bang = (ten: string, a: unknown, b: unknown) => { const dat = JSON.stringify(a) === JSON.stringify(b); if (!dat) hong++; console.log(dat ? "ĐẠT " : "HỎNG", ten, dat ? "" : JSON.stringify([a, b])); };
bang("dấu ngoặc lẻ không nuốt dòng sau", tach('u1\t"abc9\nu2\tp2\nu3\t"p""3"\n'), [["u1", '"abc9'], ["u2", "p2"], ["u3", 'p"3']]);
bang("ô Excel xuống dòng", tach('u1\t"a\nb"\tx\r\nu2\tc\ty'), [["u1", "a\nb", "x"], ["u2", "c", "y"]]);
bang("dấu | trong ngoặc", tach('"a@hotmail.com","pa|ss"\n"b@hotmail.com","p2"'), [["a@hotmail.com", "pa|ss"], ["b@hotmail.com", "p2"]]);
bang("username, | trong ngoặc", tach('"u1","pa|ss"\n"u2","p2"'), [["u1", "pa|ss"], ["u2", "p2"]]);
bang("hai dấu ngoặc lẻ khác dòng", tach('u1\t"abc\nu2\tp2\nu3\tq"\nu4\tz'), [["u1", '"abc'], ["u2", "p2"], ["u3", 'q"'], ["u4", "z"]]);
bang("thêm số 0 đầu sđt", ["901234567", "0901234567", "12345", "84901234567"].map(suaSdt), ["0901234567", "0901234567", "12345", "84901234567"]);
const sang = (chu: string, tim: string) => doanSang(chu, tim).map(([a, b]) => chu.slice(a, b));
bang("tô sáng không dấu", [sang("Gà đẻ trứng vàng", "de trung"), sang("Đặng Đình", "dinh"), sang("HN-01", "hn-01"), sang("abc", "xyz")], [["đẻ", "trứng"], ["Đình"], ["HN-01"], []]);
bang("bỏ dấu", boDau("Đường Ấp TRỨNG"), "duong ap trung");
bang("username từ link", ["https://www.tiktok.com/@GaCon?lang=vi", "@GaCon", " gacon/ "].map(sachUser), ["gacon", "gacon", "gacon"]);
bang("số gọn", [0, 999, 1200, 98_200_000, 2_707_658_806].map((n) => soGon(n).replace(/\u00a0/g, " ")), ["0", "999", "1,2 N", "98,2 Tr", "2,7 T"]);
bang("mail tạm fviainboxes", ["ten.thu1@fviainboxes.com", "Ten@FviaInboxes.com", "a@hotmail.com", "a@fviainboxes.com.vn", "a@xfviainboxes.com", "a@b@fviainboxes.com", "", undefined].map((x) => tenMailTam(x)), ["ten.thu1", "Ten", "", "", "", "", "", ""]);
// tam.js chạy trên một trang giả: danh sách thư (mới nhất đứng đầu), bấm vào thư thì nội dung hiện sau `cham` lượt.
type ThuGia = { nguoi: string; td: string; tuoi: string; nd: string; cham?: number };
function trangGia(ds: ThuGia[]) {
  const t = { ds, hien: null as string | null, cho: null as { nd: string; con: number } | null, bam: 0 }, win = {};
  const chu = (x: string) => ({ children: [], textContent: x });
  const li = (x: ThuGia) => ({ querySelectorAll: () => [chu(""), chu(x.nguoi), chu(x.tuoi)], querySelector: () => chu(x.td), click: () => { t.bam++; t.cho = { nd: x.nd, con: x.cham ?? 0 }; } });
  const doc = { querySelector: () => ({ dispatchEvent: () => true }), querySelectorAll: (q: string) => q.startsWith("button") ? [{ textContent: "Get Email", click: () => {} }] : q.endsWith("li") ? t.ds.map(li) : t.hien === null ? [] : [{ getAttribute: () => t.hien }] };
  class O { set value(_: string) {} }
  const f = new Function("location", "window", "document", "HTMLInputElement", "Event", "setTimeout", "ma", "return eval(ma)");
  const luot = () => { if (t.cho && t.cho.con-- <= 0) { t.hien = t.cho.nd; t.cho = null; } return JSON.parse(f({ hostname: "fviainboxes.com" }, win, doc, O, Event, () => 0, TAM.replace("__TEN__", '"a"'))).thu?.map((x: { noi_dung: string }) => x.noi_dung); };
  luot(); return { t, luot, den: (n: number) => { let r; while (n--) r = luot(); return r; } };
}
const T = (nd: string, tuoi = "just now", cham = 0): ThuGia => ({ nguoi: "TikTok", td: "Verification code", tuoi, nd, cham });
{ const g = trangGia([T("moi"), T("cu", "2m ago")]); bang("mail tạm: chưa đọc thư mới thì chưa đưa thư cũ", [g.luot(), g.luot(), g.luot()], [[""], ["moi", ""], ["moi", "cu"]]); }
{ const g = trangGia([T("cu")]); g.den(3); g.t.ds = [T("moi", "just now", 6), T("cu", "1m ago")]; bang("mail tạm: thư tải chậm không mang nội dung thư trước", [g.den(6), g.den(3)], [[""], ["moi", "cu"]]); }
{ const n = Array.from({ length: 30 }, (_, i) => T("c" + i, "4m ago")), g = trangGia(n); g.den(9); g.t.ds = [T("moi"), ...n]; bang("mail tạm: hộp trên 30 thư vẫn thấy thư mới", [g.den(3)?.[0], g.t.ds.length], ["moi", 31]); }
{ const g = trangGia([T("b", "2m ago"), T("a", "3m ago")]); g.den(5); g.t.ds = [T("moi"), T("b", "2m ago")]; bang("mail tạm: thư mới thế chỗ thư vừa mất", g.den(4)?.[0], "moi"); }
{ const g = trangGia([T("x")]); g.den(3); g.t.ds = [T("x"), T("x", "1m ago")]; bang("mail tạm: hai thư giống hệt vẫn đọc được", g.den(15), ["x", "x"]); }
if (hong) throw new Error(`${hong} kiểu hỏng`);
