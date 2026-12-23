// Kiểm phần tự nhận danh sách: cd app && npm run thu
import { doan, tach } from "../app/src/tach";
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
if (hong) throw new Error(`${hong} kiểu hỏng`);
