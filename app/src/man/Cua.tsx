import { useState } from "react";
import { lenh, type TrangThai } from "../lenh";
import { chuLoi, Truong } from "../chung";

/** Trước khi mở sổ: tạo sổ mới, mở sổ có sẵn, hoặc lấy sổ từ máy kia qua Drive. */
export function Cua({ tt, nhoHong, xong }: { tt: TrangThai; nhoHong: boolean; xong: () => void }) {
  const [kieu, setKieu] = useState<"mo" | "ma" | "tao" | "drive">(tt.co_kho ? "mo" : "tao");
  const [mk, setMk] = useState(""), [mk2, setMk2] = useState(""), [gid, setGid] = useState(""), [gkin, setGkin] = useState("");
  const [loi, setLoi] = useState<string | null>(null), [lech, setLech] = useState(false), [dang, setDang] = useState(false), [ma, setMa] = useState<string | null>(null), [daGhi, setDaGhi] = useState(false);
  const [nho, setNho] = useState(() => localStorage.getItem("khong_nho") !== "1"), [nhanh, setNhanh] = useState(tt.co_kho && tt.tu_mo && !nhoHong), [hong, setHong] = useState(nhoHong);
  // Không nhớ được thì vẫn vào sổ bình thường; Cài đặt cho biết đang tắt hay bật.
  const vao = async () => { await lenh.datNho(nho).catch(() => {}); xong(); };
  async function moNhanh() { setDang(true); try { await lenh.moNho(); xong(); } catch { setNhanh(false); setHong(true); } finally { setDang(false); } }
  const doi = (k: typeof kieu) => { setKieu(k); setLoi(null); setMk(""); setMk2(""); };

  async function gui(e: React.FormEvent) {
    e.preventDefault(); setLoi(null);
    if (kieu === "tao" && [...mk].length < 10) return setLoi("Mật khẩu chính cần ít nhất 10 ký tự.");
    if (kieu === "tao" && mk !== mk2) return setLech(true);
    if (!mk) return setLoi(kieu === "ma" ? "Hãy nhập mã khôi phục." : "Hãy nhập mật khẩu chính.");
    setDang(true);
    try {
      if (kieu === "tao") { const m = await lenh.taoKho(mk); setMk(""); setMk2(""); setMa(m); return; }
      if (kieu === "drive") { if (!tt.google && gid) await lenh.noiGoogle(gid, gkin); await lenh.layTuDrive(mk); } else await lenh.moKho(mk, kieu === "ma");
      await vao();
    } catch (e) { setLoi(chuLoi(e)); } finally { setDang(false); }
  }

  if (ma) return <div className="cua"><main>
    <h1>Ghi mã khôi phục</h1>
    <p>Quên mật khẩu chính thì chỉ còn mã này mở được sổ. Hãy chép ra giấy, cất nơi an toàn.</p>
    <p className="ma-giay kin">{ma}</p>
    <label className="hang"><input type="checkbox" checked={daGhi} onChange={(e) => setDaGhi(e.target.checked)} /> Tôi đã ghi mã ra giấy</label>
    <button className="chinh" disabled={!daGhi} onClick={vao}>Vào sổ</button>
  </main></div>;

  if (nhanh) return <div className="cua"><main>
    <h1>Sổ Kênh</h1>
    <p className="nhat">Sổ tự khoá vì lâu không dùng. Máy này đang nhớ mật khẩu chính.</p>
    <button className="chinh" autoFocus disabled={dang} onClick={moNhanh}>{dang ? "Đang mở…" : "Mở sổ"}</button>
  </main></div>;

  return <div className="cua"><main>
    <h1>Sổ Kênh</h1>
    <p className="nhat">{{ tao: "Tạo sổ mới trên máy này. Mọi thông tin đều được mã hoá bằng mật khẩu chính.", mo: hong ? "Máy cần xác nhận lại sau khi cập nhật. Nhập mật khẩu chính một lần, app sẽ nhớ tiếp." : "Nhập mật khẩu chính để mở sổ.", ma: "Nhập mã khôi phục bạn đã ghi ra giấy.", drive: "Lấy sổ đang có ở máy kia về máy này." }[kieu]}</p>
    <form onSubmit={gui} noValidate>
      {kieu === "drive" && !tt.google && <>
        <Truong ten="Google Client ID">{(t) => <input {...t} value={gid} onChange={(e) => setGid(e.target.value)} autoComplete="off" spellCheck={false} />}</Truong>
        <Truong ten="Google Client secret" goiY="Hai mã này nằm trong phần Đồng bộ của máy kia.">{(t) => <input {...t} type="password" value={gkin} onChange={(e) => setGkin(e.target.value)} autoComplete="off" />}</Truong>
      </>}
      <Truong key={kieu} ten={kieu === "ma" ? "Mã khôi phục" : "Mật khẩu chính"} goiY={kieu === "tao" ? "Từ 10 ký tự. Nên dùng một câu dễ nhớ." : undefined} loi={loi ?? undefined}>
        {(t) => <input {...t} autoFocus type={kieu === "ma" ? "text" : "password"} value={mk} onChange={(e) => { setMk(e.target.value); setLoi(null); }} autoComplete={kieu === "tao" ? "new-password" : "off"} spellCheck={false} />}</Truong>
      {kieu === "tao" && <Truong ten="Nhập lại mật khẩu chính" loi={lech ? "Hai lần nhập chưa giống nhau." : undefined}>{(t) => <input {...t} type="password" value={mk2} onChange={(e) => { setMk2(e.target.value); setLech(false); }} autoComplete="new-password" />}</Truong>}
      <label className="hang"><input type="checkbox" checked={nho} onChange={(e) => setNho(e.target.checked)} /> Nhớ trên máy này, lần sau tự mở</label>
      <button className="chinh" disabled={dang}>{dang ? "Đang mở…" : { tao: "Tạo sổ", mo: "Mở sổ", ma: "Mở sổ", drive: "Lấy sổ về" }[kieu]}</button>
    </form>
    {tt.co_kho ? <button className="chu" onClick={() => doi(kieu === "mo" ? "ma" : "mo")}>{kieu === "mo" ? "Quên mật khẩu chính?" : "Dùng mật khẩu chính"}</button>
      : <button className="chu" onClick={() => doi(kieu === "tao" ? "drive" : "tao")}>{kieu === "tao" ? "Đã có sổ ở máy khác? Lấy về từ Google Drive" : "Tạo sổ mới"}</button>}
  </main></div>;
}
