import { useState } from "react";
import { lenh, type Loai } from "../lenh";
import { chuLoi, dung, Hop, ONhap, Truong } from "../chung";
import { oCua, tenCua, TEN_LOAI } from "../loai";

/** Các ô hay giống nhau giữa nhiều hồ sơ. Tên, mật khẩu, địa chỉ thì không: mỗi hồ sơ một khác. */
const O_CHUNG: Record<Loai, string[]> = { tk: ["trang_thai", "nhom", "may", "ip", "ngay_mua", "noi_mua", "gia"], mail: ["trang_thai", "ngay_mua", "noi_mua", "gia"], may: ["loai", "vi_tri"], ip: ["nha_cung_cap", "het_han"] };

export function SuaNhieu({ ids, dong }: { ids: string[]; dong: () => void }) {
  const { so, nap, bao } = dung();
  const loai = so.get(ids[0])!.loai as Loai, o = O_CHUNG[loai].map((k) => oCua(loai).find((x) => x.k === k)!);
  const [v, setV] = useState<Record<string, string>>({}), [daChon, setDaChon] = useState<Record<string, string | undefined>>({}), [trang, setTrang] = useState<string[]>([]), [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false);
  const co = o.filter((x) => v[x.k]?.trim() || trang.includes(x.k));
  async function gui() {
    if (!co.length) return setLoi("Hãy điền ít nhất một ô cần đổi.");
    setDang(true); setLoi(null);
    try {
      const thuong: Record<string, string | null> = {}, noi: Record<string, string> = {};
      for (const x of co) { const bo = trang.includes(x.k); const ma = daChon[x.k], chonRoi = ma && so.get(ma) && !so.get(ma)!.xoa; if (!bo && chonRoi) thuong[x.k] = ma!; else if (x.kieu === "noi") noi[x.k] = bo ? "" : v[x.k]; else thuong[x.k] = bo ? null : v[x.k]; }
      const n = await lenh.luuNhieu(ids, loai, thuong, noi); await nap(); bao(`Đã đổi ${n} ${TEN_LOAI[loai]}${n < ids.length ? `, bỏ qua ${ids.length - n} hồ sơ vừa bị xoá` : ""}`); dong();
    } catch (e) { setLoi(chuLoi(e)); setDang(false); }
  }
  return <Hop ten={`Đổi thông tin ${ids.length} ${TEN_LOAI[loai]}`} ban={co.length > 0} dong={dong} gui={gui} loi={loi} chan={<button className="chinh" disabled={dang}>{dang ? "Đang lưu…" : `Đổi ${ids.length} ${TEN_LOAI[loai]}`}</button>}>
    <p className="nhat">{ids.slice(0, 5).map((i) => tenCua(so.get(i))).join(", ")}{ids.length > 5 ? ` và ${ids.length - 5} hồ sơ khác` : ""}. Ô để trống thì giữ nguyên như cũ.</p>
    <div className="luoi">{o.map((x) => { const bo = trang.includes(x.k); return <Truong key={x.k} ten={x.ten} goiY={bo ? "Sẽ xoá trắng ô này" : undefined}>{(t) => <div className="canh">
      {bo ? <input {...t} disabled value="" /> : <ONhap t={t} o={x} giu gia={v[x.k] ?? ""} doi={(y, ma) => { setV((c) => ({ ...c, [x.k]: y })); setDaChon((c) => ({ ...c, [x.k]: ma })); setLoi(null); }} />}
      {x.k !== "trang_thai" && (bo || !v[x.k]) && <button type="button" aria-label={`${bo ? "Giữ nguyên" : "Xoá trắng"} ${x.ten}`} onClick={() => { setTrang((c) => bo ? c.filter((k) => k !== x.k) : [...c, x.k]); setLoi(null); }}>{bo ? "Giữ" : "Xoá trắng"}</button>}</div>}</Truong>; })}</div>
  </Hop>;
}
