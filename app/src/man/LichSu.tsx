import { useEffect, useRef, useState } from "react";
import { lenh, type DongLichSu, type Loai } from "../lenh";
import { dung, thuong } from "../chung";
import { CAC_LOAI, gioVN, ngayVN, tenCua, tenO, TEN_LOAI, tienVN, TRANG_THAI } from "../loai";

const khacO = (ds: DongLichSu[]) => [...new Set(ds.map((x) => x.o))];
/** Danh sách thay đổi, mới nhất trước, gom theo ngày và theo lần sửa. `rieng` = trong một hồ sơ, khỏi nhắc tên. */
export function CacThayDoi({ ds, rieng }: { ds: DongLichSu[]; rieng?: boolean }) {
  const { so, lam, nap, chon } = dung();
  const [ro, setRo] = useState<Record<string, string>>({});
  const chu = (d: DongLichSu) => d.gia_tri === null ? (d.bi_mat ? ro[d.hlc] ?? "••••••••" : "(để trống)")
    : so.has(d.gia_tri) ? tenCua(so.get(d.gia_tri)) : d.o === "trang_thai" ? TRANG_THAI[d.gia_tri] ?? d.gia_tri : d.o.startsWith("ngay_") || d.o === "het_han" ? ngayVN(d.gia_tri) : d.o === "gia" ? tienVN(d.gia_tri) : d.gia_tri;
  const may = (d: DongLichSu) => so.get("thiet_bi:" + d.may)?.o.ten ?? "máy khác";
  // Giá trị ngay trước đó, nếu nằm trong phần lịch sử đã tải.
  const truoc = new Map<string, DongLichSu>(), sau = new Map<string, DongLichSu>();
  for (const d of ds) { const k = d.id + d.o, s = sau.get(k); if (s) truoc.set(s.hlc, d); sau.set(k, d); }
  // Các ô cùng hồ sơ, cùng máy, lưu trong vài giây gom thành một lần sửa.
  const cum: DongLichSu[][] = [];
  for (const d of ds) { const c = cum.at(-1), x = c?.at(-1); if (x && x.id === d.id && x.may === d.may && x.o !== "xoa" && d.o !== "xoa" && x.luc - d.luc < 3000) c!.push(d); else cum.push([d]); }
  const ngay: [string, DongLichSu[][]][] = [];
  for (const c of cum) { const n = new Date(c[0].luc).toLocaleDateString("vi-VN", { weekday: "long", day: "numeric", month: "numeric", year: "numeric" }); if (ngay.at(-1)?.[0] === n) ngay.at(-1)![1].push(c); else ngay.push([n, [c]]); }
  const dangLa = (d: DongLichSu) => !d.bi_mat && (so.get(d.id)?.o[d.o] ?? null) === d.gia_tri;
  if (!ds.length) return <p className="nhat">Chưa có thay đổi nào.</p>;
  return <>{ngay.map(([n, cs]) => <section key={n} className="ngay"><h3>{n}</h3>{cs.map((dong) => {
    const d = dong[0], b = so.get(d.id), l = d.id.split(":")[0] as Loai;
    const dau = <><span className="nhat so">{new Date(d.luc).toLocaleTimeString("vi-VN", { hour: "2-digit", minute: "2-digit" })} </span>{!rieng && <><b>{tenCua(b)}</b>: </>}</>;
    if (d.o === "xoa") return <div key={d.hlc} className="mot">{dau}{d.gia_tri ? "đã xoá" : "đã khôi phục"} <span className="nhat">trên {may(d)}</span></div>;
    return <details key={d.hlc}><summary>{dau}{khacO(dong).length > 3 ? `ghi ${khacO(dong).length} ô` : khacO(dong).map((o) => thuong(tenO(l, o))).join(", ")} <span className="nhat">trên {may(d)}</span></summary>
      {!rieng && b && !b.xoa && <button className="chu" onClick={() => chon(b.id)}>Mở hồ sơ</button>}
      {dong.map((x) => { const t = truoc.get(x.hlc); return <div key={x.hlc} className="chi-tiet"><span className="nhat">{tenO(l, x.o)}</span><span className={x.bi_mat && ro[x.hlc] !== undefined ? "kin" : ""}>{chu(x)}{t && !t.bi_mat && !x.bi_mat && <span className="nhat">, trước đó là {chu(t)}</span>}</span><span className="hang">
        {x.bi_mat && ro[x.hlc] === undefined && <button className="nho tran" aria-label={`Xem ${thuong(tenO(l, x.o))} lúc đó`} onClick={() => lam(async () => { const v = await lenh.xemCu(x.hlc); setRo((r) => ({ ...r, [x.hlc]: v ?? "" })); })}>Xem</button>}
        {!dangLa(x) && b && !b.xoa && <button className="nho tran" aria-label={`Dùng lại ${thuong(tenO(l, x.o))} này`} onClick={() => lam(async () => { await lenh.traLai(x.hlc); await nap(); }, "Đã trả lại giá trị cũ")}>Dùng lại</button>}</span></div>; })}</details>;
  })}</section>)}</>;
}

export function LichSu() {
  const { so, lam, nap, chon } = dung();
  const [muc, setMuc] = useState<"doi" | "xoa">("doi"), [ds, setDs] = useState<DongLichSu[] | null>(null), [het, setHet] = useState(false);
  const cuoi = useRef<string | undefined>(undefined); cuoi.current = ds?.at(-1)?.hlc;
  useEffect(() => { let s = true; void (async () => {
    // Tải lại tới đúng chỗ đang xem: thay đổi cũ vừa đồng bộ về có thể nằm giữa các trang đã tải.
    const toi = cuoi.current; let ra: DongLichSu[] = [], x: DongLichSu[];
    do { x = await lenh.lichSu(null, ra.at(-1)?.hlc ?? null); ra = [...ra, ...x]; } while (s && x.length >= 100 && toi && ra.at(-1)!.hlc > toi);
    if (s) { setDs(ra); setHet(x.length < 100); }
  })().catch(() => {}); return () => { s = false; }; }, [so]);
  const daXoa = [...so.values()].filter((b) => b.xoa && (CAC_LOAI as string[]).includes(b.loai)).sort((a, b) => b.sua_luc - a.sua_luc);
  return <div className="hep-cot"><h1 className="dau">Lịch sử</h1>
    <div className="loc"><button className="nho" aria-pressed={muc === "doi"} onClick={() => setMuc("doi")}>Thay đổi</button><button className="nho" aria-pressed={muc === "xoa"} onClick={() => setMuc("xoa")}>Hồ sơ đã xoá <span className="so nhat">{daXoa.length}</span></button></div>
    {muc === "xoa" ? daXoa.length ? <ul className="ds-dong">{daXoa.map((b) => <li key={b.id}><span className="cat"><b>{tenCua(b)}</b> <span className="nhat">{TEN_LOAI[b.loai as Loai]}, xoá lúc {gioVN(b.sua_luc)}</span></span><button className="nho" aria-label={`Khôi phục ${tenCua(b)}`} onClick={() => lam(async () => { await lenh.datXoa([b.id], false); await nap(); chon(b.id); }, `Đã khôi phục ${tenCua(b)}`)}>Khôi phục</button></li>)}</ul> : <p className="nhat">Chưa xoá hồ sơ nào.</p>
      : ds && <><CacThayDoi ds={ds} />{!het && <button onClick={() => lam(async () => { const h = ds.at(-1)!.hlc, x = await lenh.lichSu(null, h); if (cuoi.current !== h) return; setDs([...ds, ...x]); setHet(x.length < 100); })}>Xem cũ hơn</button>}</>}
  </div>;
}
