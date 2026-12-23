import { useEffect, useRef, useState } from "react";
import { lenh, type UngVien } from "../lenh";
import { chuLoi, dung, theoTen } from "../chung";
import { kenhDung, laHotmail, tenCua } from "../loai";
import { Ma2fa } from "./HoSo";

type Cho = { id: string; tu: number; xong?: UngVien[]; loi?: string };
export function LayMa({ batDau }: { batDau: { id: string; lan: number } | null }) {
  const { so, lam, bao, di, nap } = dung();
  const [cho, setCho] = useState<Cho | null>(null), [giay, setGiay] = useState(0), [dangNoi, setDangNoi] = useState(false);
  const luot = useRef(0);
  const ds = [...so.values()].filter((b) => !b.xoa).sort(theoTen(tenCua));
  const mail = ds.filter((b) => b.loai === "mail" && b.ket_noi), co2fa = ds.filter((b) => b.co.includes("khoa_2fa"));
  const coApp = !!so.get("cai_dat:chung")?.o.ms_client_id;
  async function batCho(id: string) {
    const l = ++luot.current; setCho({ id, tu: Date.now() });
    try { const x = await lenh.choMa(id); if (l === luot.current) setCho((c) => c && { ...c, xong: x }); } catch (e) { if (l === luot.current) setCho((c) => c && { ...c, loi: chuLoi(e) }); }
  }
  const dung_ = () => { luot.current++; setCho(null); void lenh.dungCho(); };
  useEffect(() => { if (batDau) void batCho(batDau.id); }, [batDau]);
  useEffect(() => () => { luot.current++; void lenh.dungCho().catch(() => {}); }, []);
  const dangCho = cho && !cho.xong && !cho.loi;
  useEffect(() => { if (!dangCho) return; const f = () => setGiay(Math.max(0, 300 - Math.floor((Date.now() - cho.tu) / 1000))); f(); const t = setInterval(f, 1000); return () => clearInterval(t); }, [dangCho, cho?.tu]);
  const ket = async () => { setDangNoi(true); await lam(async () => { await lenh.noiHotmail(); await nap(); }, "Đã kết nối Hotmail"); setDangNoi(false); };
  const chep = (m: string) => void lam(() => lenh.chep(m, true), "Đã chép mã, tự xoá sau 30 giây");
  const chac = cho?.xong?.[0]?.chac ? cho.xong[0] : null;
  return <>
    <div className="dau"><h1>Lấy mã</h1>{coApp && <button disabled={dangNoi} onClick={ket}>{dangNoi ? "Đang chờ đăng nhập trên trình duyệt…" : "Kết nối thêm Hotmail"}</button>}</div>
    {cho && <div className="ma-to" role="status">
      <span>{tenCua(so.get(cho.id))}</span>
      {dangCho && <><h2>Đang chờ mã</h2><p>Bấm gửi mã trên TikTok đi. App xem cả Hộp thư đến và Thư rác, còn <span className="so" aria-hidden="true">{Math.floor(giay / 60)}:{String(giay % 60).padStart(2, "0")}</span>.</p><button onClick={dung_}>Dừng</button></>}
      {cho.loi && <><h2 className="do">Chưa lấy được mã</h2><p>{cho.loi}</p><div className="hang"><button onClick={() => batCho(cho.id)}>Thử lại</button>{coApp && <button onClick={ket} disabled={dangNoi}>Kết nối lại mail</button>}<button onClick={dung_}>Đóng</button></div></>}
      {cho.xong && !cho.xong.length && <><h2>Hết giờ, chưa thấy mã</h2><p>Kiểm lại TikTok có gửi đúng về mail này không.</p><div className="hang"><button onClick={() => batCho(cho.id)}>Chờ tiếp</button><button onClick={dung_}>Đóng</button></div></>}
      {chac && <><strong>{chac.ma}</strong><p className="nhat">{chac.nguoi_gui}, lúc {new Date(chac.luc).toLocaleTimeString("vi-VN")}</p><div className="hang"><button className="chinh" onClick={() => chep(chac.ma)}>Chép mã</button><button onClick={() => batCho(cho.id)}>Chờ mã khác</button><button onClick={dung_}>Đóng</button></div></>}
      {!chac && !!cho.xong?.length && <><h2>Có vài số giống mã, hãy chọn</h2><ul style={{ display: "grid", gap: 8 }}>{cho.xong.map((u, i) => <li key={i} className="hang"><mark className="so"><b>{u.ma}</b></mark><span>{u.tieu_de || "(không tiêu đề)"} <span className="nhat">từ {u.nguoi_gui}</span></span><button className="nho" onClick={() => chep(u.ma)}>Chép</button></li>)}</ul><div className="hang"><button onClick={() => batCho(cho.id)}>Chờ tiếp</button><button onClick={dung_}>Đóng</button></div></>}
    </div>}
    <section className="muc"><h2>Mã gửi về Hotmail</h2>
      {mail.length > 0 ? <ul className="viec-can">{mail.map((b) => <li key={b.id} style={{ gridTemplateColumns: "minmax(0,1fr) auto" }}><span className="cat"><span className="cat">{tenCua(b)}</span><br /><span className="nhat">{kenhDung(so, b.id).map(tenCua).join(", ") || "Chưa kênh nào dùng"}</span></span><button aria-label={`Chờ mã ở ${tenCua(b)}`} disabled={!!dangCho && cho.id === b.id} onClick={() => batCho(b.id)}>Chờ mã</button></li>)}</ul>
        : coApp ? <><p>Chưa Hotmail nào được kết nối{ds.some((b) => b.loai === "mail" && laHotmail(b.o.dia_chi)) ? ", dù trong sổ đã có" : ""}. Bấm kết nối rồi đăng nhập trên trang Microsoft; app chỉ xin quyền đọc thư.</p><div><button className="chinh" disabled={dangNoi} onClick={ket}>Kết nối Hotmail</button></div></>
        : <><p>Cần làm một lần: nhập mã ứng dụng Microsoft để app được phép đọc thư.</p><div><button className="chinh" onClick={() => di("cai_dat")}>Mở Cài đặt</button></div></>}</section>
    <section className="muc"><h2>Mã 2FA</h2>{co2fa.length ? <dl className="o">{co2fa.map((b) => <Ma2fa key={b.id} b={b} ten={tenCua(b)} />)}</dl> : <p className="nhat">Chưa hồ sơ nào có khoá 2FA. Mở Sửa ở kênh hoặc mail rồi dán khoá vào ô Khoá 2FA. <button className="chu" onClick={() => { di("tk"); bao("Chọn một kênh rồi bấm Sửa"); }}>Đến danh sách kênh</button></p>}</section>
  </>;
}
