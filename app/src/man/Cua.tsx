import { useState, type ReactNode } from "react";
import { lenh, type TrangThai } from "../lenh";
import { chuLoi, OKin, Truong } from "../chung";
import { kiemMoi } from "./Khoa";

type Kieu = "mo" | "tao" | "drive" | "tep";
/** Bìa sổ: nền tím, nhãn vở ở giữa. */
const Bia = ({ ten = "Sổ Kênh", children }: { ten?: string; children: ReactNode }) => <div className="cua" data-tauri-drag-region=""><main className="nhan-vo"><h1>{ten}</h1>{children}</main></div>;

/** Trước khi mở sổ: tạo sổ mới, mở sổ có sẵn, hoặc lấy sổ từ máy kia qua Drive hay tệp sổ. */
export function Cua({ tt, nhoHong, xong }: { tt: TrangThai; nhoHong: boolean; xong: () => void }) {
  const [kieu, setKieu] = useState<Kieu>(tt.co_kho ? "mo" : "tao"), [bangMa, setBangMa] = useState(false), [tep, setTep] = useState("");
  const [mk, setMk] = useState(""), [mk2, setMk2] = useState(""), [gid, setGid] = useState(""), [gkin, setGkin] = useState("");
  const [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false), [ma, setMa] = useState<string | null>(null), [daGhi, setDaGhi] = useState(false);
  const [datMoi, setDatMoi] = useState<string | null>(null), [daNoi, setDaNoi] = useState(tt.google);
  const [nho, setNho] = useState(() => localStorage.getItem("khong_nho") !== "1"), [nhanh, setNhanh] = useState(tt.co_kho && tt.tu_mo && !nhoHong), [hong, setHong] = useState(nhoHong);
  // Không nhớ được thì vẫn vào sổ bình thường; Cài đặt cho biết đang tắt hay bật.
  const vao = async () => { await lenh.datNho(nho).catch(() => {}); xong(); };
  async function moNhanh() { setDang(true); try { await lenh.moNho(); xong(); } catch { setNhanh(false); setHong(true); } finally { setDang(false); } }
  const doi = (k: Kieu, m = false) => { setKieu(k); setBangMa(m); setLoi(null); setMk(""); setMk2(""); };
  async function chonTep() { setLoi(null); try { const t = await lenh.chonTepSo(); if (t) { setTep(t); doi("tep"); } } catch (e) { setLoi(chuLoi(e)); } }

  async function gui(e: React.FormEvent) {
    e.preventDefault(); if (dang) return; setLoi(null);
    const sai = kieu === "tao" ? kiemMoi(mk, mk2) : kieu === "drive" && !daNoi && (!gid.trim() || !gkin.trim()) ? "Hãy nhập hai mã Google trước." : !mk ? (bangMa ? "Hãy nhập mã khôi phục." : "Hãy nhập mật khẩu chính.") : "";
    if (sai) return setLoi(sai);
    setDang(true);
    try {
      if (kieu === "tao") { const m = await lenh.taoKho(mk); setMk(""); setMk2(""); setMa(m); return; }
      if (kieu === "drive") { if (!daNoi) { await lenh.noiGoogle(gid, gkin); setDaNoi(true); } await lenh.layTuDrive(mk, bangMa); } else if (kieu === "tep") await lenh.moTepSo(mk, bangMa); else await lenh.moKho(mk, bangMa);
      // Mở bằng mã khôi phục nghĩa là đã quên mật khẩu: mời đặt cái mới ngay.
      if (bangMa) { setDatMoi(mk); setMk(""); setMk2(""); return; }
      await vao();
    } catch (e) { setLoi(chuLoi(e)); } finally { setDang(false); }
  }
  async function datMK(e: React.FormEvent) {
    e.preventDefault(); if (dang) return;
    const sai = kiemMoi(mk, mk2); if (sai) return setLoi(sai);
    setDang(true); setLoi(null);
    try { await lenh.doiMatKhau(datMoi!, true, mk); await vao(); } catch (e) { setLoi(chuLoi(e)); setDang(false); }
  }
  const go = (f: (v: string) => void) => (v: string) => { f(v); setLoi(null); };
  const haiO = <><Truong ten="Mật khẩu chính" goiY="Từ 10 ký tự. Nên dùng một câu dễ nhớ.">{(t) => <OKin t={t} autoFocus moi gia={mk} doi={go(setMk)} />}</Truong><Truong ten="Nhập lại mật khẩu chính" loi={loi ?? undefined}>{(t) => <OKin t={t} moi gia={mk2} doi={go(setMk2)} />}</Truong></>;

  if (ma) return <Bia ten="Ghi mã khôi phục">
    <p>Quên mật khẩu chính thì chỉ còn mã này mở được sổ. Hãy chép ra giấy, cất nơi an toàn.</p>
    <p className="ma-giay kin">{ma}</p>
    <label className="tick"><input type="checkbox" checked={daGhi} onChange={(e) => setDaGhi(e.target.checked)} /> Tôi đã ghi mã ra giấy</label>
    <button className="chinh" disabled={!daGhi} onClick={vao}>Vào sổ</button>
  </Bia>;
  if (datMoi) return <Bia ten="Đặt mật khẩu mới">
    <p>Sổ đã mở. Đặt mật khẩu chính mới để lần sau khỏi cần mã khôi phục.</p>
    <form onSubmit={datMK} noValidate>{haiO}<button className="chinh" disabled={dang}>{dang ? "Đang lưu…" : "Lưu và vào sổ"}</button></form>
    <button className="chu" disabled={dang} onClick={vao}>Để sau</button>
  </Bia>;
  if (nhanh) return <Bia>
    <p>Sổ tự khoá vì lâu không dùng. Máy này đang nhớ mật khẩu chính.</p>
    <button className="chinh" autoFocus disabled={dang} onClick={moNhanh}>{dang ? "Đang mở…" : "Mở sổ"}</button>
  </Bia>;

  const dan = kieu === "tao" ? "Tạo sổ mới trên máy này. Mọi thông tin được mã hoá bằng mật khẩu chính." : kieu === "drive" ? "Lấy sổ đang có ở máy kia về máy này." : kieu === "tep" ? `Mở sổ từ tệp ${tep}.` : bangMa ? "Nhập mã khôi phục bạn đã ghi ra giấy." : hong ? "Máy cần xác nhận lại sau khi cập nhật. Nhập mật khẩu chính một lần, app sẽ nhớ tiếp." : "Nhập mật khẩu chính để mở sổ.";
  return <Bia>
    <p>{dan}</p>
    <form onSubmit={gui} noValidate>
      {kieu === "drive" && daNoi && <p className="nhat">Đã đăng nhập Google. <button type="button" className="chu" onClick={() => { setDaNoi(false); setLoi(null); }}>Dùng tài khoản khác</button></p>}
      {kieu === "drive" && !daNoi && <>
        <Truong ten="Google Client ID" goiY="Hai mã này giống ở máy kia, lúc bạn nối Google Drive.">{(t) => <input {...t} value={gid} onChange={(e) => setGid(e.target.value)} autoComplete="off" spellCheck={false} />}</Truong>
        <Truong ten="Google Client secret">{(t) => <OKin t={t} gia={gkin} doi={setGkin} />}</Truong></>}
      {kieu === "tao" ? haiO : <Truong key={kieu + bangMa} ten={bangMa ? "Mã khôi phục" : "Mật khẩu chính"} loi={loi ? (loi.startsWith("Mật khẩu chính không đúng") ? `${loi}. Nếu vừa đổi mật khẩu ở máy kia, máy này còn dùng mật khẩu cũ cho tới lần đồng bộ tới.` : loi) : undefined}>{(t) => <OKin t={t} autoFocus gia={mk} doi={go(setMk)} />}</Truong>}
      <label className="tick"><input type="checkbox" checked={nho} onChange={(e) => setNho(e.target.checked)} /> Nhớ trên máy này, lần sau tự mở</label>
      <button className="chinh" disabled={dang}>{dang ? "Đang mở…" : { tao: "Tạo sổ", mo: "Mở sổ", tep: "Mở sổ", drive: "Lấy sổ về" }[kieu]}</button>
    </form>
    <div className="loi-khac">
      {kieu !== "tao" && <button className="chu" onClick={() => doi(kieu, !bangMa)}>{bangMa ? "Dùng mật khẩu chính" : "Quên mật khẩu? Dùng mã khôi phục"}</button>}
      {!tt.co_kho && (kieu === "tao" ? <><p>Đã có sổ ở máy khác?</p><button className="chu" onClick={chonTep}>Mở tệp sổ</button><button className="chu" onClick={() => doi("drive")}>Lấy từ Google Drive</button></> : <button className="chu" onClick={() => doi("tao")}>Tạo sổ mới</button>)}
    </div>
  </Bia>;
}
