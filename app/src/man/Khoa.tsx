import { useState } from "react";
import { lenh, type TrangExcel } from "../lenh";
import { chuLoi, dung, Hop, OKin, Truong } from "../chung";
import { CAC_LOAI, oCua, TEN_TRANG } from "../loai";

/** Kiểm mật khẩu chính mới gõ hai lần; chuỗi rỗng = được. */
export const kiemMoi = (a: string, b: string) => ([...a].length < 10 ? "Mật khẩu chính cần ít nhất 10 ký tự." : a !== b ? "Hai lần nhập chưa giống nhau." : "");
const CU = "Tệp sổ và bản trên Google Drive tạo trước lúc này vẫn mở được bằng cái cũ. Nếu cái cũ đã lộ, hãy xoá các tệp đó. Nếu dùng hai máy, hãy cập nhật cả hai lên bản mới nhất trước khi đổi.";

export function HopDoiMatKhau({ dong }: { dong: () => void }) {
  const { bao } = dung();
  const [cu, setCu] = useState(""), [bangMa, setBangMa] = useState(false), [m1, setM1] = useState(""), [m2, setM2] = useState(""), [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false);
  async function gui() {
    const l = !cu ? (bangMa ? "Hãy nhập mã khôi phục." : "Hãy nhập mật khẩu đang dùng.") : kiemMoi(m1, m2);
    if (l) return setLoi(l);
    setDang(true); setLoi(null);
    try { await lenh.doiMatKhau(cu, bangMa, m1); bao("Đã đổi mật khẩu chính. Máy kia nhận theo ở lần đồng bộ sau."); dong(); } catch (e) { setLoi(chuLoi(e)); setDang(false); }
  }
  const o = (f: (v: string) => void) => (v: string) => { f(v); setLoi(null); };
  return <Hop lop="hep" ten="Đổi mật khẩu chính" ban={!!(m1 || m2)} dong={dong} gui={gui} loi={loi} chan={<button className="chinh" disabled={dang}>{dang ? "Đang đổi…" : "Đổi mật khẩu"}</button>}>
    <div><Truong key={String(bangMa)} ten={bangMa ? "Mã khôi phục" : "Mật khẩu đang dùng"}>{(t) => <OKin t={t} autoFocus gia={cu} doi={o(setCu)} />}</Truong>
      <button type="button" className="chu" onClick={() => { setBangMa(!bangMa); setCu(""); setLoi(null); }}>{bangMa ? "Dùng mật khẩu đang dùng" : "Quên rồi, dùng mã khôi phục"}</button></div>
    <Truong ten="Mật khẩu chính mới" goiY="Từ 10 ký tự. Nên dùng một câu dễ nhớ.">{(t) => <OKin t={t} moi gia={m1} doi={o(setM1)} />}</Truong>
    <Truong ten="Nhập lại mật khẩu mới">{(t) => <OKin t={t} moi gia={m2} doi={o(setM2)} />}</Truong>
    <p className="nhat">{CU}</p>
  </Hop>;
}

export function HopMaMoi({ dong }: { dong: () => void }) {
  const { bao } = dung();
  const [mk, setMk] = useState(""), [ma, setMa] = useState<string | null>(null), [daGhi, setDaGhi] = useState(false), [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false);
  async function gui() {
    if (!ma && !mk) return setLoi("Hãy nhập mật khẩu chính.");
    setDang(true); setLoi(null);
    try { if (!ma) { setMa(await lenh.maKhoiPhucMoi(mk)); setMk(""); } else { await lenh.xongMaMoi(); bao("Mã khôi phục mới đã có hiệu lực"); dong(); } } catch (e) { setLoi(chuLoi(e)); }
    setDang(false);
  }
  return <Hop lop="hep" ten="Mã khôi phục mới" dong={dong} gui={gui} loi={loi} chan={<button className="chinh" disabled={dang || (!!ma && !daGhi)}>{ma ? "Dùng mã này" : "Tạo mã"}</button>}>
    {!ma ? <><p>Mã khôi phục mở được sổ khi quên mật khẩu chính. Tạo mã mới thì mã cũ hết hiệu lực.</p><Truong ten="Mật khẩu chính">{(t) => <OKin t={t} autoFocus gia={mk} doi={(v) => { setMk(v); setLoi(null); }} />}</Truong><p className="nhat">{CU}</p></>
      : <><p>Chép mã này ra giấy, cất nơi an toàn. Đóng lúc này thì mã cũ vẫn dùng như trước.</p><p className="ma-giay kin">{ma}</p><label className="tick"><input type="checkbox" checked={daGhi} onChange={(e) => setDaGhi(e.target.checked)} /> Tôi đã ghi mã ra giấy</label></>}
  </Hop>;
}

export function HopExcel({ dong }: { dong: () => void }) {
  const { bao } = dung();
  const [kem, setKem] = useState(false), [mk, setMk] = useState(""), [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false);
  async function gui() {
    if (kem && !mk) return setLoi("Hãy nhập mật khẩu chính.");
    setDang(true); setLoi(null);
    try {
      const trang: TrangExcel[] = CAC_LOAI.map((l) => ({ loai: l, ten: TEN_TRANG[l], cot: oCua(l).map((o) => [o.k, o.ten]) }));
      const r = await lenh.xuatExcel(trang, kem ? mk : null);
      if (r) { bao(`Đã xuất ${r.so} hồ sơ ra ${r.ten}`); return dong(); }
    } catch (e) { setLoi(chuLoi(e)); }
    setDang(false);
  }
  return <Hop lop="hep" ten="Xuất ra Excel" dong={dong} gui={gui} loi={loi} chan={<button className="chinh" disabled={dang}>{dang ? "Đang xuất…" : "Chọn chỗ lưu"}</button>}>
    <p>Mỗi loại hồ sơ một trang tính. Không có mật khẩu, khoá 2FA và mã khôi phục, trừ khi bạn chọn bên dưới.</p>
    <label className="tick"><input type="checkbox" checked={kem} onChange={(e) => { setKem(e.target.checked); setMk(""); setLoi(null); }} /> Kèm mật khẩu, khoá 2FA và mã khôi phục</label>
    {kem && <><p className="canh-bao">Tệp Excel không được mã hoá. Ai mở được tệp cũng đọc được mọi mật khẩu, nên dùng xong hãy xoá.</p><Truong ten="Mật khẩu chính">{(t) => <OKin t={t} autoFocus gia={mk} doi={(v) => { setMk(v); setLoi(null); }} />}</Truong></>}
  </Hop>;
}
