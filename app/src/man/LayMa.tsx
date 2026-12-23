import { useEffect, useRef, useState } from "react";
import { lenh, type UngVien } from "../lenh";
import { chuLoi, dung, theoTen } from "../chung";
import { boDau, laHotmail, tenCua } from "../loai";
import { Ma2fa } from "./HoSo";

type Cho = { id: string; tu: number; xong?: UngVien[]; loi?: string };
export function LayMa({ batDau, hien }: { batDau: { id: string; lan: number } | null; hien: boolean }) {
  const { so, dungBoi, lam, di, nap, bao } = dung();
  // Luôn chạy cả khi đang xem trang khác, để việc chờ mã không bị huỷ giữa chừng.
  const dangHien = useRef(hien); dangHien.current = hien;
  const nhac = (chu: string) => { if (!dangHien.current) bao(chu, { ten: "Mở Lấy mã", lam: () => di("otp") }); };
  const [cho, setCho] = useState<Cho | null>(null), [giay, setGiay] = useState(300), [dangNoi, setDangNoi] = useState(false), [locMail, setLocMail] = useState(""), [loc2, setLoc2] = useState("");
  const luot = useRef(0);
  const ds = [...so.values()].filter((b) => !b.xoa).sort(theoTen);
  const mail = ds.filter((b) => b.loai === "mail" && b.ket_noi), co2fa = ds.filter((b) => b.co.includes("khoa_2fa"));
  const coApp = !!so.get("cai_dat:chung")?.o.ms_client_id;
  const khop = (chu: string, tim: string) => boDau(tim).split(/\s+/).every((t) => boDau(chu).includes(t));
  const kenhCua = (id: string) => dungBoi(id).map(tenCua).join(", ");
  async function batCho(id: string) {
    const l = ++luot.current; setGiay(300); setCho({ id, tu: Date.now() });
    try { const x = await lenh.choMa(id); if (l === luot.current) { setCho((c) => c && { ...c, xong: x }); nhac(x.length ? `Đã có mã cho ${tenCua(so.get(id))}` : `Hết giờ, chưa thấy mã cho ${tenCua(so.get(id))}`); } } catch (e) { if (l === luot.current) { setCho((c) => c && { ...c, loi: chuLoi(e) }); nhac("Chưa lấy được mã. " + chuLoi(e)); } }
  }
  const thoi = () => { luot.current++; setCho(null); void lenh.dungCho(); };
  useEffect(() => { if (batDau) void batCho(batDau.id); }, [batDau]);
  useEffect(() => () => { luot.current++; void lenh.dungCho().catch(() => {}); }, []);
  const dangCho = !!cho && !cho.xong && !cho.loi;
  useEffect(() => { if (!dangCho || !cho) return; const f = () => setGiay(Math.max(0, 300 - Math.floor((Date.now() - cho.tu) / 1000))); const t = setInterval(f, 1000); return () => clearInterval(t); }, [dangCho, cho]);
  const ket = async () => { setDangNoi(true); await lam(async () => { await lenh.noiHotmail(); await nap(); }, "Đã kết nối Hotmail"); setDangNoi(false); };
  const chep = (m: string) => void lam(() => lenh.chep(m, true), "Đã chép mã, tự xoá sau 30 giây");
  const chac = cho?.xong?.[0]?.chac ? cho.xong[0] : null;
  const oLoc = (v: string, dat: (s: string) => void, ten: string) => <input type="search" className="o-loc" aria-label={ten} placeholder={ten} value={v} onChange={(e) => dat(e.target.value)} autoComplete="off" spellCheck={false} />;

  const phanMail = <section key="mail" className="khoi"><div className="khoi-dau"><h2>Mã gửi về Hotmail</h2>{mail.length > 8 && oLoc(locMail, setLocMail, "Lọc theo mail hoặc kênh")}{coApp && mail.length > 0 && <button className="nho" disabled={dangNoi} onClick={ket}>{dangNoi ? "Đang chờ đăng nhập trên trình duyệt…" : "Kết nối thêm"}</button>}</div>
    {mail.length > 0 ? <ul className="ds-dong">{mail.filter((b) => khop(tenCua(b) + " " + kenhCua(b.id), locMail)).map((b) => <li key={b.id}><span className="hai-dong"><b className="cat">{tenCua(b)}</b><span className="cat nhat">{kenhCua(b.id) || "Chưa kênh nào dùng"}</span></span><button aria-label={`Chờ mã ở ${tenCua(b)}`} disabled={dangCho && cho?.id === b.id} onClick={() => batCho(b.id)}>Chờ mã</button></li>)}</ul>
      : coApp ? <><p>Chưa Hotmail nào được kết nối{ds.some((b) => b.loai === "mail" && laHotmail(b.o.dia_chi)) ? ", dù trong sổ đã có" : ""}. Bấm kết nối rồi đăng nhập trên trang Microsoft; app chỉ xin quyền đọc thư.</p><div><button className="chinh" disabled={dangNoi} onClick={ket}>{dangNoi ? "Đang chờ đăng nhập trên trình duyệt…" : "Kết nối Hotmail"}</button></div></>
      : <><p>Cần làm một lần: nhập mã ứng dụng Microsoft để app được phép đọc thư.</p><div><button onClick={() => di("cai_dat")}>Mở Cài đặt</button></div></>}</section>;
  const phan2fa = <section key="2fa" className="khoi"><div className="khoi-dau"><h2>Mã 2FA</h2>{co2fa.length > 8 && oLoc(loc2, setLoc2, "Lọc theo tên")}</div>
    {co2fa.length ? <dl className="o">{co2fa.filter((b) => khop(tenCua(b) + " " + (b.o.username ?? ""), loc2)).map((b) => <Ma2fa key={b.id} b={b} ten={tenCua(b)} />)}</dl> : <p className="nhat">Chưa hồ sơ nào có khoá 2FA. Mở Sửa ở kênh hoặc mail rồi dán khoá vào ô Khoá 2FA.</p>}</section>;
  return <div className="hep-cot"><h1 className="dau">Lấy mã</h1>
    {cho && <div className="ma-to" role="status">
      <span>{tenCua(so.get(cho.id))}</span>
      {dangCho && <><h2>Đang chờ mã</h2><p>Bấm gửi mã trên TikTok đi. App xem cả Hộp thư đến và Thư rác, còn <span className="so" aria-hidden="true">{Math.floor(giay / 60)}:{String(giay % 60).padStart(2, "0")}</span>.</p><button onClick={thoi}>Dừng</button></>}
      {cho.loi && <><h2 className="do">Chưa lấy được mã</h2><p>{cho.loi}</p><div className="hang"><button onClick={() => batCho(cho.id)}>Thử lại</button>{coApp && <button onClick={ket} disabled={dangNoi}>Kết nối lại mail</button>}<button onClick={thoi}>Đóng</button></div></>}
      {cho.xong && !cho.xong.length && <><h2>Hết giờ, chưa thấy mã</h2><p>Kiểm lại TikTok có gửi đúng về mail này không.</p><div className="hang"><button onClick={() => batCho(cho.id)}>Chờ tiếp</button><button onClick={thoi}>Đóng</button></div></>}
      {chac && <><strong>{chac.ma}</strong><p className="nhat">{chac.nguoi_gui}, lúc {new Date(chac.luc).toLocaleTimeString("vi-VN")}</p><div className="hang"><button className="chinh" onClick={() => chep(chac.ma)}>Chép mã</button><button onClick={() => batCho(cho.id)}>Chờ mã khác</button><button onClick={thoi}>Đóng</button></div></>}
      {!chac && !!cho.xong?.length && <><h2>Có vài số giống mã, hãy chọn</h2><ul className="ds-dong">{cho.xong.map((u, i) => <li key={i}><span><mark className="so"><b>{u.ma}</b></mark> {u.tieu_de || "(không tiêu đề)"} <span className="nhat">từ {u.nguoi_gui}</span></span><button className="nho" aria-label={`Chép ${u.ma}`} onClick={() => chep(u.ma)}>Chép</button></li>)}</ul><div className="hang"><button onClick={() => batCho(cho.id)}>Chờ tiếp</button><button onClick={thoi}>Đóng</button></div></>}
    </div>}
    {/* Phần đang dùng được đứng trước. */}
    {hien && (!mail.length && co2fa.length ? [phan2fa, phanMail] : [phanMail, phan2fa])}
  </div>;
}
