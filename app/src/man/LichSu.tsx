import { useEffect, useState } from "react";
import { lenh, type DongLichSu, type Loai } from "../lenh";
import { dung } from "../chung";
import { ngayVN, tenCua, tenO, tienVN, TRANG_THAI } from "../loai";

type Cum = { dong: DongLichSu[] };
export function LichSu() {
  const { so, lam, nap, chon } = dung();
  const [ds, setDs] = useState<DongLichSu[] | null>(null), [het, setHet] = useState(false), [ro, setRo] = useState<Record<string, string>>({});
  useEffect(() => { let s = true; lenh.lichSu(null, null).then((x) => { if (s) { setDs(x); setHet(x.length < 100); setRo({}); } }, () => {}); return () => { s = false; }; }, [so]);
  if (!ds) return <h1>Lịch sử</h1>;
  const chu = (d: DongLichSu) => d.gia_tri === null ? (d.bi_mat ? ro[d.hlc] ?? "••••••••" : "(để trống)")
    : so.has(d.gia_tri) ? tenCua(so.get(d.gia_tri)) : d.o === "trang_thai" ? TRANG_THAI[d.gia_tri] ?? d.gia_tri : d.o.startsWith("ngay_") || d.o === "het_han" ? ngayVN(d.gia_tri) : d.o === "gia" ? tienVN(d.gia_tri) : d.gia_tri;
  const may = (d: DongLichSu) => so.get("thiet_bi:" + d.may)?.o.ten ?? "Máy khác";
  // Các ô cùng hồ sơ, cùng máy, lưu trong vài giây gom thành một lần sửa.
  const cum: Cum[] = [];
  for (const d of ds) { const c = cum.at(-1), x = c?.dong.at(-1); if (x && x.id === d.id && x.may === d.may && x.o !== "xoa" && d.o !== "xoa" && x.luc - d.luc < 3000) c!.dong.push(d); else cum.push({ dong: [d] }); }
  const ngay: [string, Cum[]][] = [];
  for (const c of cum) { const n = new Date(c.dong[0].luc).toLocaleDateString("vi-VN", { weekday: "long", day: "numeric", month: "numeric", year: "numeric" }); if (ngay.at(-1)?.[0] === n) ngay.at(-1)![1].push(c); else ngay.push([n, [c]]); }
  const tra = (d: DongLichSu) => lam(async () => { await lenh.traLai(d.hlc); await nap(); }, "Đã trả lại giá trị cũ");
  const dangLa = (d: DongLichSu) => !d.bi_mat && (so.get(d.id)?.o[d.o] ?? null) === d.gia_tri;
  return <><div className="dau"><h1>Lịch sử</h1></div>
    {!ds.length && <p className="nhat">Chưa có thay đổi nào.</p>}
    {ngay.map(([n, cs]) => <section key={n} className="ngay"><h3>{n}</h3>{cs.map(({ dong }) => {
      const d = dong[0], b = so.get(d.id), gio = new Date(d.luc).toLocaleTimeString("vi-VN", { hour: "2-digit", minute: "2-digit" });
      const dau = <><span className="nhat so">{gio} </span><b>{tenCua(b)}</b></>;
      if (d.o === "xoa") return <div key={d.hlc} className="mot hang"><span style={{ marginRight: "auto" }}>{dau}: {d.gia_tri ? "đã xoá" : "đã khôi phục"} <span className="nhat">trên {may(d)}</span></span>{d.gia_tri && b?.xoa && <button className="nho" onClick={() => lam(async () => { await lenh.datXoa(d.id, false); await nap(); chon(d.id); }, "Đã khôi phục hồ sơ")}>Khôi phục hồ sơ</button>}</div>;
      const l = d.id.split(":")[0] as Loai;
      return <details key={d.hlc}><summary>{dau}: {dong.length > 3 ? `ghi ${dong.length} ô` : dong.map((x) => ((s) => s.charAt(0).toLowerCase() + s.slice(1))(tenO(l, x.o))).join(", ")} <span className="nhat">trên {may(d)}</span></summary>
        {dong.map((x) => <div key={x.hlc} className="chi-tiet"><span className="nhat">{tenO(l, x.o)}</span><span className={x.bi_mat ? "kin" : "cat"}>{chu(x)}</span><span className="hang">
          {x.bi_mat && ro[x.hlc] === undefined && <button className="nho tran" onClick={() => lam(async () => { const v = await lenh.xemCu(x.hlc); setRo((r) => ({ ...r, [x.hlc]: v ?? "" })); })}>Xem</button>}
          {!dangLa(x) && !b?.xoa && <button className="nho tran" onClick={() => tra(x)}>Dùng lại</button>}</span></div>)}</details>;
    })}</section>)}
    {!het && <button onClick={() => lam(async () => { const x = await lenh.lichSu(null, ds.at(-1)!.hlc); setDs([...ds, ...x]); setHet(x.length < 100); })}>Xem cũ hơn</button>}
  </>;
}
