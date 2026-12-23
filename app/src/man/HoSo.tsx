import { useEffect, useState } from "react";
import { lenh, type BanGhi, type Loai } from "../lenh";
import { dung } from "../chung";
import { hetHan, kenhDung, laHotmail, ngayVN, NHOM, noiToi, tenCua, tenO, TEN_LOAI, tienVN, TRANG_THAI, type O } from "../loai";

export function TrangThaiChu({ k }: { k?: string }) { const x = k && TRANG_THAI[k] ? k : "dang_dung"; return <span className={"tt " + x}>{TRANG_THAI[x]}</span>; }

/** Bảng bên phải: xem hồ sơ, chép từng ô, thấy ngay nó nối với gì. */
export function HoSo({ b }: { b: BanGhi }) {
  const { chon, sua, lam, nap, bao, choMa } = dung();
  const loai = b.loai as Loai;
  const xoa = () => lam(async () => { await lenh.datXoa(b.id, true); await nap(); chon(null); bao(`Đã xoá ${tenCua(b)}`, { ten: "Hoàn tác", lam: () => void lam(async () => { await lenh.datXoa(b.id, false); await nap(); chon(b.id); }) }); });
  return <aside className="ho-so" aria-label={`Hồ sơ ${tenCua(b)}`}>
    <header>
      <h1>{tenCua(b)}</h1>
      {loai === "tk" && <p className="hang">{b.o.ten && b.o.username && <span>@{b.o.username}</span>}<TrangThaiChu k={b.o.trang_thai} /></p>}
      {loai === "mail" && laHotmail(b.o.dia_chi) && <p><span className={"tt " + (b.ket_noi ? "noi" : "chua")}>{b.ket_noi ? "Nhận được mã" : "Chưa kết nối để nhận mã"}</span></p>}
      {loai === "ip" && b.o.het_han && <p>{hetHan(b.o.het_han)}</p>}
      <div className="nut">
        <button className="nho" onClick={() => sua(loai, b.id)}>Sửa</button>
        {b.o.link && <button className="nho" onClick={() => lam(() => lenh.moLink(b.o.link))}>Mở kênh</button>}
        <button className="nho nguy" onClick={xoa}>Xoá</button>
        <button className="nho" style={{ marginLeft: "auto" }} onClick={() => chon(null)}>Đóng</button>
      </div>
    </header>
    <div className="than">
      {b.trung.map((o) => <Trung key={o} b={b} o={o} />)}
      <section><h3>{loai === "tk" ? "Đang nối với" : "Kênh đang dùng"}</h3>{loai === "tk" ? <NoiKenh b={b} /> : <NoiNguoc b={b} />}</section>
      {b.ket_noi && <button className="chinh" onClick={() => choMa(b.id)}>Chờ mã từ mail này</button>}
      {[...NHOM[loai]].sort((x, y) => Number(y.ten === "Đăng nhập") - Number(x.ten === "Đăng nhập")).map((n) => {
        const ds = n.o.filter((o) => o.kieu !== "noi" && !["ten", "username", "trang_thai"].includes(o.k) && (b.o[o.k] || b.co.includes(o.k)));
        return ds.length > 0 && <section key={n.ten}><h3>{n.ten}</h3><dl className="o">{ds.map((o) => <Dong key={o.k} b={b} o={o} />)}</dl></section>;
      })}
      <p className="nhat">Sửa lần cuối {new Date(b.sua_luc).toLocaleString("vi-VN")}</p>
    </div>
  </aside>;
}

function NoiKenh({ b }: { b: BanGhi }) {
  const { so, chon, sua, choMa } = dung();
  const muc = [["mail", "Mail"], ["mail_khoi_phuc", "Dự phòng"], ["may", "Máy"], ["ip", "IP"]] as const;
  return <ul className="day-noi">{muc.map(([k, ten]) => {
    const x = noiToi(so, b, k);
    if (!x && k === "mail_khoi_phuc") return null;
    return <li key={k} className={x ? "" : "trong"}><span className="dau-cam" /><span className="nhat">{ten}</span>
      {x ? <button className="chu cat" onClick={() => chon(x.id)}>{tenCua(x)}</button> : <button className="chu" onClick={() => sua("tk", b.id)}>Chưa có, thêm vào</button>}
      {x?.ket_noi && <button className="nho" onClick={() => choMa(x.id)}>Chờ mã</button>}
    </li>;
  })}</ul>;
}
function NoiNguoc({ b }: { b: BanGhi }) {
  const { so, chon } = dung();
  const ds = kenhDung(so, b.id);
  if (!ds.length) return <p className="nhat">Chưa kênh nào dùng {TEN_LOAI[b.loai as Loai]} này.</p>;
  return <ul className="day-noi">{ds.map((x) => <li key={x.id}><span className="dau-cam" /><span className="nhat">Kênh</span><button className="chu cat" onClick={() => chon(x.id)}>{tenCua(x)}</button><TrangThaiChu k={x.o.trang_thai} /></li>)}</ul>;
}

