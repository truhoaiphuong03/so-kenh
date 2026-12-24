import { useRef, useState } from "react";
import { lenh, type Kenh, type Loai } from "../lenh";
import { Anh, chuLoi, dung, Hop, ngayDo, OKin, ONhap, Truong } from "../chung";
import { NHOM, noiToi, oCua, sachUser, soGon, tenCua, TEN_LOAI, type O } from "../loai";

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
  // `vMoi` luôn là chữ mới nhất trong form, đọc được ngay mà không đợi vẽ lại (nhấn Enter thì tìm và lưu xảy ra cùng lúc).
  const vMoi = useRef(v), dat = (n: Record<string, string>) => { vMoi.current = n; setV(n); };
  // Gõ xong username thì tìm kênh trên TikTok, điền các ô còn trống. `tuDien` = các ô app đã điền, để đổi sang kênh khác thì thay được.
  const tim = useRef<{ u: string; p: Promise<Kenh | null>; xong: boolean } | null>(null), tuDien = useRef<Record<string, string>>({});
  const [thay, setThay] = useState<{ k?: Kenh; loi?: string } | null>(null);
  function timKenh() {
    if (loai !== "tk") return;
    // ID kênh là dãy số; gõ @ten hay link vào đó thì hiểu là username.
    if (!vMoi.current.username.trim() && /[^\d\s]/.test(vMoi.current.id_kenh)) dat({ ...vMoi.current, username: vMoi.current.id_kenh.trim(), id_kenh: "" });
    const u = sachUser(vMoi.current.username);
    if (tim.current?.u === u) return;
    const n = { ...vMoi.current }; for (const [k, x] of Object.entries(tuDien.current)) if (n[k] === x) n[k] = "";
    tuDien.current = {}; dat(n);
    if (!u || u === cu?.o.username) { tim.current = null; setThay(null); return; }
    setThay({});
    const t = { u, xong: false } as NonNullable<typeof tim.current>; tim.current = t;
    t.p = lenh.timKenh(u).then((k) => {
      t.xong = true; if (tim.current !== t) return k;
      const m = Object.fromEntries(Object.entries({ ten: k.ten, id_kenh: k.id }).filter(([o, x]) => x && !vMoi.current[o].trim()));
      tuDien.current = m; dat({ ...vMoi.current, ...m }); setThay({ k });
      return k;
      // Lỗi thì quên lượt này, để rời ô lần nữa hay bấm Lưu là tìm lại.
    }, (e) => { t.xong = true; if (tim.current === t) { tim.current = null; setThay({ loi: chuLoi(e) }); } return null; });
  }
  const doi = (k: string, x: string, ma?: string) => { dat({ ...vMoi.current, [k]: x }); setDaChon((c) => ({ ...c, [k]: ma })); setLoi(null); };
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
    setDang(true); setLoi(null); timKenh();
    const v = vMoi.current, cho = tim.current, dien = !cho?.xong;
    try {
      const o: Record<string, string | null> = {}, noi: Record<string, string> = {};
      for (const x of oCua(loai)) if (conSong(x.k)) { if (doiNoi(x.k)) o[x.k] = daChon[x.k]!; } else if (v[x.k] !== dau[x.k] || (!id && v[x.k])) { if (x.kieu === "noi") noi[x.k] = v[x.k]; else o[x.k] = v[x.k]; }
      for (const k of xoa) o[k] = null;
      const moi = await lenh.luu(id ?? null, loai, o, noi);
      await nap(); bao(id ? "Đã lưu" : `Đã thêm ${TEN_LOAI[loai]}`);
      // Ảnh và số liệu gắn sau, không bắt người dùng đợi TikTok.
      if (cho) void cho.p.then(async (k) => { if (!k) return bao(`Đã lưu, nhưng chưa lấy được ảnh và số liệu của @${cho.u}`, undefined, true); try { await lenh.ganKenh(moi, k, dien); await nap(); } catch { /* kênh vừa đổi hoặc sổ vừa khoá: bấm Cập nhật số liệu trong hồ sơ là có */ } });
      if (tiep) { tim.current = null; tuDien.current = {}; setThay(null); const m = Object.fromEntries(Object.entries(v).map(([k, x]) => [k, GIU.includes(k) ? x : ""])); setDau(m); dat(m); setDaChon({}); setLan(lan + 1); } else { chon(moi); dong(); }
    } catch (e) { setLoi(chuLoi(e)); } finally { setDang(false); }
  }

  function oNhap(o: O) {
    const co = cu?.co.includes(o.k), bo = xoa.includes(o.k);
    const moi = o.kieu === "noi" && v[o.k].trim() && !coTen(o.noi!, v[o.k].trim());
    const goiY = o.k === chinh && giong ? <span className="do">Đã có hồ sơ này trong sổ: {tenCua(giong)}</span> : o.k === "username" && loai === "tk" ? <span role="status">{!thay ? "Gõ xong, app tự tìm tên, ảnh và số liệu trên TikTok" : thay.loi ? <span className="do">{thay.loi}</span> : !thay.k ? "Đang tìm kênh trên TikTok…" : <span className="thay-kenh"><Anh src={thay.k.anh} ten={thay.k.ten} co={36} /><span><b>{thay.k.ten || "@" + thay.k.username}</b><br />{soGon(thay.k.fl)} người theo dõi, {soGon(thay.k.tim)} lượt thích{thay.k.id && v.id_kenh.trim() && v.id_kenh.trim() !== thay.k.id && <><br /><span className="do">ID kênh đang ghi là của kênh khác, hãy xem lại tên và ID</span></>}</span></span>}</span> : moi ? `Chưa có trong sổ, sẽ thêm ${TEN_LOAI[o.noi!]} mới` : bo ? "Sẽ xoá khi lưu" : undefined;
    const dauTien = !id && o === NHOM[loai][0].o[0];
    return <Truong key={o.k} ten={o.ten} goiY={goiY} rong={o.rong}>{(t) => o.kieu !== "bi_mat" ? <ONhap t={t} o={o} gia={v[o.k]} doi={(x, ma) => doi(o.k, x, ma)} autoFocus={dauTien} />
      : <div className="canh"><OKin t={t} moi khoa={bo} gia={v[o.k]} doi={(x) => doi(o.k, x)} goiY={co ? "Đang có, để trống là giữ nguyên" : o.goi_y} />
        {co && !v[o.k] && <button type="button" aria-label={`${bo ? "Giữ" : "Xoá"} ${o.ten}`} onClick={() => setXoa((h) => bo ? h.filter((x) => x !== o.k) : [...h, o.k])}>{bo ? "Giữ" : "Xoá"}</button>}</div>}</Truong>;
  }
  return <Hop ten={cu ? `Sửa ${tenCua(cu)}` : `Thêm ${TEN_LOAI[loai]}`} ban={ban} dong={dong} gui={() => gui()} loi={loi} chan={<>{!id && <button type="button" disabled={dang} onClick={(e) => { const l = ngayDo(e.currentTarget.form); if (l) setLoi(l); else void gui(true); }}>Lưu, thêm tiếp</button>}<button className="chinh" disabled={dang}>{dang ? "Đang lưu…" : "Lưu"}</button></>}>
    <div key={lan} className="cac-nhom" onBlur={(e) => { if (["username", "id_kenh"].includes((e.target as unknown as HTMLInputElement).name)) timKenh(); }}>{NHOM[loai].map((n) => n.ten === "Ghi chú" ? <div key={n.ten}>{n.o.map(oNhap)}</div> : <fieldset key={n.ten}><legend>{n.ten}</legend><div className="luoi">{n.o.map(oNhap)}</div></fieldset>)}</div>
  </Hop>;
}
