import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import type { BanGhi, Loai } from "../lenh";
import { Anh, dung, nhoMay, Sang, soChu, theoTen, TrangThaiChu, useChep, type LocBang } from "../chung";
import { Bieu } from "../bieu";
import { boDau, CAC_LOAI, chuTim, conNgay, hetHan, LOC, lyDo, ngayVN, nhanDuocMa, noiToi, soGon, tenCua, TEN_LOAI, TEN_TRANG, tinhTrang, TRANG_THAI, type DungBoi, type So } from "../loai";

type Canh = { so: So; dungBoi: DungBoi };
/** `gia` = giá trị thật để sắp xếp; trống thì luôn xuống cuối. */
type Cot = { k: string; ten: string; rong?: string; lop?: string; gia?: (b: BanGhi, c: Canh) => string | number | undefined; o: (b: BanGhi, c: Canh) => ReactNode };
const Thieu = () => <span className="trong-o">Chưa có</span>;
const chu = (k: string, ten: string, lop?: string, rong?: string): Cot => ({ k, ten, lop, rong, gia: (b) => b.o[k], o: (b) => <span className="cat">{b.o[k]}</span> });
const tenNoi = (b: BanGhi, so: So, k: string) => { const x = noiToi(so, b, k); return x && tenCua(x); };
const ngayMua: Cot = { k: "ngay_mua", ten: "Ngày mua", rong: "102px", lop: "phu2", gia: (b) => b.o.ngay_mua, o: (b) => <span className="so">{ngayVN(b.o.ngay_mua)}</span> };
const trangThai: Cot = { k: "trang_thai", ten: "Trạng thái", rong: "136px", gia: (b) => Object.keys(TRANG_THAI).indexOf(tinhTrang(b)), o: (b) => <TrangThaiChu k={b.o.trang_thai} /> };
const kenh: Cot = { k: "kenh", ten: "Kênh đang dùng", gia: (b, c) => c.dungBoi(b.id).length || undefined, o: (b, c) => { const x = c.dungBoi(b.id); return x.length ? <span className="hai-dong"><span className="cat">{tenCua(x[0])}</span>{x.length > 1 && <span className="nhat">và {x.length - 1} kênh khác</span>}</span> : <span className="nhat">Còn trống</span>; } };
const chep = (o: [string, string][], rong: string): Cot => ({ k: "chep", ten: "Chép nhanh", rong, lop: "phu3", o: (b) => <Chep b={b} o={o} /> });
const COT: Record<Loai, Cot[]> = {
  tk: [
    { k: "mail", ten: "Mail", gia: (b, c) => tenNoi(b, c.so, "mail"), o: (b, c) => { const m = tenNoi(b, c.so, "mail"); return m ? <span className="cat">{m}</span> : <Thieu />; } },
    { k: "may", ten: "Máy và IP", rong: "106px", lop: "phu1", gia: (b, c) => tenNoi(b, c.so, "may") ?? tenNoi(b, c.so, "ip"), o: (b, c) => { const m = tenNoi(b, c.so, "may"), i = tenNoi(b, c.so, "ip"); return m || i ? <span className="hai-dong"><span className="cat">{m ?? <span className="nhat">Chưa có máy</span>}</span><span className="cat nhat">{i ?? "Chưa có IP"}</span></span> : <Thieu />; } },
    { k: "fl", ten: "Theo dõi", rong: "92px", lop: "phu2", gia: (b) => b.so_lieu?.fl, o: (b) => b.so_lieu && <span className="so" title={`${b.so_lieu.fl.toLocaleString("vi-VN")} người theo dõi`}>{soGon(b.so_lieu.fl)}</span> },
    ngayMua, trangThai, chep([["username", "User"], ["mat_khau", "Mật khẩu"], ["ma_2fa", "2FA"]], "168px"),
  ],
  mail: [kenh, { k: "nhan_ma", ten: "Nhận mã", rong: "132px", lop: "phu1", gia: (b, c) => (nhanDuocMa(c.so, b) ? 0 : 1), o: (b, c) => { const co = nhanDuocMa(c.so, b); return <span className={"tt " + (co ? "noi" : "chua")}>{co ? "Có nhận" : "Chưa nhận"}</span>; } }, ngayMua, trangThai, chep([["dia_chi", "Địa chỉ"], ["mat_khau", "Mật khẩu"], ["ma_2fa", "2FA"]], "184px")],
  may: [chu("ma_may", "Mã máy"), chu("loai", "Loại máy", "phu1"), chu("vi_tri", "Để ở đâu", "phu2"), kenh, chep([["ma_may", "Mã máy"]], "88px")],
  ip: [chu("dia_chi", "Địa chỉ"), chu("nha_cung_cap", "Nhà cung cấp", "phu2"), { k: "het_han", ten: "Hạn dùng", rong: "156px", gia: (b) => b.o.het_han, o: (b) => (b.o.het_han ? <span className={conNgay(b.o.het_han) <= 7 ? "do" : ""}>{hetHan(b.o.het_han)}</span> : <span className="nhat">Không ghi</span>) }, kenh, chep([["dia_chi", "Địa chỉ"], ["mat_khau", "Mật khẩu"]], "148px")],
};

