import { useMemo, useState } from "react";
import type { BanGhi, Loai } from "../lenh";
import { dung, Sang, theoTen, type LocBang } from "../chung";
import { boDau, chuTim, conNgay, hetHan, kenhDung, laHotmail, ngayVN, noiToi, tenCua, TEN_LOAI, TRANG_THAI, type So } from "../loai";
import { TrangThaiChu } from "./HoSo";

type Cot = { ten: string; rong?: string; lop?: string; o: (b: BanGhi, so: So) => React.ReactNode };
const noi = (k: string, ten: string, lop?: string, rong?: string): Cot => ({ ten, lop, rong, o: (b, so) => { const x = noiToi(so, b, k); return x ? <span className="cat">{tenCua(x)}</span> : <span className="trong-o">Chưa có</span>; } });
const chu = (k: string, ten: string, lop?: string): Cot => ({ ten, lop, o: (b) => <span className="cat">{b.o[k]}</span> });
const soKenh: Cot = { ten: "Số kênh", rong: "84px", o: (b, so) => <span className="so">{kenhDung(so, b.id).length || <span className="nhat">0</span>}</span> };
const COT: Record<Loai, Cot[]> = {
  tk: [noi("mail", "Mail", undefined, "25%"), noi("may", "Máy", "phu1"), noi("ip", "IP", "phu1"), { ten: "Ngày mua", rong: "106px", lop: "phu2", o: (b) => <span className="so">{ngayVN(b.o.ngay_mua)}</span> }, { ten: "Trạng thái", rong: "136px", o: (b) => <TrangThaiChu k={b.o.trang_thai} /> }],
  mail: [{ ten: "Nhận mã", rong: "150px", o: (b) => laHotmail(b.o.dia_chi) ? <span className={"tt " + (b.ket_noi ? "noi" : "chua")}>{b.ket_noi ? "Đã kết nối" : "Chưa kết nối"}</span> : <span className="nhat">Chỉ có với Hotmail</span> }, chu("sdt", "Số điện thoại", "phu2"), chu("noi_mua", "Nơi mua", "phu1"), soKenh],
  may: [chu("ma_may", "Mã máy"), chu("loai", "Loại máy", "phu1"), chu("vi_tri", "Để ở đâu", "phu2"), soKenh],
  ip: [chu("dia_chi", "Địa chỉ"), chu("nha_cung_cap", "Nhà cung cấp", "phu2"), { ten: "Hạn dùng", rong: "150px", o: (b) => b.o.het_han ? <span className={conNgay(b.o.het_han) <= 7 ? "do" : ""}>{hetHan(b.o.het_han)}</span> : <span className="nhat">Không ghi</span> }, soKenh],
};

export function Bang({ loai, ds, chonId, tim = "" }: { loai: Loai; ds: BanGhi[]; chonId: string | null; tim?: string }) {
  const { so, chon } = dung();
  const [han, setHan] = useState(200);
  const cot = COT[loai];
  return <>
    <table aria-label={`Danh sách ${TEN_LOAI[loai]}`}>
      <colgroup><col style={{ width: loai === "tk" ? "25%" : "30%" }} />{cot.map((c) => <col key={c.ten} className={c.lop} style={{ width: c.rong }} />)}</colgroup>
      <thead><tr><th scope="col">{{ tk: "Kênh", mail: "Địa chỉ", may: "Tên máy", ip: "Tên IP" }[loai]}</th>{cot.map((c) => <th key={c.ten} scope="col" className={c.lop}>{c.ten}</th>)}</tr></thead>
      <tbody>{ds.slice(0, han).map((b) => <tr key={b.id} aria-selected={b.id === chonId} onClick={() => chon(b.id)}>
        <th scope="row"><button className="chu cat" onClick={(e) => { e.stopPropagation(); chon(b.id); }}><Sang chu={tenCua(b)} tim={tim} /></button>
          {loai === "tk" && b.o.ten && b.o.username && <span className="nhat cat">@<Sang chu={b.o.username} tim={tim} /></span>}{b.trung.length > 0 && <span className="do">Cần chọn mật khẩu đúng</span>}</th>
        {cot.map((c) => <td key={c.ten} className={c.lop}>{c.o(b, so)}</td>)}
      </tr>)}</tbody>
    </table>
    {ds.length > han && <p style={{ marginTop: 14 }}><button onClick={() => setHan(han + 500)}>Hiện thêm, còn {ds.length - han}</button></p>}
  </>;
}

