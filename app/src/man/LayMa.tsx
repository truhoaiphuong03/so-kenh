import { useEffect, useRef, useState } from "react";
import { lenh, type MaMoi, type UngVien } from "../lenh";
import { chuLoi, dung, theoTen } from "../chung";
import { boDau, conDung, laHotmail, nhanDuocMa, tenCua, tenMailTam } from "../loai";
import { Ma2fa } from "./HoSo";

type Cho = { id: string; kp?: boolean; tu: number; xong?: UngVien[]; loi?: string };
export function LayMa({ batDau, hien }: { batDau: { id: string; lan: number; kp?: boolean } | null; hien: boolean }) {
  const { so, dungBoi, lam, di, nap, bao, tt, canhMa } = dung();
  // Luôn chạy cả khi đang xem trang khác, để việc chờ mã không bị huỷ giữa chừng.
  const dangHien = useRef(hien); dangHien.current = hien;
  const nhac = (chu: string) => { if (!dangHien.current) bao(chu, { ten: "Mở Lấy mã", lam: () => di("otp") }); };
  const [cho, setCho] = useState<Cho | null>(null), [giay, setGiay] = useState(300), [dangNoi, setDangNoi] = useState(false), [locMail, setLocMail] = useState(""), [loc2, setLoc2] = useState("");
  const luot = useRef(0);
  const ds = [...so.values()].filter((b) => !b.xoa).sort(theoTen);
  const mail = ds.filter((b) => b.loai === "mail" && b.ket_noi && !b.gmail), gmail = ds.filter((b) => b.loai === "mail" && b.ket_noi && b.gmail), co2fa = ds.filter((b) => b.co.includes("khoa_2fa"));
  const coApp = !!so.get("cai_dat:chung")?.o.ms_client_id;
  const khop = (chu: string, tim: string) => boDau(tim).split(/\s+/).every((t) => boDau(chu).includes(t));
  const kenhCua = (id: string) => dungBoi(id).map(tenCua).join(", ");
  async function batCho(id: string, khac = false, kp = false) {
    const l = ++luot.current; setGiay(300); setCho({ id, kp, tu: Date.now() });
    try { const x = await lenh.choMa(id, khac, kp); if (l === luot.current) { setCho((c) => c && { ...c, xong: x }); nhac(x.length ? `Đã có mã cho ${tenCua(so.get(id))}` : `Hết giờ, chưa thấy mã cho ${tenCua(so.get(id))}`); } } catch (e) { if (l === luot.current) { setCho((c) => c && { ...c, loi: chuLoi(e) }); nhac("Chưa lấy được mã. " + chuLoi(e)); } }
  }
  const thoi = () => { luot.current++; setCho(null); void lenh.dungCho(); };
  useEffect(() => { if (batDau) void batCho(batDau.id, false, batDau.kp); }, [batDau]);
  useEffect(() => () => { luot.current++; void lenh.dungCho().catch(() => {}); }, []);
  const dangCho = !!cho && !cho.xong && !cho.loi;
  useEffect(() => { if (!dangCho || !cho) return; const f = () => setGiay(Math.max(0, 300 - Math.floor((Date.now() - cho.tu) / 1000))); const t = setInterval(f, 1000); return () => clearInterval(t); }, [dangCho, cho]);
  const ket = async () => { setDangNoi(true); await lam(async () => { await lenh.noiHotmail(); await nap(); }, "Đã kết nối Hotmail"); setDangNoi(false); };
  const ketGmail = async () => { setDangNoi(true); await lam(async () => { const id = await lenh.noiGmail(); await nap(); bao(`Đã kết nối, app đang canh mã${so.get(id) ? ` ở ${tenCua(so.get(id))}` : ""}`); }); setDangNoi(false); };
  // Mã TikTok chỉ dùng được vài phút: vẽ lại đều để mã cũ mờ đi.
  const [bayGio, setBayGio] = useState(Date.now);
  useEffect(() => { if (!hien) return; setBayGio(Date.now()); const t = setInterval(() => setBayGio(Date.now()), 20_000); return () => clearInterval(t); }, [hien, canhMa.ds]);
  const cu = (m: MaMoi) => bayGio - Date.parse(m.luc) > 10 * 60_000;
  const cuaAi = (m: MaMoi) => { const b = m.mail ? so.get(m.mail) : undefined; return { mail: b ? tenCua(b) : m.dia_chi, kenh: b ? kenhCua(b.id) : "Mail này chưa có trong sổ" }; };
  const gio = (m: MaMoi) => new Date(m.luc).toLocaleTimeString("vi-VN", { hour: "2-digit", minute: "2-digit" });
  const hotmail = ds.filter((b) => b.loai === "mail" && conDung(b) && laHotmail(b.o.dia_chi)), chuaNhan = hotmail.filter((b) => !nhanDuocMa(so, b)).length;
  const choTam = !!cho && (!!cho.kp || !!tenMailTam(so.get(cho.id)?.o.dia_chi));
  const chep = (m: string) => void lam(() => lenh.chep(m, true), "Đã chép mã, tự xoá sau 30 giây");
  const chac = cho?.xong?.[0]?.chac ? cho.xong[0] : null;
  const oLoc = (v: string, dat: (s: string) => void, ten: string) => <input type="search" className="o-loc" aria-label={ten} placeholder={ten} value={v} onChange={(e) => dat(e.target.value)} autoComplete="off" spellCheck={false} />;

  const dau = canhMa.ds[0] && !cu(canhMa.ds[0]) ? canhMa.ds[0] : null, conLai = dau ? canhMa.ds.slice(1) : canhMa.ds;
  const phanMoi = <section key="moi" className="khoi"><div className="khoi-dau"><h2>Mã mới</h2>{gmail.length > 0 && <button className="nho" disabled={dangNoi} onClick={ketGmail}>{dangNoi ? "Đang chờ đăng nhập trên trình duyệt…" : "Kết nối thêm Gmail"}</button>}</div>
    {dau && <div className="ma-to"><span><b>{cuaAi(dau).mail}</b>{cuaAi(dau).kenh && <span className="nhat"> {cuaAi(dau).kenh}</span>}</span><strong>{dau.ma}</strong><p className="nhat">{dau.chac ? "" : "Chưa chắc là mã, hãy so với thư. "}{dau.tieu_de || "Không tiêu đề"}, từ {dau.nguoi_gui}, lúc {gio(dau)}</p><button className="chinh" onClick={() => chep(dau.ma)}>Chép mã</button></div>}
    {conLai.length > 0 && <ul className="ds-dong">{conLai.map((m, i) => <li key={m.luc + m.ma + i}><span className="hai-dong"><span className="cat"><b className="so">{m.ma}</b> {cuaAi(m).mail}</span><span className="cat nhat">{gio(m)}{m.chac ? "" : ", chưa chắc là mã"}{cu(m) ? ", có thể đã hết hạn" : ""}{cuaAi(m).kenh && `, ${cuaAi(m).kenh}`}</span></span><button className="nho" aria-label={`Chép mã ${m.ma}`} onClick={() => chep(m.ma)}>Chép</button></li>)}</ul>}
    {gmail.length > 0 ? <>
      {!canhMa.ds.length && !canhMa.loi.length && <p>App đang canh. Mã gửi về là tự hiện ở đây, không cần bấm gì. App phải đang mở và chưa khoá sổ.</p>}
      <ul className="ds-dong">{gmail.map((b) => { const l = canhMa.loi.find((x) => x.id === b.id); return <li key={b.id}><span className="hai-dong"><b className="cat">{tenCua(b)}</b>{l ? <span className="do">{chuLoi(l.chu)}</span> : <span className="nhat">Đang canh</span>}</span><span className="hang">{l && <button className="nho" disabled={dangNoi} onClick={ketGmail}>Kết nối lại</button>}<button className="nho tran" aria-label={`Ngắt ${tenCua(b)}`} onClick={() => lam(async () => { await lenh.ngatMail(b.id); await nap(); }, `Đã ngắt ${tenCua(b)}`)}>Ngắt</button></span></li>; })}</ul>
      {chuaNhan > 0 && <p>{chuaNhan} trên {hotmail.length} Hotmail chưa thấy thư về. Vào từng Hotmail, mở Cài đặt, Thư, Chuyển tiếp, rồi điền Gmail ở trên. <button className="chu" onClick={() => di("mail", { loc: "ket_noi" })}>Xem mail nào</button></p>}
    </> : tt.google ? <><p>Kết nối một Gmail để mã tự hiện ở đây. Hotmail thì bật chuyển tiếp thư về Gmail đó. App chỉ đọc thư, không gửi và không xoá.</p><div><button className="chinh" disabled={dangNoi} onClick={ketGmail}>{dangNoi ? "Đang chờ đăng nhập trên trình duyệt…" : "Kết nối Gmail"}</button></div></>
      : <><p>Hãy nối Google Drive trước. Gmail dùng chung phần kết nối đó.</p><div><button onClick={() => di("cai_dat")}>Mở Cài đặt</button></div></>}</section>;
  const phanMail = <section key="mail" className="khoi"><div className="khoi-dau"><h2>Hotmail đọc thẳng</h2>{mail.length > 8 && oLoc(locMail, setLocMail, "Lọc theo mail hoặc kênh")}{coApp && mail.length > 0 && <button className="nho" disabled={dangNoi} onClick={ket}>{dangNoi ? "Đang chờ đăng nhập trên trình duyệt…" : "Kết nối thêm"}</button>}</div>
    {mail.length > 0 ? <ul className="ds-dong">{mail.filter((b) => khop(tenCua(b) + " " + kenhCua(b.id), locMail)).map((b) => <li key={b.id}><span className="hai-dong"><b className="cat">{tenCua(b)}</b><span className="cat nhat">{kenhCua(b.id) || "Chưa kênh nào dùng"}</span></span><button aria-label={`Chờ mã ở ${tenCua(b)}`} disabled={dangCho && cho?.id === b.id} onClick={() => batCho(b.id)}>Chờ mã</button></li>)}</ul>
      : <><p>Chưa Hotmail nào được kết nối{ds.some((b) => b.loai === "mail" && laHotmail(b.o.dia_chi)) ? ", dù trong sổ đã có" : ""}. Bấm kết nối rồi đăng nhập trên trang Microsoft; app chỉ xin quyền đọc thư.</p><div><button className="chinh" disabled={dangNoi} onClick={ket}>{dangNoi ? "Đang chờ đăng nhập trên trình duyệt…" : "Kết nối Hotmail"}</button></div></>}</section>;
  const phan2fa = <section key="2fa" className="khoi"><div className="khoi-dau"><h2>Mã 2FA</h2>{co2fa.length > 8 && oLoc(loc2, setLoc2, "Lọc theo tên")}</div>
    {co2fa.length ? <dl className="o">{co2fa.filter((b) => khop(tenCua(b) + " " + (b.o.username ?? ""), loc2)).map((b) => <Ma2fa key={b.id} b={b} ten={tenCua(b)} />)}</dl> : <p className="nhat">Chưa hồ sơ nào có khoá 2FA. Mở Sửa ở kênh hoặc mail rồi dán khoá vào ô Khoá 2FA.</p>}</section>;
  return <div className="hep-cot"><h1 className="dau">Lấy mã</h1>
    {cho && <div className="ma-to" role="status">
      <span>{cho.kp ? `Mail khôi phục ${so.get(cho.id)?.o.mail_khoi_phuc ?? ""}` : tenCua(so.get(cho.id))}</span>
      {dangCho && <><h2>Đang chờ mã</h2><p>{cho.kp ? "Trên trang Microsoft, chọn gửi mã về mail khôi phục." : "Bấm gửi mã trên TikTok đi."} {choTam ? "App đang mở trang fviainboxes ở một cửa sổ khác và tự điền tên mail. Cứ để cửa sổ đó mở, có mã là nó tự đóng. Còn" : "App xem cả Hộp thư đến và Thư rác, còn"} <span className="so" aria-hidden="true">{Math.floor(giay / 60)}:{String(giay % 60).padStart(2, "0")}</span>.</p><button onClick={thoi}>Dừng</button></>}
      {cho.loi && <><h2 className="do">Chưa lấy được mã</h2><p>{cho.loi}</p><div className="hang"><button onClick={() => batCho(cho.id, true, cho.kp)}>Thử lại</button>{coApp && !choTam && <button onClick={ket} disabled={dangNoi}>Kết nối lại mail</button>}<button onClick={thoi}>Đóng</button></div></>}
      {cho.xong && !cho.xong.length && <><h2>Hết giờ, chưa thấy mã</h2><p>{cho.kp ? "Hãy bấm gửi lại mã trên trang Microsoft rồi chờ tiếp." : "Kiểm lại TikTok có gửi đúng về mail này không."}</p><div className="hang"><button onClick={() => batCho(cho.id, true, cho.kp)}>Chờ tiếp</button><button onClick={thoi}>Đóng</button></div></>}
      {chac && <><strong>{chac.ma}</strong><p className="nhat">{chac.nguoi_gui}, lúc {new Date(chac.luc).toLocaleTimeString("vi-VN")}</p><div className="hang"><button className="chinh" onClick={() => chep(chac.ma)}>Chép mã</button><button onClick={() => batCho(cho.id, true, cho.kp)}>Chờ mã khác</button><button onClick={thoi}>Đóng</button></div></>}
      {!chac && !!cho.xong?.length && <><h2>Có vài số giống mã, hãy chọn</h2><ul className="ds-dong">{cho.xong.map((u, i) => <li key={i}><span><mark className="so"><b>{u.ma}</b></mark> {u.tieu_de || "(không tiêu đề)"} <span className="nhat">từ {u.nguoi_gui}</span></span><button className="nho" aria-label={`Chép ${u.ma}`} onClick={() => chep(u.ma)}>Chép</button></li>)}</ul><div className="hang"><button onClick={() => batCho(cho.id, true, cho.kp)}>Chờ tiếp</button><button onClick={thoi}>Đóng</button></div></>}
    </div>}
    {/* Phần đang dùng được đứng trước. */}
    {hien && [phanMoi, ...(coApp || mail.length ? [phanMail] : []), phan2fa]}
  </div>;
}