/** Các nút chép hiện sẵn, chỉ những ô hồ sơ này đang có. */
function Chep({ b, o }: { b: BanGhi; o: [string, string][] }) {
  const c = useChep();
  return <span className="chep-nhanh">{o.map(([k, ten]) => (b.o[k] || b.co.includes(k === "ma_2fa" ? "khoa_2fa" : k)) && <button key={k} className="nho tran" aria-label={`Chép ${ten} của ${tenCua(b)}`} onClick={(e) => { e.stopPropagation(); c(b, k); }}>{ten}</button>)}</span>;
}

type Xep = { k: string; xuoi: boolean };
type ChonNhieu = { co: Set<string>; doi: (ids: string[], bat: boolean) => void };
const DAU: Record<Loai, string> = { tk: "Kênh", mail: "Địa chỉ", may: "Tên máy", ip: "Tên IP" };

function Bang({ loai, ds, tim = "", tu, xep, doiXep, nhieu }: { loai: Loai; ds: BanGhi[]; tim?: string; tu?: string[]; xep?: Xep; doiXep?: (k: string) => void; nhieu?: ChonNhieu }) {
  const { so, dungBoi, chon, chonId } = dung();
  const [han, setHan] = useState(200), moc = useRef<string | null>(null);
  const cot = COT[loai], hien = ds.slice(0, han), c = { so, dungBoi };
  const tieuDe = (k: string, ten: string, sap: boolean) => (doiXep && sap ? <button className="xep" onClick={() => doiXep(k)}>{ten}{xep?.k === k ? <Bieu ten={xep.xuoi ? "len" : "xuong"} co={14} /> : null}</button> : ten);
  const huong = (k: string) => (xep?.k === k ? (xep.xuoi ? "ascending" : "descending") : undefined);
  const phim = (e: KeyboardEvent<HTMLElement>) => {
    if ((e.key !== "ArrowDown" && e.key !== "ArrowUp") || !(e.target as HTMLElement).dataset.dong) return;
    const tr = (e.target as HTMLElement).closest("tr")!, n = (e.key === "ArrowDown" ? tr.nextElementSibling : tr.previousElementSibling)?.querySelector<HTMLElement>("[data-dong]");
    e.preventDefault(); if (!n) return; n.focus(); if (chonId) chon(n.dataset.dong!);
  };
  const danhDau = (i: number, giuShift: boolean) => {
    const bat = !nhieu!.co.has(hien[i].id), m = giuShift && nhieu!.co.size ? hien.findIndex((x) => x.id === moc.current) : -1, [a, b] = m >= 0 ? [Math.min(i, m), Math.max(i, m)] : [i, i];
    nhieu!.doi(hien.slice(a, b + 1).map((x) => x.id), bat); moc.current = hien[i].id;
  };
  const daChon = nhieu ? ds.filter((b) => nhieu.co.has(b.id)).length : 0;
  return <>
    <table aria-label={`Danh sách ${TEN_LOAI[loai]}`}>
      <colgroup>{nhieu && <col style={{ width: 38 }} />}<col style={{ width: loai === "tk" ? "24%" : "27%" }} />{cot.map((x) => <col key={x.k} className={x.lop} style={{ width: x.rong }} />)}</colgroup>
      <thead><tr>{nhieu && <th scope="col" className="o-tick"><input type="checkbox" aria-label="Chọn tất cả" checked={daChon > 0 && daChon === ds.length} ref={(e) => { if (e) e.indeterminate = daChon > 0 && daChon < ds.length; }} onChange={() => nhieu.doi(ds.map((b) => b.id), daChon < ds.length)} /></th>}
        <th scope="col" aria-sort={huong("ten")}>{tieuDe("ten", DAU[loai], true)}</th>{cot.map((x) => <th key={x.k} scope="col" className={x.lop} aria-sort={huong(x.k)}>{tieuDe(x.k, x.ten, !!x.gia)}</th>)}</tr></thead>
      <tbody onKeyDown={phim}>{hien.map((b, i) => { const ld = tu ? lyDo(so, b, tu) : ""; return <tr key={b.id} className={(b.id === chonId ? "dang-mo" : "") + (nhieu?.co.has(b.id) ? " da-chon" : "")} onClick={() => chon(b.id)}>
        {nhieu && <td className="o-tick" onClick={(e) => e.stopPropagation()}><input type="checkbox" aria-label={`Chọn ${tenCua(b)}`} checked={nhieu.co.has(b.id)} onChange={(e) => danhDau(i, (e.nativeEvent as MouseEvent).shiftKey)} /></td>}
        <th scope="row" className={loai === "tk" ? "co-anh" : undefined}>{loai === "tk" && <Anh src={b.anh} ten={tenCua(b)} co={32} />}<button className="chu cat" data-dong={b.id} aria-current={b.id === chonId ? "true" : undefined} title={tenCua(b)} onClick={(e) => { e.stopPropagation(); chon(b.id); }}><Sang chu={tenCua(b)} tim={tim} /></button>
          {loai === "tk" && b.o.ten && b.o.username && <span className="nhat cat">@<Sang chu={b.o.username} tim={tim} /></span>}
          {ld && <span className="nhat cat"><Sang chu={ld} tim={tim} /></span>}
          {b.trung.length > 0 && <span className="do">Cần chọn mật khẩu đúng</span>}</th>
        {cot.map((x) => <td key={x.k} className={x.lop}>{x.o(b, c)}</td>)}
      </tr>; })}</tbody>
    </table>
    {ds.length > han && <p className="hien-them"><button onClick={() => setHan(han + 500)}>Hiện thêm, còn {ds.length - han}</button></p>}
  </>;
}