export function TrangDS({ loai, chonId, loc, setLoc }: { loai: Loai; chonId: string | null; loc: LocBang; setLoc: (l: LocBang) => void }) {
  const { so, sua, nhap } = dung();
  const [nhom, setNhom] = useState("");
  const tatCa = useMemo(() => [...so.values()].filter((b) => b.loai === loai && !b.xoa).sort(theoTen(tenCua)), [so, loai]);
  const cacNhom = useMemo(() => [...new Set(tatCa.map((b) => b.o.nhom).filter(Boolean))].sort((a, b) => a.localeCompare(b, "vi")), [tatCa]);
  const ds = tatCa.filter((b) => (!loc.tt || (b.o.trang_thai || "dang_dung") === loc.tt) && (!nhom || b.o.nhom === nhom)
    && (!loc.thieu || (loc.thieu === "ket_noi" ? laHotmail(b.o.dia_chi) && !b.ket_noi : loc.thieu === "het_han" ? !!b.o.het_han && conNgay(b.o.het_han) <= 7 : loc.thieu === "trung" ? b.trung.length > 0 : !noiToi(so, b, loc.thieu))));
  const ten = { tk: "Kênh TikTok", mail: "Mail", may: "Máy", ip: "IP" }[loai];
  const tenThieu: Record<string, string> = { mail: "Chưa có mail", may: "Chưa có máy", ip: "Chưa có IP", ket_noi: "Hotmail chưa kết nối", het_han: "Hết hạn trong 7 ngày", trung: "Mật khẩu cần chọn" };
  const coLoc = loc.tt || loc.thieu || nhom;
  return <section style={{ marginBottom: 32 }}>
    <div className="dau">{loai === "may" || loai === "ip" ? <h2 style={{ marginRight: "auto", fontSize: 18 }}>{ten}</h2> : <h1>{ten}</h1>}
      {tatCa.length > 0 && <button onClick={() => nhap(loai)}>Dán danh sách</button>}{loai !== "tk" && <button className={tatCa.length || loai === "ip" ? "" : "chinh"} onClick={() => sua(loai)}>Thêm {TEN_LOAI[loai]}</button>}</div>
    {(loai === "tk" || loc.thieu) && tatCa.length > 0 && <div className="loc">
      {loai === "tk" && <><button className="nho" aria-pressed={!loc.tt} onClick={() => setLoc({ ...loc, tt: undefined })}>Tất cả <span className="so">{tatCa.length}</span></button>
        {Object.entries(TRANG_THAI).map(([k, x]) => { const n = tatCa.filter((b) => (b.o.trang_thai || "dang_dung") === k).length; return n > 0 && <button key={k} className="nho" aria-pressed={loc.tt === k} onClick={() => setLoc({ ...loc, tt: loc.tt === k ? undefined : k })}>{x} <span className="so">{n}</span></button>; })}</>}
      {loc.thieu && <button className="nho" aria-pressed="true" onClick={() => setLoc({ ...loc, thieu: undefined })}>{tenThieu[loc.thieu]}, bỏ lọc</button>}
      {cacNhom.length > 0 && <select aria-label="Lọc theo nhóm" value={nhom} onChange={(e) => setNhom(e.target.value)}><option value="">Mọi nhóm</option>{cacNhom.map((n) => <option key={n}>{n}</option>)}</select>}
    </div>}
    {ds.length > 0 ? <Bang key={JSON.stringify([loc, nhom])} loai={loai} ds={ds} chonId={chonId} />
      : coLoc ? <p className="nhat">Không có hồ sơ nào khớp bộ lọc.</p>
      : <div className="moi"><p>{{ tk: "Chưa có kênh nào. Thêm từng kênh, hoặc dán cả danh sách từ Excel.", mail: "Chưa có mail nào. Có thể dán danh sách dạng mail|mật khẩu.", may: "Chưa có máy nào. Thêm mã máy để biết kênh nào đang chạy trên máy nào.", ip: "Chưa có IP nào. Đặt tên cho từng IP để dễ nhớ, ghi cả ngày hết hạn." }[loai]}</p><button onClick={() => nhap(loai)}>Dán danh sách {TEN_LOAI[loai]}</button></div>}
  </section>;
}

export function KetQuaTim({ tim, chonId }: { tim: string; chonId: string | null }) {
  const { so } = dung();
  const chuTimMap = useMemo(() => [...so.values()].filter((b) => !b.xoa && ["tk", "mail", "may", "ip"].includes(b.loai)).map((b) => [b, chuTim(so, b)] as const), [so]);
  const tu = boDau(tim.trim().replace(/^@/, "")).split(/\s+/);
  const ds = chuTimMap.filter(([, c]) => tu.every((t) => c.includes(t))).map((x) => x[0]).sort(theoTen(tenCua));
  if (!ds.length) return <div className="moi"><h1>Không thấy “{tim}”</h1><p className="nhat">Thử tên kênh, mail, số điện thoại, mã máy, tên IP hoặc một chữ trong ghi chú.</p></div>;
  return <>{(["tk", "mail", "may", "ip"] as Loai[]).map((l) => { const x = ds.filter((b) => b.loai === l); return x.length > 0 && <section key={l} style={{ marginBottom: 28 }}><h2 style={{ marginBottom: 6 }}>{{ tk: "Kênh TikTok", mail: "Mail", may: "Máy", ip: "IP" }[l]} <span className="nhat so">{x.length}</span></h2><Bang loai={l} ds={x} chonId={chonId} tim={tim.trim().replace(/^@/, "")} /></section>; })}</>;
}
