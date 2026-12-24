import { useEffect, useRef, useState, type ReactNode } from "react";
import { lenh, type BanGhi, type DongLichSu, type Loai } from "../lenh";
import { Anh, dung, thuong, TrangThaiChu, useChep } from "../chung";
import { Bieu } from "../bieu";
import { gioVN, hetHan, laHotmail, linkKenh, MAIL_TAM, ngayVN, nhanDuocMa, NHOM, noiToi, oCua, soGon, tenCua, tenMailTam, tenO, TEN_LOAI, tienVN, tinhTrang, TRANG_THAI } from "../loai";
import { CacThayDoi } from "./LichSu";

/** Những ô cần lúc đăng nhập, luôn đứng đầu; ô chính còn thiếu thì hiện "Chưa có". */
const DANG_NHAP: Record<Loai, { ten: string; o: string[]; can: string[] }> = {
  tk: { ten: "Đăng nhập", o: ["username", "mat_khau", "khoa_2fa", "sdt", "ma_khoi_phuc"], can: ["username", "mat_khau"] },
  mail: { ten: "Đăng nhập", o: ["dia_chi", "mat_khau", "khoa_2fa", "mail_khoi_phuc", "sdt", "ma_khoi_phuc"], can: ["mat_khau"] },
  may: { ten: "Máy", o: ["ma_may", "loai", "vi_tri"], can: ["ma_may"] },
  ip: { ten: "Kết nối", o: ["dia_chi", "tai_khoan", "mat_khau", "nha_cung_cap", "het_han"], can: ["dia_chi"] },
};

