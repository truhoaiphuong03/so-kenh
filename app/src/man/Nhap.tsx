import { useMemo, useState } from "react";
import { lenh, type Loai } from "../lenh";
import { chuLoi, dung, Hop, Truong } from "../chung";
import { boDau, oCua, TEN_LOAI, TRANG_THAI } from "../loai";

/** Tách ô, hiểu dấu ngoặc kép của CSV và ô xuống dòng của Excel. */
export function tach(chu: string): string[][] {
  const dau = chu.split("\n").slice(0, 5).join("\n");
  const ngan = ["\t", "|", ";", ","].find((c) => dau.includes(c)) ?? "\t";
  const ra: string[][] = []; let dong: string[] = [], o = "", trong = false;
  const kep = ngan !== "|";
  for (let i = 0; i < chu.length; i++) {
    const c = chu[i];
    if (trong) { if (c === '"') { if (chu[i + 1] === '"') { o += '"'; i++; } else trong = false; } else o += c; }
    else if (kep && c === '"' && o === "") trong = true;
    else if (c === ngan) { dong.push(o); o = ""; }
    else if (c === "\n") { dong.push(o); ra.push(dong); dong = []; o = ""; }
    else if (c !== "\r") o += c;
  }
  dong.push(o); ra.push(dong);
  return ra.filter((d) => d.some((x) => x.trim()));
}
const TEN_KHAC: Record<string, string[]> = { username: ["user", "tai khoan", "nick", "id tiktok"], ten: ["ten"], mat_khau: ["pass", "password", "mk", "mat khau tiktok"], mail: ["mail", "email", "gmail", "hotmail"], dia_chi: ["mail", "email", "hotmail", "ip", "proxy"], mat_khau_mail: ["pass mail", "mk mail", "mat khau mail", "password mail"], khoa_2fa: ["2fa"], sdt: ["sdt", "phone", "dien thoai"], may: ["ma may", "ten may"], ip: ["ten ip"], gia: ["gia"], ngay_tao: ["ngay tao"], ghi_chu: ["note"] };
const cotCua = (l: Loai) => [...oCua(l).map((o) => ({ k: o.k, ten: o.ten })), ...(l === "tk" ? [{ k: "mat_khau_mail", ten: "Mật khẩu mail" }] : [])];

function doan(l: Loai, bang: string[][]): { cot: string[]; coDau: boolean } {
  const cot = cotCua(l), dau = bang[0] ?? [], rong = Math.max(0, ...bang.map((d) => d.length));
  const theoTen = dau.map((x) => { const t = boDau(x.trim()); return t ? cot.find((c) => boDau(c.ten) === t || c.k === t || TEN_KHAC[c.k]?.includes(t))?.k ?? "" : ""; });
  if (theoTen.filter(Boolean).length >= Math.min(2, rong)) return { cot: Array.from({ length: rong }, (_, i) => (theoTen.indexOf(theoTen[i]) === i ? theoTen[i] : "") ?? ""), coDau: true };
  // Không có dòng tiêu đề: đoán cột mail theo nội dung, cột đầu là tên, cột sau mỗi cái là mật khẩu.
  const mau = bang.slice(0, 20), laMail = (i: number) => mau.every((d) => /^\S+@\S+\.\S+$/.test((d[i] ?? "").trim())), dai = (i: number) => mau.some((d) => (d[i] ?? "").length > 60);
  const ra = Array<string>(rong).fill("");
  if (l === "mail") { const m = ra.findIndex((_, i) => laMail(i)); if (m >= 0) { ra[m] = "dia_chi"; if (m + 1 < rong && !laMail(m + 1) && !dai(m + 1)) ra[m + 1] = "mat_khau"; if (m + 2 < rong && laMail(m + 2)) ra[m + 2] = "mail_khoi_phuc"; } }
  else if (l === "tk") { const m = ra.findIndex((_, i) => laMail(i)); if (m !== 0) { ra[0] = "username"; if (rong > 1 && m !== 1) ra[1] = "mat_khau"; } if (m >= 0) { ra[m] = "mail"; if (m + 1 < rong && !dai(m + 1)) ra[m + 1] = "mat_khau_mail"; } }
  else { ra[0] = "ten"; if (rong > 1) ra[1] = l === "may" ? "ma_may" : "dia_chi"; }
  return { cot: ra, coDau: false };
}

