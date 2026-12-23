import { useEffect, useState } from "react";
import { lenh, type SaoLuu } from "../lenh";
import { chuLoi, dung, Hop, Truong } from "../chung";
import { gioVN } from "../loai";

export function CaiDat({ kiemBan }: { kiemBan: () => Promise<string> }) {
  const { so, tt, lam, nap, napTT, dongBo, dongBoNgay } = dung();
  const app = so.get("cai_dat:chung")?.o.ms_client_id ?? "", tenMay = so.get("thiet_bi:" + tt.thiet_bi)?.o.ten ?? "";
  const [ms, setMs] = useState(app), [ten, setTen] = useState(tenMay), [gid, setGid] = useState(""), [gkin, setGkin] = useState("");
  const [sl, setSl] = useState<SaoLuu[]>([]), [hop, setHop] = useState<SaoLuu | null>(null), [ban, setBan] = useState(""), [dang, setDang] = useState("");
  const napSL = () => lenh.dsSaoLuu().then(setSl, () => {});
  useEffect(() => { void napSL(); }, []);
  const chay = async (k: string, f: () => Promise<unknown>, x?: string) => { setDang(k); await lam(f, x); setDang(""); };
  return <><div className="dau"><h1>Cài đặt</h1></div>
    <section className="muc"><h2>Đồng bộ hai máy</h2>
      {tt.google ? <><p>{dongBo.loi ? <span className="do">Lần đồng bộ gần nhất bị lỗi: {dongBo.loi}</span> : dongBo.luc ? `Đồng bộ lần cuối ${gioVN(dongBo.luc)}. Khi app mở, cứ 30 giây kiểm một lần.` : "Đã nối Google Drive."}</p><div><button disabled={dongBo.dang} onClick={dongBoNgay}>{dongBo.dang ? "Đang đồng bộ…" : "Đồng bộ ngay"}</button></div></>
        : <><p>Hai máy trao đổi dữ liệu đã mã hoá qua Google Drive của bạn. Google không đọc được nội dung.</p>
          <form className="luoi" onSubmit={(e) => { e.preventDefault(); void chay("g", async () => { await lenh.noiGoogle(gid, gkin); setGkin(""); await napTT(); }, "Đã nối Google Drive"); }}>
            <Truong ten="Google Client ID">{(t) => <input {...t} required value={gid} onChange={(e) => setGid(e.target.value)} autoComplete="off" spellCheck={false} />}</Truong>
            <Truong ten="Google Client secret">{(t) => <input {...t} required type="password" value={gkin} onChange={(e) => setGkin(e.target.value)} autoComplete="off" />}</Truong>
            <div className="rong-ca"><button disabled={!!dang}>{dang === "g" ? "Đang chờ đăng nhập trên trình duyệt…" : "Nối Google Drive"}</button></div></form></>}
    </section>
    <section className="muc"><h2>Nhận mã Hotmail</h2>
      <form className="canh" style={{ alignItems: "end" }} onSubmit={(e) => { e.preventDefault(); void lam(async () => { await lenh.luu("cai_dat:chung", "cai_dat", { ms_client_id: ms }); await nap(); }, "Đã lưu mã ứng dụng"); }}>
        <div style={{ flex: 1 }}><Truong ten="Mã ứng dụng Microsoft (Client ID)">{(t) => <input {...t} value={ms} onChange={(e) => setMs(e.target.value)} autoComplete="off" spellCheck={false} placeholder="Lấy ở entra.microsoft.com" />}</Truong></div><button disabled={ms.trim() === app}>Lưu</button></form>
    </section>
    <section className="muc"><h2>Máy này</h2>
      <form className="canh" style={{ alignItems: "end" }} onSubmit={(e) => { e.preventDefault(); void lam(async () => { await lenh.luu("thiet_bi:" + tt.thiet_bi, "thiet_bi", { ten }); await nap(); }, "Đã lưu tên máy"); }}>
        <div style={{ flex: 1 }}><Truong ten="Tên hiện trong Lịch sử">{(t) => <input {...t} value={ten} onChange={(e) => setTen(e.target.value)} />}</Truong></div><button disabled={!ten.trim() || ten === tenMay}>Lưu</button></form>
      <label className="hang"><input type="checkbox" checked={tt.nho} disabled={!!dang} onChange={(e) => { const bat = e.target.checked; void chay("n", async () => { try { await lenh.datNho(bat); } finally { await napTT(); } }, bat ? "Máy này sẽ tự mở sổ" : "Đã quên mật khẩu chính trên máy này"); }} /> Nhớ mật khẩu chính trên máy này</label>
      <p className="nhat">Khi đang nhớ, ai dùng được máy tính này lúc đã đăng nhập cũng mở được sổ. Bấm Khoá sổ thì lần sau vẫn phải nhập mật khẩu chính.</p>
      <p className="nhat">Sổ tự khoá sau 10 phút không dùng. Mật khẩu đã chép tự xoá khỏi bộ nhớ tạm sau 30 giây.</p>
    </section>
    <section className="muc"><h2>Sao lưu trên máy này</h2>
      <p>App tự sao lưu mỗi ngày và trước mỗi lần cập nhật, giữ 7 bản gần nhất.</p>
      <div><button disabled={!!dang} onClick={() => chay("s", async () => { await lenh.saoLuu(); await napSL(); }, "Đã sao lưu")}>Sao lưu ngay</button></div>
      <dl className="o">{sl.map((x) => <div key={x.ten}><dt className="so">{Math.max(1, Math.round(x.co / 1024)).toLocaleString("vi-VN")} KB</dt><dd className="so">{gioVN(x.luc)}</dd><button className="nho tran" aria-label={`Mở bản sao lưu ${gioVN(x.luc)}`} onClick={() => setHop(x)}>Kiểm hoặc khôi phục</button></div>)}</dl>
    </section>
    <section className="muc"><h2>Phiên bản</h2><p>Sổ Kênh <span className="so">{tt.phien_ban}</span></p><div className="hang"><button disabled={!!dang} onClick={async () => { setDang("b"); setBan(await kiemBan()); setDang(""); }}>Kiểm bản mới</button><span role="status">{ban}</span></div></section>
    {hop && <HopSaoLuu x={hop} dong={() => { setHop(null); void napSL(); }} />}
  </>;
}