/** Bảng bên phải: xem hồ sơ, chép từng ô, thấy ngay nó nối với gì. */
export function HoSo({ b }: { b: BanGhi }) {
  const { so, chon, sua, xoa, lam, nap, choMa } = dung();
  const loai = b.loai as Loai, dn = DANG_NHAP[loai], link = linkKenh(b), h = useRef<HTMLHeadingElement>(null);
  const mail = loai === "tk" ? noiToi(so, b, "mail") : undefined, nhanMa = [b, mail].find((x) => x?.loai === "mail" && nhanDuocMa(so, x));
  const mailTam = tenMailTam((loai === "tk" ? mail : loai === "mail" ? b : undefined)?.o.dia_chi);
  // Màn hẹp thì bảng bị che đi: đưa con trỏ vào hồ sơ để bàn phím không bị lạc.
  useEffect(() => { const a = document.activeElement; if (!a || a === document.body || !a.checkVisibility()) h.current?.focus(); }, []);
  const conLai = NHOM[loai].map((n) => ({ ten: n.ten, o: n.o.filter((o) => o.kieu !== "noi" && !["ten", "trang_thai", ...dn.o].includes(o.k) && b.o[o.k]) })).filter((n) => n.o.length);
  return <aside className="ho-so" aria-label={`Hồ sơ ${tenCua(b)}`}>
    <header>
      <button className="vuong tran dong" aria-label="Đóng hồ sơ" title="Đóng (Esc)" onClick={() => chon(null)}><Bieu ten="dong" /></button>
      {loai === "tk" ? <div className="ten-kenh"><Anh src={b.anh} ten={tenCua(b)} co={52} /><h1 ref={h} tabIndex={-1}>{tenCua(b)}</h1></div> : <h1 ref={h} tabIndex={-1}>{tenCua(b)}</h1>}
      {(loai === "tk" || loai === "mail") && <div className="hang">
        <select className={"tt-chon " + tinhTrang(b)} aria-label="Trạng thái" value={tinhTrang(b)} onChange={(e) => { const v = e.target.value; void lam(async () => { await lenh.luu(b.id, loai, { trang_thai: v }); await nap(); }, `Đã đổi trạng thái thành ${thuong(TRANG_THAI[v])}`); }}>{Object.entries(TRANG_THAI).map(([k, x]) => <option key={k} value={k}>{x}</option>)}</select>
        {loai === "mail" && (laHotmail(b.o.dia_chi) || nhanMa) && <span className={"tt " + (nhanMa ? "noi" : "chua")}>{!nhanMa ? "Chưa nhận được mã" : b.ket_noi || mailTam ? "Nhận được mã" : `Nhận mã qua ${tenCua(so.get(b.nhan_qua!))}`}</span>}
      </div>}
      {loai === "ip" && b.o.het_han && <p>{hetHan(b.o.het_han)}</p>}
      <div className="nut">
        <button className="nho" onClick={() => sua(loai, b.id)}><Bieu ten="sua" co={16} />Sửa</button>
        {link && <button className="nho" onClick={() => lam(() => lenh.moLink(link))}><Bieu ten="ra" co={16} />Mở kênh</button>}
        <button className="nho nguy" onClick={() => xoa([b.id])}><Bieu ten="xoa" co={16} />Xoá</button>
      </div>
    </header>
    <div className="than">
      {b.trung.map((o) => <Trung key={o} b={b} o={o} />)}
      {loai === "tk" && b.o.username && <SoLieuKenh b={b} />}
      <section><h2>{dn.ten}</h2><dl className="o">
        {dn.o.map((k) => b.o[k] || b.co.includes(k) ? <DongO key={k} b={b} o={k} /> : dn.can.includes(k) && <Trong key={k} ten={tenO(loai, k)} />)}
        {loai === "tk" && (mail ? <><DongO b={mail} o="dia_chi" ten="Mail" />{mail.co.includes("mat_khau") ? <DongO b={mail} o="mat_khau" ten="Mật khẩu mail" /> : <Trong ten="Mật khẩu mail" />}{mail.co.includes("khoa_2fa") && <Ma2fa b={mail} ten="Mã 2FA mail" />}</> : <Trong ten="Mail" />)}
      </dl>{nhanMa && <button className="chinh cho-ma" onClick={() => choMa(nhanMa.id)}>{mailTam ? "Lấy mã fviainboxes" : `Chờ mã gửi về ${nhanMa === b ? "mail này" : "mail"}`}</button>}
        {loai === "mail" && tenMailTam(b.o.mail_khoi_phuc) && <><button className="cho-ma" aria-describedby="ma-ms-luu-y" onClick={() => choMa(b.id, true)}>Lấy mã Microsoft</button><p id="ma-ms-luu-y" className="nhat">Dùng khi đăng nhập hộp thư này mà Microsoft đòi mã gửi về mail khôi phục.</p></>}
        {mailTam && <div className="mail-tam"><button aria-describedby="mail-tam-luu-y" onClick={() => lam(async () => { await lenh.chep(mailTam); await lenh.moLink(MAIL_TAM.trang); }, "Đã chép tên mail. Dán vào ô Email trên trang vừa mở, rồi bấm Get Email.")}><Bieu ten="ra" co={16} />Mở hộp thư {MAIL_TAM.mien}</button>
          <p id="mail-tam-luu-y" className="nhat">Mail tạm này công khai: ai biết địa chỉ cũng đọc được mã. Nên đổi sang mail của bạn.</p></div>}</section>
      <section><h2>{loai === "tk" ? "Đang nối với" : "Kênh đang dùng"}</h2>{loai === "tk" ? <NoiKenh b={b} /> : <NoiNguoc b={b} />}</section>
      {conLai.map((n) => <section key={n.ten}><h2>{n.ten}</h2><dl className="o">{n.o.map((o) => <DongO key={o.k} b={b} o={o.k} />)}</dl></section>)}
      <LichSuRieng b={b} />
    </div>
  </aside>;
}
/** Số liệu công khai trên TikTok; chỉ lấy lại khi bấm. */
function SoLieuKenh({ b }: { b: BanGhi }) {
  const { lam, nap } = dung(), [dang, setDang] = useState(false), s = b.so_lieu;
  const lay = async () => { setDang(true); await lam(async () => { const k = await lenh.timKenh(b.o.username); await lenh.ganKenh(b.id, k, !b.o.ten && !b.o.id_kenh); await nap(); }, "Đã cập nhật số liệu kênh"); setDang(false); };
  return <section><h2>Trên TikTok</h2>
    {s && <dl className="so-lieu">{([["Người theo dõi", s.fl], ["Đang theo dõi", s.dang_fl], ["Lượt thích", s.tim]] as const).map(([ten, n]) => <div key={ten}><dt>{ten}</dt><dd title={n.toLocaleString("vi-VN")}>{soGon(n)}</dd></div>)}</dl>}
    <div className="hang"><button className="nho" disabled={dang} onClick={lay}>{dang ? "Đang lấy…" : s ? "Cập nhật số liệu" : "Lấy ảnh và số liệu"}</button>{s && <span className="nhat">Lấy lúc {gioVN(s.luc)}</span>}</div></section>;
}
const Trong = ({ ten }: { ten: string }) => <div><dt>{ten}</dt><dd><span className="trong-o">Chưa có</span></dd></div>;