export function Nhap({ loaiDau, dong }: { loaiDau: Loai; dong: () => void }) {
  const { nap, bao, di } = dung();
  const [loai, setLoai] = useState(loaiDau), [chu, setChu] = useState(""), [sua, setSua] = useState<Record<number, string>>({}), [boDauTien, setBo] = useState<boolean | null>(null);
  const [loi, setLoi] = useState<string[]>([]), [dang, setDang] = useState(false);
  const bang = useMemo(() => tach(chu), [chu]), d = useMemo(() => doan(loai, bang), [loai, bang]);
  const cot = d.cot.map((c, i) => sua[i] ?? c), coDau = boDauTien ?? d.coDau, dl = bang.slice(coDau ? 1 : 0);
  const datLai = () => { setSua({}); setBo(null); setLoi([]); };
  const kin = (i: number) => ["mat_khau", "mat_khau_mail", "khoa_2fa", "ma_khoi_phuc"].includes(cot[i]);
  const ngatTT = (v: string) => Object.entries(TRANG_THAI).find(([k, x]) => k === v || boDau(x) === boDau(v.trim()))?.[0] ?? v;
  async function gui() {
    if (!dl.length) return setLoi(["Hãy dán danh sách vào ô trên."]);
    if (!cot.some(Boolean)) return setLoi(["Hãy chọn ít nhất một cột."]);
    if (new Set(cot.filter(Boolean)).size !== cot.filter(Boolean).length) return setLoi(["Có hai cột cùng chọn một loại thông tin."]);
    setDang(true); setLoi([]);
    try {
      const r = await lenh.nhap(loai, dl.map((x) => Object.fromEntries(cot.flatMap((c, i) => (c && x[i] !== undefined ? [[c, c === "trang_thai" ? ngatTT(x[i]) : x[i]]] : [])))));
      if (r.loi.length) setLoi([`Chưa nhập dòng nào vì có ${r.loi.length} dòng lỗi${coDau ? " (không tính dòng tiêu đề)" : ""}:`, ...r.loi.slice(0, 8)]);
      else { await nap(); di(loai === "may" || loai === "ip" ? "may_ip" : loai); bao(`Đã thêm ${r.them} ${TEN_LOAI[loai]}${r.bo_qua.length ? `, bỏ qua ${r.bo_qua.length} dòng đã có trong sổ` : ""}`); dong(); }
    } catch (e) { setLoi([chuLoi(e)]); }
    setDang(false);
  }
  return <Hop lop="rong" ten="Dán danh sách" ban={!!chu} dong={dong} gui={gui} chan={<button className="chinh" disabled={dang}>{dang ? "Đang nhập…" : dl.length ? `Nhập ${dl.length} dòng` : "Nhập"}</button>}>
    <div className="loc" role="group" aria-label="Loại danh sách" style={{ margin: 0 }}>{(["tk", "mail", "may", "ip"] as Loai[]).map((l) => <button key={l} type="button" aria-pressed={l === loai} onClick={() => { setLoai(l); datLai(); }}>{{ tk: "Kênh TikTok", mail: "Mail", may: "Máy", ip: "IP" }[l]}</button>)}</div>
    <Truong ten="Danh sách, mỗi dòng một hồ sơ" goiY="Chép thẳng từ Excel, hoặc dùng dấu | giữa các ô. Ví dụ: username|mật khẩu|mail|mật khẩu mail">{(t) => <textarea {...t} autoFocus rows={6} value={chu} onChange={(e) => { setChu(e.target.value); datLai(); }} spellCheck={false} autoCorrect="off" className="kin" />}</Truong>
    <label className="hang">Hoặc mở tệp CSV: <input type="file" accept=".csv,.tsv,.txt" onChange={async (e) => { const f = e.target.files?.[0]; if (f) { setChu((await f.text()).replace(/^\ufeff/, "")); datLai(); } }} /></label>
    {bang.length > 0 && <div><p style={{ marginBottom: 6 }}>Mỗi cột là gì? Cột không cần thì để “Bỏ qua”.</p>
      <div className="xem-truoc" tabIndex={0} role="region" aria-label="Xem trước danh sách"><table><thead><tr>{cot.map((c, i) => <th key={i} scope="col"><select aria-label={`Cột ${i + 1}`} value={c} onChange={(e) => { setSua({ ...sua, [i]: e.target.value }); setLoi([]); }}><option value="">Bỏ qua</option>{cotCua(loai).map((x) => <option key={x.k} value={x.k}>{x.ten}</option>)}</select></th>)}</tr></thead>
        <tbody>{dl.slice(0, 5).map((x, i) => <tr key={i}>{cot.map((c, j) => <td key={j} className={c ? "" : "nhat"}>{kin(j) && x[j] ? "••••••" : x[j]}</td>)}</tr>)}</tbody></table></div>
      <label className="hang" style={{ marginTop: 8 }}><input type="checkbox" checked={coDau} onChange={(e) => setBo(e.target.checked)} /> Dòng đầu là tiêu đề cột</label></div>}
    {loi.length > 0 && <div className="do" role="alert" ref={(e) => e?.scrollIntoView({ block: "end" })}>{loi.map((x) => <p key={x}>{x}</p>)}</div>}
  </Hop>;
}