const TRONG: Record<Loai, string> = { tk: "Chưa có kênh nào. Thêm từng kênh, hoặc nhập cả danh sách từ Excel.", mail: "Chưa có mail nào. Dán nguyên danh sách người bán gửi, app tự tách mail và mật khẩu.", may: "Chưa có máy nào. Ghi mã máy để biết kênh nào đang chạy trên máy nào.", ip: "Chưa có IP nào. Đặt tên cho từng IP và ghi ngày hết hạn, app sẽ nhắc trước 7 ngày." };
const LOC_CHIP: Record<Loai, string[]> = { tk: [], mail: ["co_kenh", "con_trong", "ket_noi"], may: ["co_kenh", "con_trong"], ip: ["co_kenh", "con_trong", "het_han"] };
const LOC_THEM: Record<Loai, string[]> = { tk: ["chua_mail", "chua_may", "chua_ip", "trung"], mail: ["trung"], may: [], ip: ["trung"] };

export function TrangDS({ loai, locDau, cuonToi }: { loai: Loai; locDau: LocBang; cuonToi?: boolean }) {
  const { so, dungBoi, sua, nhap, suaNhieu, xoa } = dung();
  const [loc, setLoc] = useState<LocBang>({ tt: locDau.tt, loc: locDau.loc }), [nhomChon, setNhom] = useState(""), [co, setCo] = useState<Set<string>>(new Set());
  const [xep, setXep] = useState<Xep>(() => { const x = nhoMay.doc<Xep>("xep_" + loai, { k: "ten", xuoi: true }); return x.k === "ten" || COT[loai].some((c) => c.k === x.k && c.gia) ? x : { k: "ten", xuoi: true }; });
  const r = useRef<HTMLElement>(null);
  useEffect(() => { if (cuonToi) r.current?.scrollIntoView(); }, [cuonToi]);
  const tatCa = useMemo(() => [...so.values()].filter((b) => b.loai === loai && !b.xoa).sort(theoTen), [so, loai]);
  const cacNhom = useMemo(() => [...new Set(tatCa.map((b) => b.o.nhom).filter(Boolean))].sort(soChu), [tatCa]);
  // Nhóm vừa bị đổi tên hết thì bộ lọc đó không còn nghĩa.
  const nhom = cacNhom.includes(nhomChon) ? nhomChon : "", trongNhom = nhom ? tatCa.filter((b) => b.o.nhom === nhom) : tatCa;
  const la = (b: BanGhi, l: LocBang) => (!l.tt || tinhTrang(b) === l.tt) && (!l.loc || LOC[l.loc].la(b, so, dungBoi));
  const ds = useMemo(() => {
    const x = tatCa.filter((b) => la(b, loc) && (!nhom || b.o.nhom === nhom)), c = COT[loai].find((c) => c.k === xep.k), chieu = xep.xuoi ? 1 : -1;
    if (!c?.gia) return xep.xuoi ? x : x.reverse();
    const gia = new Map(x.map((b) => [b.id, c.gia!(b, { so, dungBoi })]));
    return x.sort((a, b) => { const p = gia.get(a.id), q = gia.get(b.id); if (p === undefined || q === undefined) return Number(p === undefined) - Number(q === undefined); return chieu * (typeof p === "number" && typeof q === "number" ? p - q : soChu(String(p), String(q))); });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [tatCa, loc, nhom, xep, dungBoi]);
  const chonDuoc = ds.filter((b) => co.has(b.id)).map((b) => b.id);
  const doiXep = (k: string) => { const x = { k, xuoi: xep.k === k ? !xep.xuoi : true }; setXep(x); nhoMay.ghi("xep_" + loai, x); };
  const doiLoc = (l: LocBang) => { setLoc(l); setCo(new Set()); };
  const dem = (l: LocBang) => trongNhom.filter((b) => la(b, l)).length;
  const nut = (l: LocBang, ten: string) => { const n = dem(l), bat = loc.tt === l.tt && loc.loc === l.loc; return (n > 0 || bat) && <button key={ten} className="nho" aria-pressed={bat} onClick={() => doiLoc(bat ? {} : l)}>{ten} <span className="so nhat">{n}</span></button>; };
  const them = LOC_THEM[loai].map((k) => [k, dem({ loc: k })] as const).filter(([k, n]) => n || loc.loc === k);
  const Ten = loai === "may" || loai === "ip" ? "h2" : "h1";
  return <section className="ds" ref={r}>
    <Ten className="dau">{TEN_TRANG[loai]}</Ten>
    {tatCa.length > 0 && <div className="loc">
      {chonDuoc.length ? <><b role="status">Đã chọn {chonDuoc.length} {TEN_LOAI[loai]}</b><button className="nho" onClick={() => suaNhieu(chonDuoc)}>Đổi thông tin</button><button className="nho nguy" onClick={() => xoa(chonDuoc)}>Xoá</button><button className="nho tran" onClick={() => setCo(new Set())}>Bỏ chọn</button></>
        : <><button className="nho" aria-pressed={!loc.tt && !loc.loc && !nhom} onClick={() => { doiLoc({}); setNhom(""); }}>Tất cả <span className="so nhat">{tatCa.length}</span></button>
          {LOC_CHIP[loai].map((k) => nut({ loc: k }, LOC[k].ten))}
          {(loai === "tk" || loai === "mail") && Object.entries(TRANG_THAI).filter(([k]) => loai === "tk" || k !== "dang_dung").map(([k, x]) => nut({ tt: k }, x))}
          {them.length > 0 && <select aria-label="Lọc hồ sơ thiếu thông tin" className={loc.loc && LOC_THEM[loai].includes(loc.loc) ? "bat" : ""} value={LOC_THEM[loai].includes(loc.loc ?? "") ? loc.loc : ""} onChange={(e) => doiLoc(e.target.value ? { loc: e.target.value } : {})}><option value="">Thiếu thông tin</option>{them.map(([k, n]) => <option key={k} value={k}>{LOC[k].ten} ({n})</option>)}</select>}
          {cacNhom.length > 0 && <select aria-label="Lọc theo nhóm" className={nhom ? "bat" : ""} value={nhom} onChange={(e) => { setNhom(e.target.value); setCo(new Set()); }}><option value="">Mọi nhóm</option>{cacNhom.map((n) => <option key={n}>{n}</option>)}</select>}</>}
    </div>}
    {ds.length > 0 ? <Bang loai={loai} ds={ds} xep={xep} doiXep={doiXep} nhieu={{ co, doi: (ids, bat) => setCo((c) => { const m = new Set(c); for (const i of ids) if (bat) m.add(i); else m.delete(i); return m; }) }} />
      : tatCa.length ? <div className="moi"><p>Không có {TEN_LOAI[loai]} nào khớp bộ lọc.</p><button onClick={() => { doiLoc({}); setNhom(""); }}>Bỏ lọc</button></div>
      : <div className="moi"><p>{TRONG[loai]}</p><div className="hang"><button onClick={() => nhap(loai)}>Nhập danh sách {TEN_LOAI[loai]}</button><button onClick={() => sua(loai)}>Thêm {TEN_LOAI[loai]}</button></div></div>}
  </section>;
}

export function KetQuaTim({ tim }: { tim: string }) {
  const { so } = dung();
  const muc = useMemo(() => [...so.values()].filter((b) => !b.xoa && (CAC_LOAI as string[]).includes(b.loai)).sort(theoTen).map((b) => ({ b, c: chuTim(so, b) })), [so]);
  const sach = tim.trim().replace(/^@/, ""), tu = boDau(sach).split(/\s+/).filter(Boolean);
  // Trúng ngay ở tên đứng trước, rồi tới ô khác của hồ sơ, sau cùng là hồ sơ nối với nó.
  const ds = muc.map(({ b, c }) => ({ b, bac: tu.every((t) => c.ten.includes(t)) ? 0 : tu.every((t) => (c.ten + c.rieng).includes(t)) ? 1 : tu.every((t) => (c.ten + "\n" + c.rieng + "\n" + c.lan).includes(t)) ? 2 : 3 })).filter((x) => x.bac < 3).sort((x, y) => x.bac - y.bac);
  if (!ds.length) return <div className="moi"><h1>Không thấy “{tim.trim()}”</h1><p className="nhat">Thử tên kênh, mail, số điện thoại, mã máy, tên IP hoặc một chữ trong ghi chú.</p></div>;
  const nhom = CAC_LOAI.map((l) => ({ l, x: ds.filter((d) => d.b.loai === l) })).filter((n) => n.x.length).sort((a, b) => a.x[0].bac - b.x[0].bac);
  return <><h1 className="an" role="status">Tìm thấy {ds.length} hồ sơ</h1>{nhom.map(({ l, x }) => <section key={l} className="ds tim"><h2 className="dau">{TEN_TRANG[l]} <span className="nhat so">{x.length}</span></h2><Bang loai={l} ds={x.map((d) => d.b)} tim={sach} tu={tu} /></section>)}</>;
}
