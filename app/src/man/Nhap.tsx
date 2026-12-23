import { useMemo, useState } from "react";
import { lenh, type Loai } from "../lenh";
import { chuLoi, dung, Hop, Truong } from "../chung";
import { boDau, TEN_LOAI, TRANG_THAI } from "../loai";
import { cotCua, doan, tach } from "../tach";

export function Nhap({ loaiDau, dong }: { loaiDau: Loai; dong: () => void }) {
  const { nap, bao, di } = dung();
  const [loai, setLoai] = useState(loaiDau), [chu, setChu] = useState(""), [sua, setSua] = useState<Record<number, string>>({}), [boDauTien, setBo] = useState<boolean | null>(null);
  const [chung, setChung] = useState<Record<string, string>>({}), [loi, setLoi] = useState<string[]>([]), [dang, setDang] = useState(false);
  const bang = useMemo(() => tach(chu), [chu]), d = useMemo(() => doan(loai, bang), [loai, bang]);
  const cot = d.cot.map((c, i) => sua[i] ?? c), coDau = boDauTien ?? d.coDau, dl = bang.slice(coDau ? 1 : 0);
  const datLai = () => { setSua({}); setBo(null); setLoi([]); };
  const kin = (i: number) => ["mat_khau", "mat_khau_mail", "khoa_2fa", "ma_khoi_phuc"].includes(cot[i]);
  const ngatTT = (v: string) => Object.entries(TRANG_THAI).find(([k, x]) => k === v || boDau(x) === boDau(v.trim()))?.[0] ?? v;
  const coChung = loai === "tk" || loai === "mail";
  async function gui() {
    if (!dl.length) return setLoi(["Hãy dán danh sách vào ô trên."]);
    if (!cot.some(Boolean)) return setLoi(["Hãy chọn ít nhất một cột."]);
    if (new Set(cot.filter(Boolean)).size !== cot.filter(Boolean).length) return setLoi(["Có hai cột cùng chọn một loại thông tin."]);
    setDang(true); setLoi([]);
    try {
      const r = await lenh.nhap(loai, dl.map((x) => ({ ...(coChung ? chung : {}), ...Object.fromEntries(cot.flatMap((c, i) => (c && x[i]?.trim() ? [[c, c === "trang_thai" ? ngatTT(x[i]) : x[i]]] : []))) })));
      if (r.loi.length) setLoi([`Chưa nhập dòng nào vì có ${r.loi.length} dòng lỗi${coDau ? " (không tính dòng tiêu đề)" : ""}:`, ...r.loi.slice(0, 8)]);
      else { await nap(); di(loai === "may" || loai === "ip" ? "may_ip" : loai); bao(`Đã thêm ${r.them} ${TEN_LOAI[loai]}${r.bo_qua.length ? `, bỏ qua ${r.bo_qua.length} dòng đã có trong sổ` : ""}`); dong(); }
    } catch (e) { setLoi([chuLoi(e)]); }
    setDang(false);
  }
  return <Hop lop="rong" ten="Dán danh sách" ban={!!chu} dong={dong} gui={gui} chan={<button className="chinh" disabled={dang}>{dang ? "Đang nhập…" : dl.length ? `Nhập ${dl.length} dòng` : "Nhập"}</button>}>
    <div className="loc" role="group" aria-label="Loại danh sách" style={{ margin: 0 }}>{(["tk", "mail", "may", "ip"] as Loai[]).map((l) => <button key={l} type="button" aria-pressed={l === loai} onClick={() => { setLoai(l); datLai(); }}>{{ tk: "Kênh TikTok", mail: "Mail", may: "Máy", ip: "IP" }[l]}</button>)}</div>
    <Truong ten="Danh sách, mỗi dòng một hồ sơ" goiY={loai === "mail" ? "Dán nguyên danh sách người bán gửi. App nhận các dấu ngăn | : ; , ---- khoảng trắng và Excel." : "Chép thẳng từ Excel, hoặc dùng dấu | giữa các ô. Ví dụ: username|mật khẩu|mail|mật khẩu mail"}>{(t) => <textarea {...t} autoFocus rows={6} value={chu} onChange={(e) => { setChu(e.target.value); datLai(); }} spellCheck={false} autoCorrect="off" className="kin" />}</Truong>
    <label className="hang">Hoặc mở tệp CSV: <input type="file" accept=".csv,.tsv,.txt" onChange={async (e) => { const f = e.target.files?.[0]; if (f) { setChu((await f.text()).replace(/^\ufeff/, "")); datLai(); } }} /></label>
    {bang.length > 0 && <div><p style={{ marginBottom: 6 }}>Mỗi cột là gì? Cột không cần thì để “Bỏ qua”.</p>
      <div className="xem-truoc" tabIndex={0} role="region" aria-label="Xem trước danh sách"><table><thead><tr>{cot.map((c, i) => <th key={i} scope="col"><select aria-label={`Cột ${i + 1}`} value={c} onChange={(e) => { setSua({ ...sua, [i]: e.target.value }); setLoi([]); }}><option value="">Bỏ qua</option>{cotCua(loai).map((x) => <option key={x.k} value={x.k}>{x.ten}</option>)}</select></th>)}</tr></thead>
        <tbody>{dl.slice(0, 5).map((x, i) => <tr key={i}>{cot.map((c, j) => <td key={j} className={c ? "" : "nhat"}>{kin(j) && x[j] ? "••••••" : x[j]}</td>)}</tr>)}</tbody></table></div>
      <label className="hang" style={{ marginTop: 8 }}><input type="checkbox" checked={coDau} onChange={(e) => setBo(e.target.checked)} /> Dòng đầu là tiêu đề cột</label>
      {d.token && <p style={{ marginTop: 8 }}>Đã bỏ qua cột token của người bán. Người bán có thể còn giữ token đó, nên hãy đổi mật khẩu rồi kết nối mail bằng app.</p>}</div>}
    {coChung && bang.length > 0 && <fieldset><legend><h3>Ghi chung cho cả danh sách, có thể bỏ trống</h3></legend><div className="luoi">
      {([["ngay_mua", "Ngày mua"], ["noi_mua", "Nơi mua"], ["gia", "Giá mỗi tài khoản (đồng)"]] as const).map(([k, ten]) => <Truong key={k} ten={ten}>{(t) => <input {...t} type={k === "ngay_mua" ? "date" : "text"} value={chung[k] ?? ""} onChange={(e) => setChung({ ...chung, [k]: e.target.value })} autoComplete="off" />}</Truong>)}</div></fieldset>}
    {loi.length > 0 && <div className="do" role="alert" ref={(e) => e?.scrollIntoView({ block: "end" })}>{loi.map((x) => <p key={x}>{x}</p>)}</div>}
  </Hop>;
}