function Dong({ b, o }: { b: BanGhi; o: O }) {
  const { lam } = dung();
  const [ro, setRo] = useState<string | null>(null);
  // Tự ẩn sau 30 giây, và ẩn ngay khi hồ sơ đổi.
  useEffect(() => { setRo(null); }, [b.sua_luc]);
  useEffect(() => { if (ro === null) return; const t = setTimeout(() => setRo(null), 30_000); return () => clearTimeout(t); }, [ro]);
  if (o.k === "khoa_2fa") return <Ma2fa b={b} />;
  const kin = o.kieu === "bi_mat", v = b.o[o.k];
  return <div><dt>{o.ten}</dt>
    <dd className={kin ? "kin" : ""}>{kin ? ro ?? "••••••••" : o.kieu === "ngay" ? ngayVN(v) : o.kieu === "tien" ? tienVN(v) : v}</dd>
    <span className="viec">
      {kin && <button className="nho tran" aria-label={`${ro === null ? "Xem" : "Ẩn"} ${o.ten}`} onClick={() => ro !== null ? setRo(null) : lam(async () => setRo(await lenh.biMat(b.id, o.k)))}>{ro === null ? "Xem" : "Ẩn"}</button>}
      {o.kieu !== "dai" && <button className="nho tran" aria-label={`Chép ${o.ten}`} onClick={() => lam(() => (kin ? lenh.chepBiMat(b.id, o.k) : lenh.chep(v)), kin ? `Đã chép ${o.ten.toLowerCase()}, tự xoá sau 30 giây` : `Đã chép ${o.ten.toLowerCase()}`)}>Chép</button>}
    </span></div>;
}

export function Ma2fa({ b, ten = "Mã 2FA" }: { b: BanGhi; ten?: string }) {
  const { lam } = dung();
  const [m, setM] = useState<{ ma: string; con: number } | null>(null), [mo, setMo] = useState(false);
  useEffect(() => {
    if (!mo) return setM(null);
    let song = true;
    const lay = () => lenh.ma2fa(b.id).then((x) => song && setM(x), () => song && setMo(false));
    void lay(); const t = setInterval(lay, 1000);
    return () => { song = false; clearInterval(t); };
  }, [mo, b.id, b.sua_luc]);
  return <div><dt className="cat">{ten}</dt>
    <dd className="so">{m ? <><mark><b>{m.ma.slice(0, 3)} {m.ma.slice(3)}</b></mark><span className="dem-giay" title={`Còn ${m.con} giây`}><i style={{ width: `${(m.con / 30) * 100}%` }} /></span></> : "••• •••"}</dd>
    <span className="viec">
      <button className="nho tran" aria-label={`${mo ? "Ẩn" : "Xem"} mã 2FA của ${tenCua(b)}`} onClick={() => setMo(!mo)}>{mo ? "Ẩn" : "Xem"}</button>
      <button className="nho tran" aria-label={`Chép mã 2FA của ${tenCua(b)}`} onClick={() => lam(() => lenh.chepBiMat(b.id, "ma_2fa"), "Đã chép mã 2FA, tự xoá sau 30 giây")}>Chép</button>
    </span></div>;
}

function Trung({ b, o }: { b: BanGhi; o: string }) {
  const { lam, nap } = dung();
  const [ds, setDs] = useState<(string | null)[] | null>(null);
  const ten = tenO(b.loai as Loai, o);
  return <section className="trung"><h3 className="do">{ten} bị sửa khác nhau ở hai máy</h3>
    {!ds ? <button onClick={() => lam(async () => setDs(await lenh.trung(b.id, o)))}>Xem và chọn</button>
      : <ul>{[...new Set(ds)].map((x, i) => <li key={i}><span className="kin">{x ?? "(đã xoá)"}</span><button className="nho" onClick={() => lam(async () => { await lenh.luu(b.id, b.loai, { [o]: x }); await nap(); }, `Đã chọn ${ten.toLowerCase()}`)}>Dùng cái này</button></li>)}</ul>}
  </section>;
}
