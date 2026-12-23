import { useState } from "react";
import { lenh, type Loai } from "../lenh";
import { dung, chuLoi, Hop, Truong } from "../chung";
import { NHOM, oCua, tenCua, TEN_LOAI, TRANG_THAI, type O } from "../loai";

/** Thêm hoặc sửa một hồ sơ. Chỉ gửi các ô đã đổi. */
export function BieuMau({ loai, id, dien, dong }: { loai: Loai; id?: string; dien?: Record<string, string>; dong: () => void }) {
  const { so, nap, chon, bao } = dung();
  const cu = id ? so.get(id) : undefined;
  const [dau] = useState(() => Object.fromEntries(oCua(loai).map((o) => {
    const v = cu?.o[o.k] ?? "";
    return [o.k, o.kieu === "bi_mat" ? "" : o.kieu === "noi" ? (v && so.get(v) && !so.get(v)!.xoa ? tenCua(so.get(v)) : "") : o.k === "trang_thai" ? v || "dang_dung" : v];
  })) as Record<string, string>);
  const [v, setV] = useState({ ...dau, ...dien });
  const [xoa, setXoa] = useState<string[]>([]);
  const [hien, setHien] = useState<string[]>([]);
  const [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false);
  const doi = (k: string, x: string) => { setV((c) => ({ ...c, [k]: x })); setLoi(null); };
  const ban = xoa.length > 0 || Object.keys(v).some((k) => v[k] !== dau[k]);
  const chinh = loai === "mail" ? "dia_chi" : loai === "tk" ? "username" : "ten";
  const giong = v[chinh].trim() && [...so.values()].find((b) => b.loai === loai && b.id !== id && !b.xoa && b.o[chinh]?.toLowerCase() === v[chinh].trim().replace(/^@/, "").toLowerCase());
  const timTheoTen = (l: Loai, ten: string) => [...so.values()].find((b) => b.loai === l && !b.xoa && [b.o.ten, b.o.dia_chi, b.o.ma_may].some((x) => x?.toLowerCase() === ten.toLowerCase()));

  async function gui() {
    setDang(true); setLoi(null);
    try {
      const o: Record<string, string | null> = {};
      for (const x of oCua(loai)) if (x.kieu !== "noi" && (v[x.k] !== dau[x.k] || (!id && v[x.k]))) o[x.k] = v[x.k];
      for (const k of xoa) o[k] = null;
      const noi: Record<string, string> = {};
      for (const x of oCua(loai)) if (x.kieu === "noi" && v[x.k] !== dau[x.k]) noi[x.k] = v[x.k];
      const moi = await lenh.luu(id ?? null, loai, o, noi);
      await nap(); chon(moi); bao(id ? "Đã lưu" : `Đã thêm ${TEN_LOAI[loai]}`); dong();
    } catch (e) { setLoi(chuLoi(e)); } finally { setDang(false); }
  }

  function oNhap(o: O) {
    const co = cu?.co.includes(o.k), bo = xoa.includes(o.k);
    const moi = o.kieu === "noi" && v[o.k].trim() && !timTheoTen(o.noi!, v[o.k].trim());
    const goiY = o.k === chinh && giong ? <span className="do">Đã có hồ sơ này trong sổ: {tenCua(giong)}</span> : moi ? `Chưa có trong sổ, sẽ thêm ${TEN_LOAI[o.noi!]} mới` : bo ? "Sẽ xoá khi lưu" : undefined;
    return <Truong key={o.k} ten={o.ten} goiY={goiY} rong={o.rong}>{(t) => {
      const c = { ...t, name: o.k, value: v[o.k], placeholder: o.goi_y, autoFocus: !id && o === NHOM[loai][0].o[0], onChange: (e: { target: { value: string } }) => doi(o.k, e.target.value) };
      const tatSua = { autoComplete: "off", autoCorrect: "off", autoCapitalize: "none", spellCheck: false };
      if (o.kieu === "dai") return <textarea {...c} rows={3} />;
      if (o.kieu === "chon") return <select {...c}>{Object.entries(TRANG_THAI).map(([k, x]) => <option key={k} value={k}>{x}</option>)}</select>;
      if (o.kieu === "ngay") return <input {...c} type="date" min="2000-01-01" max="2099-12-31" />;
      if (o.kieu === "noi") return <><input {...c} {...tatSua} list={t.id + "l"} placeholder="Gõ để chọn hoặc thêm mới" /><datalist id={t.id + "l"}>{[...so.values()].filter((b) => b.loai === o.noi && !b.xoa).map((b) => <option key={b.id} value={tenCua(b)} />)}</datalist></>;
      if (o.kieu === "bi_mat") return <div className="canh">
        <input {...c} {...tatSua} type={hien.includes(o.k) ? "text" : "password"} autoComplete="new-password" disabled={bo} placeholder={co ? "Đang có, để trống là giữ nguyên" : o.goi_y} />
        {v[o.k] && <button type="button" aria-label={`${hien.includes(o.k) ? "Ẩn" : "Xem"} ${o.ten}`} onClick={() => setHien((h) => h.includes(o.k) ? h.filter((x) => x !== o.k) : [...h, o.k])}>{hien.includes(o.k) ? "Ẩn" : "Xem"}</button>}
        {co && !v[o.k] && <button type="button" aria-label={`${bo ? "Giữ" : "Xoá"} ${o.ten}`} onClick={() => setXoa((h) => bo ? h.filter((x) => x !== o.k) : [...h, o.k])}>{bo ? "Giữ" : "Xoá"}</button>}
      </div>;
      return <input {...c} {...(o.k === "ten" || o.k === "noi_mua" || o.k === "nhom" || o.k === "vi_tri" ? { autoComplete: "off" } : tatSua)} inputMode={o.kieu === "tien" ? "numeric" : undefined} />;
    }}</Truong>;
  }
  return <Hop ten={cu ? `Sửa ${tenCua(cu)}` : `Thêm ${TEN_LOAI[loai]}`} ban={ban} dong={dong} gui={gui} loi={loi} chan={<button className="chinh" disabled={dang}>{dang ? "Đang lưu…" : "Lưu"}</button>}>
    {NHOM[loai].map((n) => n.ten === "Ghi chú" ? <div key={n.ten}>{n.o.map(oNhap)}</div> : <fieldset key={n.ten}><legend><h3>{n.ten}</h3></legend><div className="luoi">{n.o.map(oNhap)}</div></fieldset>)}
  </Hop>;
}
