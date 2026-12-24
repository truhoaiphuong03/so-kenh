import { useEffect, useState, type ReactNode } from "react";
import { lenh, type SaoLuu } from "../lenh";
import { apMau, chuDoiKhoa, chuLech, chuLoi, dung, Hop, nhoMay, OKin, Truong, useXuatSo, type Mau } from "../chung";
import { gioVN } from "../loai";
import { HopDoiMatKhau, HopExcel, HopMaMoi } from "./Khoa";

const Muc = ({ ten, children }: { ten: string; children: ReactNode }) => <section className="muc"><h2>{ten}</h2><div>{children}</div></section>;
/** Một lựa chọn: tên và giải thích bên trái, nút bên phải. */
const Dong = ({ ten, phu, children }: { ten: string; phu?: ReactNode; children?: ReactNode }) => <div className="dong-cd"><div><p>{ten}</p>{phu && <p className="nhat">{phu}</p>}</div>{children && <div className="hang">{children}</div>}</div>;

export function CaiDat({ kiemBan }: { kiemBan: () => Promise<string> }) {
  const { so, tt, lam, nap, napTT, bao, dongBo, dongBoNgay } = dung(), xuat = useXuatSo();
  const app = so.get("cai_dat:chung")?.o.ms_client_id ?? "", tenMay = so.get("thiet_bi:" + tt.thiet_bi)?.o.ten ?? "";
  const [ms, setMs] = useState(app), [ten, setTen] = useState(tenMay), [gid, setGid] = useState(""), [gkin, setGkin] = useState("");
  const [sl, setSl] = useState<SaoLuu[]>([]), [slHet, setSlHet] = useState(false), [hopSL, setHopSL] = useState<SaoLuu | null>(null), [hop, setHop] = useState<"mk" | "ma" | "excel" | null>(null), [ban, setBan] = useState(""), [dang, setDang] = useState("");
  const [mau, setMau] = useState(() => nhoMay.doc<Mau>("mau", "may")), [tuKhoa, setTuKhoa] = useState(() => nhoMay.doc("tu_khoa", 10));
  const napSL = () => lenh.dsSaoLuu().then(setSl, () => {});
  useEffect(() => { void napSL(); }, []);
  const chay = async (k: string, f: () => Promise<unknown>, x?: string) => { setDang(k); await lam(f, x); setDang(""); };
  const gop = () => chay("gop", async () => { const r = await lenh.gopTepSo(); if (!r) return; await nap(); bao(r.them ? `Đã nhận ${r.them} thay đổi từ tệp sổ. ${chuDoiKhoa(r)}` : chuDoiKhoa(r) || "Tệp này không có gì mới so với sổ trên máy."); });
  const P = tt.he === "macos" ? "⌘" : "Ctrl ";
  return <div className="cai-dat"><h1 className="dau">Cài đặt</h1>
    <Muc ten="Bảo mật">
      <Dong ten="Mật khẩu chính" phu="Mở sổ trên cả hai máy."><button onClick={() => setHop("mk")}>Đổi mật khẩu</button></Dong>
      <Dong ten="Mã khôi phục" phu="Dùng khi quên mật khẩu chính."><button onClick={() => setHop("ma")}>Tạo mã mới</button></Dong>
      <div className="dong-cd"><div><label htmlFor="nho-may">Nhớ mật khẩu chính trên máy này</label><p className="nhat">Ai dùng được máy tính này lúc đã đăng nhập cũng mở được sổ. Bấm Khoá sổ thì lần sau vẫn phải nhập.</p></div>
        <input id="nho-may" type="checkbox" className="cong-tac" checked={tt.nho} disabled={!!dang} onChange={(e) => { const bat = e.target.checked; void chay("n", async () => { try { await lenh.datNho(bat); } finally { await napTT(); } }, bat ? "Máy này sẽ tự mở sổ" : "Đã quên mật khẩu chính trên máy này"); }} /></div>
      <div className="dong-cd"><div><label htmlFor="tu-khoa">Tự khoá khi không dùng</label><p className="nhat">Mật khẩu đã chép luôn tự xoá khỏi bộ nhớ tạm sau 30 giây.</p></div>
        <select id="tu-khoa" value={tuKhoa} onChange={(e) => { const p = Number(e.target.value); setTuKhoa(p); nhoMay.ghi("tu_khoa", p); }}>{[5, 10, 30, 60].map((p) => <option key={p} value={p}>{p === 60 ? "Sau 1 giờ" : `Sau ${p} phút`}</option>)}<option value={0}>Không tự khoá</option></select></div>
    </Muc>

    <Muc ten="Dùng trên hai máy">
      {tt.google ? <Dong ten="Google Drive" phu={<>{dongBo.loi ? <span className="do">Lần gần nhất bị lỗi: {dongBo.loi}</span> : dongBo.luc ? `Đồng bộ lần cuối ${gioVN(dongBo.luc)}. App đang mở thì cứ 30 giây kiểm một lần.` : "Đã nối."}{dongBo.lech !== 0 && <span className="do"> {chuLech(dongBo.lech)}</span>}</>}><button disabled={dongBo.dang} onClick={dongBoNgay}>{dongBo.dang ? "Đang đồng bộ…" : "Đồng bộ ngay"}</button></Dong>
        : <div className="dong-cd doc"><div><p>Google Drive</p><p className="nhat">Hai máy tự trao đổi dữ liệu đã mã hoá qua Drive của bạn. Google không đọc được nội dung.</p></div>
          <form className="luoi" onSubmit={(e) => { e.preventDefault(); void chay("g", async () => { await lenh.noiGoogle(gid, gkin); setGkin(""); await napTT(); }, "Đã nối Google Drive"); }}>
            <Truong ten="Google Client ID">{(t) => <input {...t} required value={gid} onChange={(e) => setGid(e.target.value)} autoComplete="off" spellCheck={false} />}</Truong>
            <Truong ten="Google Client secret">{(t) => <OKin t={t} gia={gkin} doi={setGkin} />}</Truong>
            <div className="rong-ca"><button disabled={!!dang || !gid.trim() || !gkin.trim()}>{dang === "g" ? "Đang chờ đăng nhập trên trình duyệt…" : "Nối Google Drive"}</button></div></form></div>}
      <Dong ten="Tệp sổ" phu="Mang cả quyển sổ sang máy kia bằng USB, hoặc cất ra ổ rời. Tệp đã mã hoá, mở bằng mật khẩu chính hoặc mã khôi phục."><button disabled={!!dang} onClick={() => chay("xuat", xuat)}>Xuất tệp sổ</button><button disabled={!!dang} onClick={gop}>Gộp tệp từ máy kia</button></Dong>
    </Muc>

    <Muc ten="Đọc thẳng Hotmail (không bắt buộc)">
      <p className="nhat">Chỉ cần khi không dùng cách chuyển tiếp Hotmail về Gmail.</p>
      <form className="canh day-o" onSubmit={(e) => { e.preventDefault(); void lam(async () => { await lenh.luu("cai_dat:chung", "cai_dat", { ms_client_id: ms }); await nap(); }, "Đã lưu mã ứng dụng"); }}>
        <Truong ten="Mã ứng dụng Microsoft (Client ID)">{(t) => <input {...t} value={ms} onChange={(e) => setMs(e.target.value)} autoComplete="off" spellCheck={false} placeholder="Lấy ở entra.microsoft.com" />}</Truong><button disabled={ms.trim() === app}>Lưu</button></form>
    </Muc>

    <Muc ten="Giao diện">
      <div className="dong-cd"><p id="mau">Màu nền</p><div className="loc-loai" role="group" aria-labelledby="mau">{([["may", "Theo máy"], ["sang", "Sáng"], ["toi", "Tối"]] as const).map(([k, x]) => <button key={k} className="nho" aria-pressed={mau === k} onClick={() => { setMau(k); nhoMay.ghi("mau", k); apMau(k); }}>{x}</button>)}</div></div>
    </Muc>

    <Muc ten="Sao lưu và xuất">
      <Dong ten="Sao lưu trên máy này" phu="App tự sao lưu mỗi ngày và trước mỗi lần cập nhật. Giữ 7 bản mới nhất, thêm bản của các tuần và tháng trước."><button disabled={!!dang} onClick={() => chay("s", async () => { await lenh.saoLuu(); await napSL(); }, "Đã sao lưu")}>Sao lưu ngay</button></Dong>
      {sl.length > 0 && <ul className="ds-dong">{sl.slice(0, slHet ? undefined : 3).map((x) => <li key={x.ten}><span className="so">{gioVN(x.luc)} <span className="nhat">{Math.max(1, Math.round(x.co / 1024)).toLocaleString("vi-VN")} KB</span></span><button className="nho tran" aria-label={`Kiểm hoặc khôi phục bản ${gioVN(x.luc)}`} onClick={() => setHopSL(x)}>Kiểm hoặc khôi phục</button></li>)}</ul>}
      {sl.length > 3 && !slHet && <button className="chu" onClick={() => setSlHet(true)}>Xem đủ {sl.length} bản</button>}
      <Dong ten="Xuất ra Excel" phu="Để xem, in hoặc tính tiền. Muốn chuyển máy thì dùng Tệp sổ."><button onClick={() => setHop("excel")}>Xuất Excel</button></Dong>
    </Muc>

    <Muc ten="Máy này">
      <form className="canh day-o" onSubmit={(e) => { e.preventDefault(); void lam(async () => { await lenh.luu("thiet_bi:" + tt.thiet_bi, "thiet_bi", { ten }); await nap(); }, "Đã lưu tên máy"); }}>
        <Truong ten="Tên hiện trong Lịch sử">{(t) => <input {...t} value={ten} onChange={(e) => setTen(e.target.value)} />}</Truong><button disabled={!ten.trim() || ten === tenMay}>Lưu</button></form>
      <Dong ten={`Sổ Kênh ${tt.phien_ban}`} phu={<span role="status">{ban || "App tự tìm bản mới mỗi 5 phút."}</span>}><button disabled={!!dang} onClick={async () => { setDang("b"); setBan(await kiemBan()); setDang(""); }}>{dang === "b" ? "Đang kiểm…" : "Kiểm bản mới"}</button></Dong>
    </Muc>

    <Muc ten="Phím tắt"><dl className="phim">{[["K", "Tìm trong sổ"], ["N", "Thêm hồ sơ ở trang đang mở"], ["L", "Khoá sổ"], ["1 đến 7", "Chuyển trang"], [",", "Mở Cài đặt"]].map(([k, x]) => <div key={k}><dt><kbd>{P}{k}</kbd></dt><dd>{x}</dd></div>)}<div><dt><kbd>↑</kbd> <kbd>↓</kbd></dt><dd>Chuyển dòng trong bảng</dd></div></dl></Muc>
    {hopSL && <HopSaoLuu x={hopSL} dong={() => { setHopSL(null); void napSL(); }} />}
    {hop === "mk" && <HopDoiMatKhau dong={() => setHop(null)} />}{hop === "ma" && <HopMaMoi dong={() => setHop(null)} />}{hop === "excel" && <HopExcel dong={() => setHop(null)} />}
  </div>;
}

