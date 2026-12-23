import { useMemo, useState } from "react";
import { lenh, type DanhSachTep, type KetQuaNhap, type Loai } from "../lenh";
import { chuLoi, dung, Hop, thuong, Truong } from "../chung";
import { boDau, CAC_LOAI, tenO, TEN_LOAI, TEN_TRANG, TRANG_THAI } from "../loai";
import { cotCua, doan, suaSdt, tach } from "../tach";

/** Dán danh sách hoặc mở tệp, xem trước từng cột, rồi nhập. Hồ sơ đã có thì chỉ điền ô trống. */
export function Nhap({ loaiDau, dong }: { loaiDau: Loai; dong: () => void }) {
  const { nap, bao, di } = dung();
  const [loai, setLoai] = useState(loaiDau), [chu, setChu] = useState(""), [tep, setTep] = useState<DanhSachTep | null>(null), [trang, setTrang] = useState(0);
  const [sua, setSua] = useState<Record<number, string>>({}), [boDauTien, setBo] = useState<boolean | null>(null);
  const [chung, setChung] = useState<Record<string, string>>({}), [loi, setLoi] = useState<string[]>([]), [dang, setDang] = useState(false), [kq, setKq] = useState<KetQuaNhap | null>(null);
  const bang = useMemo(() => tep?.trang ? tep.trang[trang].dong : tach(chu), [chu, tep, trang]), d = useMemo(() => doan(loai, bang), [loai, bang]);
  const cot = d.cot.map((c, i) => sua[i] ?? c), coDau = boDauTien ?? d.coDau, dl = bang.slice(coDau ? 1 : 0);
  const datLai = () => { setSua({}); setBo(null); setLoi([]); };
  const kin = (i: number) => ["mat_khau", "mat_khau_mail", "khoa_2fa", "ma_khoi_phuc"].includes(cot[i]);
  const ngatTT = (v: string) => Object.entries(TRANG_THAI).find(([k, x]) => k === v || boDau(x) === boDau(v.trim()))?.[0] ?? v;
  // Ô Excel kiểu số ở cột giá: bỏ phần lẻ như Excel đang hiện. Chữ gõ tay thì để lõi kiểm, vì 1.500 là một nghìn rưỡi.
  const le = useMemo(() => new Set(tep?.trang?.[trang].le.map((x) => x.join())), [tep, trang]);
  const giaTri = (c: string, v: string, i: number, j: number) => (c === "gia" && le.has([i + (coDau ? 1 : 0), j].join()) ? String(Math.round(Number(v))) : c === "trang_thai" ? ngatTT(v) : c === "sdt" ? suaSdt(v) : v);
  const coChung = loai === "tk" || loai === "mail";
  // Trang tính mang tên “Mail”, “Máy”… (tệp do app xuất ra) thì chọn luôn loại đó.
  const chonTrang = (t: DanhSachTep, i: number) => { setTrang(i); datLai(); const l = CAC_LOAI.find((l) => boDau(TEN_TRANG[l]) === boDau(t.trang![i].ten.trim())); if (l) setLoai(l); };
  async function moTep() {
    try { const t = await lenh.docDanhSach(); if (!t) return; datLai(); if (t.trang) { setTep(t); chonTrang(t, 0); if (t.bo?.length) setLoi(t.bo); } else { setTep(null); setChu(t.chu ?? ""); } } catch (e) { setLoi([chuLoi(e)]); }
  }
  const veTrang = () => { di(loai === "may" || loai === "ip" ? "may_ip" : loai); dong(); };
  async function gui() {
    if (kq) return veTrang();
    if (!dl.length) return setLoi(["Hãy dán danh sách vào ô trên, hoặc mở tệp."]);
    if (!cot.some(Boolean)) return setLoi(["Hãy chọn ít nhất một cột."]);
    if (new Set(cot.filter(Boolean)).size !== cot.filter(Boolean).length) return setLoi(["Có hai cột cùng chọn một loại thông tin."]);
    setDang(true); setLoi([]);
    try {
      const r = await lenh.nhap(loai, dl.map((x, h) => ({ ...(coChung ? chung : {}), ...Object.fromEntries(cot.flatMap((c, i) => (c && x[i]?.trim() ? [[c, giaTri(c, x[i], h, i)]] : []))) })));
      if (r.loi.length) setLoi([`Chưa nhập dòng nào vì có ${r.loi.length} dòng lỗi${coDau ? " (không tính dòng tiêu đề)" : ""}:`, ...r.loi.slice(0, 8), ...(r.loi.length > 8 ? [`và ${r.loi.length - 8} dòng khác.`] : [])]);
      else { await nap(); if (r.bo_qua.length || r.khac.length || r.bo_sung) setKq(r); else { bao(`Đã thêm ${r.them} ${TEN_LOAI[loai]}`); veTrang(); } }
    } catch (e) { setLoi([chuLoi(e)]); }
    setDang(false);
  }
  if (kq) return <Hop ten="Đã nhập xong" dong={veTrang} gui={gui} chan={<button className="chinh" autoFocus>Xem danh sách</button>}><KetQua r={kq} loai={loai} /></Hop>;
  return <Hop lop="rong" ten="Nhập danh sách" ban={!!chu.trim() || !!tep} dong={dong} gui={gui} chan={<button className="chinh" disabled={dang}>{dang ? "Đang nhập…" : dl.length ? `Nhập ${dl.length} dòng` : "Nhập"}</button>}>
    <div className="loc-loai" role="group" aria-label="Loại danh sách">{CAC_LOAI.map((l) => <button key={l} type="button" className="nho" aria-pressed={l === loai} onClick={() => { setLoai(l); datLai(); }}>{TEN_TRANG[l]}</button>)}</div>
    {tep?.trang ? <div className="hang tep-mo"><b className="cat">{tep.ten}</b>{tep.trang.length > 1 && <select aria-label="Trang tính" value={trang} onChange={(e) => chonTrang(tep, Number(e.target.value))}>{tep.trang.map((t, i) => <option key={i} value={i}>{t.ten} ({t.dong.length} dòng)</option>)}</select>}<button type="button" onClick={moTep}>Mở tệp khác</button><button type="button" className="tran" onClick={() => { setTep(null); datLai(); }}>Bỏ tệp này</button></div>
      : <div><Truong ten="Danh sách, mỗi dòng một hồ sơ" goiY={loai === "mail" ? "Dán nguyên danh sách người bán gửi. App nhận các dấu ngăn | : ; , ---- khoảng trắng và Excel." : loai === "tk" ? "Chép thẳng từ Excel, hoặc dùng dấu | giữa các ô. Ví dụ: username|mật khẩu|mail|mật khẩu mail" : "Chép thẳng từ Excel, hoặc dùng dấu | giữa các ô."}>{(t) => <textarea {...t} autoFocus rows={6} value={chu} onChange={(e) => { setChu(e.target.value); datLai(); }} spellCheck={false} autoCorrect="off" className="kin" />}</Truong>
        <button type="button" className="mo-tep" onClick={moTep}>Mở tệp Excel hoặc CSV</button></div>}
    {bang.length > 0 && <div><p className="nhac">Mỗi cột là gì? Cột không cần thì để “Bỏ qua”.</p>
      <div className="xem-truoc" tabIndex={0} role="region" aria-label="Xem trước danh sách"><table><thead><tr>{cot.map((c, i) => <th key={i} scope="col"><select aria-label={`Cột ${i + 1}`} value={c} onChange={(e) => { setSua({ ...sua, [i]: e.target.value }); setLoi([]); }}><option value="">Bỏ qua</option>{cotCua(loai).map((x) => <option key={x.k} value={x.k}>{x.ten}</option>)}</select></th>)}</tr></thead>
        <tbody>{dl.slice(0, 5).map((x, i) => <tr key={i}>{cot.map((c, j) => <td key={j} className={c ? "" : "nhat"}>{kin(j) && x[j] ? "••••••" : giaTri(c, x[j] ?? "", i, j).slice(0, 80)}</td>)}</tr>)}</tbody></table></div>
      <label className="tick"><input type="checkbox" checked={coDau} onChange={(e) => setBo(e.target.checked)} /> Dòng đầu là tiêu đề cột</label>
      {d.token && <p className="nhac">Đã bỏ qua cột token của người bán. Người bán có thể còn giữ token đó, nên hãy đổi mật khẩu rồi kết nối mail bằng app.</p>}</div>}
    {coChung && bang.length > 0 && <fieldset><legend>Ghi chung cho cả danh sách, có thể bỏ trống</legend><div className="luoi ba">
      {([["ngay_mua", "Ngày mua"], ["noi_mua", "Nơi mua"], ["gia", "Giá mỗi tài khoản (đồng)"]] as const).map(([k, ten]) => <Truong key={k} ten={ten}>{(t) => <input {...t} type={k === "ngay_mua" ? "date" : "text"} value={chung[k] ?? ""} onChange={(e) => setChung({ ...chung, [k]: e.target.value })} autoComplete="off" />}</Truong>)}</div></fieldset>}
    {loi.length > 0 && <div className="do" role="alert" ref={(e) => e?.scrollIntoView({ block: "nearest" })}>{loi.map((x, i) => <p key={i}>{x}</p>)}</div>}
  </Hop>;
}

