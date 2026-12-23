import { useState } from "react";
import { lenh, type Loai } from "../lenh";
import { chuLoi, dung, Hop, ngayDo, OKin, ONhap, Truong } from "../chung";
import { NHOM, noiToi, oCua, sachUser, tenCua, TEN_LOAI, type O } from "../loai";

/** Mua cả lô thì các ô này giống nhau, nên giữ lại khi thêm tiếp. */
const GIU = ["trang_thai", "nhom", "ngay_mua", "noi_mua", "gia", "nha_cung_cap"];

/** Thêm hoặc sửa một hồ sơ. Chỉ gửi các ô đã đổi. */
export function BieuMau({ loai, id, dong }: { loai: Loai; id?: string; dong: () => void }) {
  const { so, nap, chon, bao } = dung();
  const cu = id ? so.get(id) : undefined;
  const [dau, setDau] = useState(() => Object.fromEntries(oCua(loai).map((o) => {
    const x = o.kieu === "noi" && cu ? noiToi(so, cu, o.k) : undefined;
    return [o.k, o.kieu === "bi_mat" ? "" : o.kieu === "noi" ? (x ? tenCua(x) : "") : o.k === "trang_thai" ? cu?.o.trang_thai || "dang_dung" : cu?.o[o.k] ?? ""];
  })) as Record<string, string>);
  const [v, setV] = useState(dau), [xoa, setXoa] = useState<string[]>([]), [daChon, setDaChon] = useState<Record<string, string | undefined>>({}), [lan, setLan] = useState(0);
  const [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false);
  const doi = (k: string, x: string, ma?: string) => { setV((c) => ({ ...c, [k]: x })); setDaChon((c) => ({ ...c, [k]: ma })); setLoi(null); };
  // Hồ sơ đã chọn mà máy kia vừa xoá thì quay về ghi theo tên.
  const conSong = (k: string) => { const b = daChon[k] ? so.get(daChon[k]!) : undefined; return !!b && !b.xoa; };
  const doiNoi = (k: string) => !!daChon[k] && daChon[k] !== cu?.o[k];
  const ban = xoa.length > 0 || Object.keys(daChon).some(doiNoi) || Object.keys(v).some((k) => v[k] !== dau[k]);
  const chinh = loai === "mail" ? "dia_chi" : loai === "tk" ? "username" : "ten";
  const sach = loai === "tk" ? sachUser(v[chinh]) : v[chinh].trim().toLowerCase();
  const giong = sach && [...so.values()].find((b) => b.loai === loai && b.id !== id && !b.xoa && b.o[chinh]?.toLowerCase() === sach);
  const coTen = (l: Loai, ten: string) => [...so.values()].some((b) => b.loai === l && !b.xoa && [b.o.ten, b.o.dia_chi, b.o.ma_may].some((x) => x?.toLowerCase() === ten.toLowerCase()));

  async function gui(tiep = false) {
    if (dang) return;
    setDang(true); setLoi(null);
    try {
      const o: Record<string, string | null> = {}, noi: Record<string, string> = {};
      for (const x of oCua(loai)) if (conSong(x.k)) { if (doiNoi(x.k)) o[x.k] = daChon[x.k]!; } else if (v[x.k] !== dau[x.k] || (!id && v[x.k])) { if (x.kieu === "noi") noi[x.k] = v[x.k]; else o[x.k] = v[x.k]; }
      for (const k of xoa) o[k] = null;
      const moi = await lenh.luu(id ?? null, loai, o, noi);
      await nap(); bao(id ? "Đã lưu" : `Đã thêm ${TEN_LOAI[loai]}`);
      if (tiep) { const m = Object.fromEntries(Object.entries(v).map(([k, x]) => [k, GIU.includes(k) ? x : ""])); setDau(m); setV(m); setDaChon({}); setLan(lan + 1); } else { chon(moi); dong(); }
    } catch (e) { setLoi(chuLoi(e)); } finally { setDang(false); }
  }

  function oNhap(o: O) {
    const co = cu?.co.includes(o.k), bo = xoa.includes(o.k);
    const moi = o.kieu === "noi" && v[o.k].trim() && !coTen(o.noi!, v[o.k].trim());
    const goiY = o.k === chinh && giong ? <span className="do">Đã có hồ sơ này trong sổ: {tenCua(giong)}</span> : moi ? `Chưa có trong sổ, sẽ thêm ${TEN_LOAI[o.noi!]} mới` : bo ? "Sẽ xoá khi lưu" : undefined;
    const dauTien = !id && o === NHOM[loai][0].o[0];
    return <Truong key={o.k} ten={o.ten} goiY={goiY} rong={o.rong}>{(t) => o.kieu !== "bi_mat" ? <ONhap t={t} o={o} gia={v[o.k]} doi={(x, ma) => doi(o.k, x, ma)} autoFocus={dauTien} />
      : <div className="canh"><OKin t={t} moi khoa={bo} gia={v[o.k]} doi={(x) => doi(o.k, x)} goiY={co ? "Đang có, để trống là giữ nguyên" : o.goi_y} />
        {co && !v[o.k] && <button type="button" aria-label={`${bo ? "Giữ" : "Xoá"} ${o.ten}`} onClick={() => setXoa((h) => bo ? h.filter((x) => x !== o.k) : [...h, o.k])}>{bo ? "Giữ" : "Xoá"}</button>}</div>}</Truong>;
  }
  return <Hop ten={cu ? `Sửa ${tenCua(cu)}` : `Thêm ${TEN_LOAI[loai]}`} ban={ban} dong={dong} gui={() => gui()} loi={loi} chan={<>{!id && <button type="button" disabled={dang} onClick={(e) => { const l = ngayDo(e.currentTarget.form); if (l) setLoi(l); else void gui(true); }}>Lưu, thêm tiếp</button>}<button className="chinh" disabled={dang}>{dang ? "Đang lưu…" : "Lưu"}</button></>}>
    <div key={lan} className="cac-nhom">{NHOM[loai].map((n) => n.ten === "Ghi chú" ? <div key={n.ten}>{n.o.map(oNhap)}</div> : <fieldset key={n.ten}><legend>{n.ten}</legend><div className="luoi">{n.o.map(oNhap)}</div></fieldset>)}</div>
  </Hop>;
}