function LichSuRieng({ b }: { b: BanGhi }) {
  const [mo, setMo] = useState(false), [ds, setDs] = useState<DongLichSu[] | null>(null);
  useEffect(() => { if (!mo) return; let s = true; lenh.lichSu(b.id, null).then((x) => { if (s) setDs(x); }, () => {}); return () => { s = false; }; }, [mo, b.id, b.sua_luc]);
  return <details className="ls-rieng" onToggle={(e) => { if (e.target === e.currentTarget) setMo(e.currentTarget.open); }}><summary>Lịch sử hồ sơ, sửa lần cuối {gioVN(b.sua_luc)}</summary>{ds && <CacThayDoi ds={ds} rieng />}</details>;
}

function NoiKenh({ b }: { b: BanGhi }) {
  const { so, chon, sua } = dung();
  const muc = [["mail", "Mail"], ["mail_khoi_phuc", "Dự phòng"], ["may", "Máy"], ["ip", "IP"]] as const;
  return <ul className="day-noi">{muc.map(([k, ten]) => {
    const x = noiToi(so, b, k);
    if (!x && k === "mail_khoi_phuc") return null;
    return <li key={k} className={x ? "" : "trong"}><span className="dau-cam" /><span className="nhat">{ten}</span>
      {x ? <button className="chu cat" title={tenCua(x)} onClick={() => chon(x.id)}>{tenCua(x)}</button> : <button className="chu" aria-label={`Thêm ${ten.toLowerCase()} cho kênh`} onClick={() => sua("tk", b.id)}>Chưa có, thêm vào</button>}
      {x?.loai === "ip" && x.o.het_han && <span className="nhat">{hetHan(x.o.het_han)}</span>}
    </li>;
  })}</ul>;
}
function NoiNguoc({ b }: { b: BanGhi }) {
  const { dungBoi, chon } = dung(), ds = dungBoi(b.id);
  if (!ds.length) return <p className="nhat">Chưa kênh nào dùng {TEN_LOAI[b.loai as Loai]} này.</p>;
  return <ul className="day-noi kenh">{ds.map((x) => <li key={x.id}><span className="dau-cam" /><button className="chu cat" title={tenCua(x)} onClick={() => chon(x.id)}>{tenCua(x)}</button><TrangThaiChu k={x.o.trang_thai} /></li>)}</ul>;
}

const NutBieu = ({ ten, bieu, lam }: { ten: string; bieu: "xem" | "an" | "chep"; lam: () => void }) => <button className="vuong tran" aria-label={ten} title={ten} onClick={lam}><Bieu ten={bieu} /></button>;