function KetQua({ r, loai }: { r: KetQuaNhap; loai: Loai }) {
  const gom = new Map<string, KetQuaNhap["khac"]>();
  for (const k of r.khac) { const x = gom.get(k.loai + k.ten); if (x) x.push(k); else gom.set(k.loai + k.ten, [k]); }
  const khac = [...gom.values()];
  return <>
    <ul className="kq">{r.them > 0 && <li><b className="so">{r.them}</b> {TEN_LOAI[loai]} mới</li>}{r.bo_sung > 0 && <li><b className="so">{r.bo_sung}</b> {TEN_LOAI[loai]} đã có, vừa điền thêm ô còn trống</li>}{r.bo_qua.length > 0 && <li><b className="so">{r.bo_qua.length}</b> dòng không đổi gì vì đã có trong sổ hoặc là tài khoản khác</li>}</ul>
    {khac.length > 0 && <div><h2>Khác với sổ, app giữ nguyên giá trị đang có</h2><p className="nhat">Nếu danh sách mới đúng hơn, mở hồ sơ rồi sửa tay.</p><ul className="ds-dong">{khac.slice(0, 100).map((x) => <li key={x[0].loai + x[0].ten}><span><b>{x[0].ten}</b>: {x.map((k) => thuong(tenO(k.loai, k.o))).join(", ")}</span></li>)}</ul>{khac.length > 100 && <p>và {khac.length - 100} hồ sơ khác.</p>}</div>}
  </>;
}