function HopSaoLuu({ x, dong }: { x: SaoLuu; dong: () => void }) {
  const { nap, napTT, bao } = dung();
  const [mk, setMk] = useState(""), [n, setN] = useState<number | null>(null), [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false);
  async function gui() {
    setLoi(null); setDang(true);
    try { if (n === null) setN(await lenh.thuSaoLuu(x.ten, mk)); else { await lenh.khoiPhuc(x.ten, mk); await napTT(); await nap(); bao(`Đã khôi phục ${n} hồ sơ`); return dong(); } } catch (e) { setLoi(chuLoi(e)); }
    setDang(false);
  }
  return <Hop lop="hep" ten={`Bản sao lưu ${gioVN(x.luc)}`} dong={dong} gui={gui} loi={loi} chan={<button className="chinh" disabled={dang}>{n === null ? "Kiểm bản này" : "Khôi phục"}</button>}>
    {n === null ? <Truong ten="Mật khẩu chính" goiY="Bước này chỉ mở thử bản sao lưu, chưa đổi gì trong sổ.">{(t) => <OKin t={t} autoFocus gia={mk} doi={(v) => { setMk(v); setLoi(null); }} />}</Truong>
      : <><p>Bản này mở tốt, có <b>{n}</b> hồ sơ.</p><p>Khôi phục sẽ đưa sổ trên máy này về lúc đó. App sao lưu sổ hiện tại trước. Nếu đang đồng bộ, các thay đổi đã gửi lên Drive sẽ được nhận lại.</p></>}
  </Hop>;
}