/** Một ô của hồ sơ `b`; `b` có thể là mail mà kênh đang nối tới. */
function DongO({ b, o, ten }: { b: BanGhi; o: string; ten?: string }) {
  const { lam } = dung(), chep = useChep();
  const [ro, setRo] = useState<string | null>(null);
  // Tự ẩn sau 30 giây, và ẩn ngay khi hồ sơ đổi.
  useEffect(() => { setRo(null); }, [b.sua_luc]);
  useEffect(() => { if (ro === null) return; const t = setTimeout(() => setRo(null), 30_000); return () => clearTimeout(t); }, [ro]);
  if (o === "khoa_2fa") return <Ma2fa b={b} />;
  const x = oCua(b.loai as Loai).find((y) => y.k === o)!, kin = x.kieu === "bi_mat", v = b.o[o], nhan = ten ?? x.ten;
  let chu: ReactNode = v;
  if (kin) chu = ro ?? "••••••••"; else if (x.kieu === "ngay") chu = ngayVN(v); else if (x.kieu === "tien") chu = tienVN(v); else if (o === "username") chu = "@" + v;
  return <div className={x.kieu === "dai" ? "dai" : ""}><dt>{nhan}</dt><dd className={kin && ro !== null ? "kin" : ""}>{chu}</dd>
    <span className="viec">
      {kin && <NutBieu ten={`${ro === null ? "Xem" : "Ẩn"} ${thuong(nhan)}`} bieu={ro === null ? "xem" : "an"} lam={() => { if (ro !== null) setRo(null); else void lam(async () => setRo(await lenh.biMat(b.id, o))); }} />}
      <NutBieu ten={`Chép ${thuong(nhan)}`} bieu="chep" lam={() => chep(b, o)} />
    </span></div>;
}

/** Mã 2FA: đếm giờ ngay tại đây, hết 30 giây mới hỏi lõi mã mới. */
export function Ma2fa({ b, ten = "Mã 2FA" }: { b: BanGhi; ten?: string }) {
  const chep = useChep();
  const [m, setM] = useState<{ ma: string; con: number; het: number } | null>(null), [mo, setMo] = useState(false), [con, setCon] = useState(0);
  useEffect(() => {
    if (!mo) return setM(null);
    let song = true, dang = false, het = 0;
    const lay = async () => { if (dang) return; dang = true; try { const x = await lenh.ma2fa(b.id); if (song) { het = Date.now() + x.con * 1000; setM({ ...x, het }); setCon(x.con); } } catch { if (song) setMo(false); } dang = false; };
    void lay(); const t = setInterval(() => { if (!het) return; const c = Math.ceil((het - Date.now()) / 1000); setCon(Math.max(0, c)); if (c <= 0) void lay(); }, 1000);
    return () => { song = false; clearInterval(t); };
  }, [mo, b.id, b.sua_luc]);
  return <div><dt className="cat" title={ten}>{ten}</dt>
    <dd className="so">{m ? <><mark><b>{m.ma.slice(0, 3)} {m.ma.slice(3)}</b></mark><span className="dem-giay" title={`Còn ${con} giây`}><i style={{ width: `${(con / 30) * 100}%` }} /></span></> : "••• •••"}</dd>
    <span className="viec">
      <NutBieu ten={`${mo ? "Ẩn" : "Xem"} mã 2FA của ${tenCua(b)}`} bieu={mo ? "an" : "xem"} lam={() => setMo(!mo)} />
      <NutBieu ten={`Chép mã 2FA của ${tenCua(b)}`} bieu="chep" lam={() => chep(b, "ma_2fa")} />
    </span></div>;
}

function Trung({ b, o }: { b: BanGhi; o: string }) {
  const { lam, nap } = dung();
  const [ds, setDs] = useState<(string | null)[] | null>(null);
  const ten = tenO(b.loai as Loai, o);
  return <section className="trung"><h2 className="do">{ten} bị sửa khác nhau ở hai máy</h2>
    {!ds ? <div><button onClick={() => lam(async () => setDs(await lenh.trung(b.id, o)))}>Xem và chọn</button></div>
      : <ul>{[...new Set(ds)].map((x, i) => <li key={i}><span className="kin">{x ?? "(đã xoá)"}</span><button className="nho" onClick={() => lam(async () => { await lenh.luu(b.id, b.loai, { [o]: x }); await nap(); }, `Đã chọn ${thuong(ten)}`)}>Dùng cái này</button></li>)}</ul>}
  </section>;
}