function HopSaoLuu({ x, dong }: { x: SaoLuu; dong: () => void }) {
  const { nap, napTT, bao } = dung();
  const [mk, setMk] = useState(""), [n, setN] = useState<number | null>(null), [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false);
  async function gui() {
    setLoi(null); setDang(true);
    try { if (n === null) setN(await lenh.thuSaoLuu(x.ten, mk)); else { await lenh.khoiPhuc(x.ten, mk); await napTT(); await nap(); bao(`Đã khôi phục ${n} hồ sơ`); dong(); } } catch (e) { setLoi(chuLoi(e)); }
    setDang(false);
  }
  return <Hop lop="hep" ten={`Bản sao lưu ${gioVN(x.luc)}`} dong={dong} gui={gui} loi={loi} chan={<button className="chinh" disabled={dang}>{n === null ? "Kiểm bản này" : "Khôi phục"}</button>}>
    {n === null ? <Truong ten="Mật khẩu chính" goiY="Bước này chỉ mở thử bản sao lưu, chưa đổi gì trong sổ.">{(t) => <input {...t} autoFocus type="password" value={mk} onChange={(e) => setMk(e.target.value)} autoComplete="off" />}</Truong>
      : <><p>Bản này mở tốt, có <b>{n}</b> hồ sơ.</p><p>Khôi phục sẽ đưa sổ trên máy này về lúc đó. App sao lưu sổ hiện tại trước. Nếu đang đồng bộ, các thay đổi đã gửi lên Drive sẽ được nhận lại.</p></>}
  </Hop>;
}
