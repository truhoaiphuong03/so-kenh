import { createContext, useContext, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent as PhimReact, type ReactNode } from "react";
import { lenh, type BanGhi, type DoiKhoa, type Loai, type MaMoi, type TrangThai } from "./lenh";
import { Bieu } from "./bieu";
import { boDau, doanSang, tenCua, tenO, TEN_LOAI, TRANG_THAI, type DungBoi, type O, type So } from "./loai";

export type Trang = "tong_quan" | "tk" | "mail" | "may_ip" | "otp" | "lich_su" | "cai_dat";
/** `tt` = trạng thái, `loc` = một điều kiện trong LOC, `loai` = máy hay IP (hai bảng chung một trang). */
export type LocBang = { tt?: string; loc?: string; loai?: Loai };
/** Mã tự về từ các Gmail đã kết nối, mới nhất đứng đầu; `loi` = Gmail nào đang không đọc được. */
export type CanhMa = { ds: MaMoi[]; loi: { id: string; chu: string }[] };
export type Ung = {
  canhMa: CanhMa;
  so: So; dungBoi: DungBoi; tt: TrangThai; nap: () => Promise<void>; napTT: () => Promise<void>;
  chonId: string | null; chon: (id: string | null) => void; ganDay: string[];
  sua: (loai: Loai, id?: string) => void; suaNhieu: (ids: string[]) => void; nhap: (l?: Loai) => void;
  /** Xoá có Hoàn tác; hỏi lại khi còn kênh đang dùng. */
  xoa: (ids: string[]) => void;
  di: (t: Trang, loc?: LocBang) => void; choMa: (id: string, kp?: boolean) => void;
  /** `nhe` = tin phụ, không được đè lên thông báo đang có nút. */
  bao: (chu: string, viec?: { ten: string; lam: () => void }, nhe?: boolean) => void;
  /** Chạy một việc; lỗi thì báo ở dưới màn hình. Trả về true nếu xong. */
  lam: (f: () => Promise<unknown>, xong?: string) => Promise<boolean>;
  dongBo: { luc: number | null; loi: string | null; dang: boolean; lech: number }; dongBoNgay: () => Promise<void>;
};
export const UngCtx = createContext<Ung>(null!);
export const dung = () => useContext(UngCtx);
export const chuLoi = (e: unknown) => { const s = String(e instanceof Error ? e.message : e); return s.charAt(0).toUpperCase() + s.slice(1); };
export const thuong = (s: string) => (/^\p{Lu}{2}/u.test(s) ? s : s.charAt(0).toLowerCase() + s.slice(1)); // giữ nguyên “IP”, “ID”
const soSanh = new Intl.Collator("vi", { numeric: true, sensitivity: "base" });
export const theoTen = (a: BanGhi, b: BanGhi) => soSanh.compare(tenCua(a).replace(/^@/, ""), tenCua(b).replace(/^@/, ""));
export const soChu = (a: string, b: string) => soSanh.compare(a, b);
/** Đang gõ dấu tiếng Việt: phím Enter, Esc, mũi tên lúc này là của bộ gõ. */
export const dangGoDau = (e: PhimReact | KeyboardEvent) => ("nativeEvent" in e ? e.nativeEvent : e).isComposing || e.keyCode === 229;

/** Máy kia vừa đổi khoá: nói rõ cái nào, vì lần sau mở máy này phải dùng cái mới. */
export const chuDoiKhoa = (k: DoiKhoa) => k.doi_mk ? `Mật khẩu chính${k.doi_ma ? " và mã khôi phục" : ""} vừa được đổi ở máy kia. Từ giờ máy này cũng dùng cái mới.` : k.doi_ma ? "Mã khôi phục vừa được tạo mới ở máy kia. Mã cũ không dùng được nữa." : "";
/** Đồng hồ sai làm lẫn thứ tự sửa giữa hai máy. */
export const chuLech = (p: number) => p ? `Đồng hồ máy này ${p > 0 ? "nhanh" : "chậm"} ${Math.abs(p) >= 120 ? `${Math.round(Math.abs(p) / 60)} giờ` : `${Math.abs(p)} phút`}. Hãy bật chỉnh giờ tự động.` : "";

/** Chép một ô của hồ sơ; ô bí mật đi thẳng từ lõi vào bộ nhớ tạm. */
export function useChep() {
  const { lam } = dung();
  return (b: BanGhi, o: string) => {
    const kin = !(o in b.o), ten = o === "ma_2fa" ? "mã 2FA" : thuong(tenO(b.loai as Loai, o));
    void lam(() => (kin ? lenh.chepBiMat(b.id, o) : lenh.chep(b.o[o])), `Đã chép ${ten}${kin ? ", tự xoá sau 30 giây" : ""}`);
  };
}
/** Xuất tệp sổ .sokenh; nhớ ngày xuất để Tổng quan biết lúc nào cần nhắc. */
export function useXuatSo() {
  const { lam, bao } = dung();
  return () => lam(async () => { const t = await lenh.xuatSo(); if (t) { nhoMay.ghi("xuat_luc", Date.now()); bao(`Đã xuất ${t}. Nếu lưu ra USB, hãy bấm Đẩy ổ trước khi rút.`); } });
}

/** Lựa chọn riêng của máy này (màu, giờ tự khoá, mục mở gần đây). Không chứa bí mật. */
export const nhoMay = {
  doc<T>(k: string, macDinh: T): T { try { const s = localStorage.getItem(k); return s === null ? macDinh : (JSON.parse(s) as T); } catch { return macDinh; } },
  ghi(k: string, v: unknown) { try { localStorage.setItem(k, JSON.stringify(v)); } catch { /* hết chỗ thì thôi */ } },
};
export type Mau = "may" | "sang" | "toi";
export function apMau(m: Mau) { document.documentElement.dataset.mau = m; void lenh.datMau(m).catch(() => {}); }

type ThuocTinh = { id: string; "aria-describedby"?: string; "aria-invalid"?: true };
/** Ảnh đại diện của kênh; chưa có thì hiện chữ đầu của tên. Chỉ để trang trí, tên luôn đứng cạnh. */
export const Anh = ({ src, ten, co }: { src?: string | null; ten: string; co: number }) => src ? <img className="anh" src={src} alt="" width={co} height={co} />
  : <span className="anh" aria-hidden="true" style={{ width: co, height: co, fontSize: co * 0.45 }}>{([...ten.replace(/^@/, "").trim()][0] ?? "").toUpperCase()}</span>;
export function Truong({ ten, goiY, loi, rong, children }: { ten: string; goiY?: ReactNode; loi?: string; rong?: boolean; children: (t: ThuocTinh) => ReactNode }) {
  const id = useId(), phu = goiY || loi;
  return <div className={"truong" + (rong ? " rong-ca" : "")}>
    <label htmlFor={id}>{ten}</label>
    {children({ id, "aria-describedby": phu ? id + "g" : undefined, "aria-invalid": loi ? true : undefined })}
    {phu && <small id={id + "g"} className={loi ? "do" : ""}>{loi ?? goiY}</small>}
  </div>;
}
const TAT_SUA = { autoComplete: "off", autoCorrect: "off", autoCapitalize: "none", spellCheck: false };

/** Ô nhập theo kiểu của ô hồ sơ (trừ ô bí mật). `giu` = để trống là giữ nguyên, dùng khi sửa nhiều hồ sơ. */
export function ONhap({ t, o, gia, doi, giu, autoFocus }: { t: ThuocTinh; o: O; gia: string; doi: (v: string, id?: string) => void; giu?: boolean; autoFocus?: boolean }) {
  const c = { ...t, name: o.k, value: gia, autoFocus, placeholder: giu ? "Giữ nguyên" : o.goi_y, onChange: (e: { target: { value: string } }) => doi(e.target.value) };
  if (o.kieu === "dai") return <textarea {...c} rows={3} />;
  if (o.kieu === "chon") return <select {...c}>{giu && <option value="">Giữ nguyên</option>}{Object.entries(TRANG_THAI).map(([k, x]) => <option key={k} value={k}>{x}</option>)}</select>;
  if (o.kieu === "ngay") return <input {...c} type="date" min="2000-01-01" max="2099-12-31" />;
  if (o.kieu === "noi") return <OChon t={t} o={o} gia={gia} doi={doi} goiY={giu ? "Giữ nguyên" : "Chọn, hoặc gõ tên mới"} />;
  return <input {...c} {...(["ten", "noi_mua", "nhom", "vi_tri"].includes(o.k) ? { autoComplete: "off" } : TAT_SUA)} inputMode={o.kieu === "tien" ? "numeric" : undefined} />;
}

/** Ô chọn mail, máy, IP: gõ để lọc, thấy ngay cái nào còn trống; gõ tên lạ thì sẽ tạo mới.
 * Chọn trong danh sách thì trả kèm mã hồ sơ, để hai hồ sơ trùng tên không bị nối nhầm. */
function OChon({ t, o, gia, doi, goiY }: { t: ThuocTinh; o: O; gia: string; doi: (v: string, id?: string) => void; goiY: string }) {
  const { so, dungBoi } = dung(), loai = o.noi!;
  const [mo, setMo] = useState(false), [vt, setVt] = useState(-1), [daGo, setDaGo] = useState(false);
  const ds = useMemo(() => {
    const tu = daGo ? boDau(gia.trim()).split(/\s+/).filter(Boolean) : [];
    const x = [...so.values()].filter((b) => b.loai === loai && !b.xoa && (!tu.length || tu.every((k) => boDau([b.o.ten, b.o.dia_chi, b.o.ma_may].join(" ")).includes(k))));
    // Mail đăng nhập thường dùng riêng cho một kênh, nên mail còn trống đứng trước.
    return x.sort((a, b) => (o.k === "mail" ? Math.min(dungBoi(a.id).length, 1) - Math.min(dungBoi(b.id).length, 1) : 0) || theoTen(a, b)).slice(0, 60);
  }, [so, loai, gia, daGo, dungBoi, o.k]);
  const hien = mo && ds.length > 0, lay = (b: BanGhi) => { doi(tenCua(b), b.id); setMo(false); setVt(-1); setDaGo(false); };
  const phim = (e: PhimReact<HTMLInputElement>) => {
    if (dangGoDau(e)) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); if (!hien) { setMo(true); return; } setVt((v) => (v + (e.key === "ArrowDown" ? 1 : ds.length + (v < 0 ? 0 : -1))) % ds.length); }
    else if (e.key === "Enter" && hien && vt >= 0) { e.preventDefault(); lay(ds[vt]); }
    else if (e.key === "Escape" && hien) { e.preventDefault(); e.stopPropagation(); setMo(false); setVt(-1); }
  };
  return <div className="o-chon">
    <input {...t} {...TAT_SUA} role="combobox" aria-expanded={hien} aria-controls={t.id + "l"} aria-autocomplete="list" aria-activedescendant={hien && vt >= 0 ? `${t.id}l${vt}` : undefined}
      name={o.k} value={gia} placeholder={goiY} onChange={(e) => { doi(e.target.value); setDaGo(true); setMo(true); setVt(-1); }} onKeyDown={phim} onClick={() => setMo(true)} onBlur={() => { setMo(false); setVt(-1); setDaGo(false); }} />
    <ul id={t.id + "l"} role="listbox" ref={(e) => { if (!e || !hien) return; const n = e.closest(".noi-dung")?.getBoundingClientRect(), i = e.parentElement!.getBoundingClientRect(); if (n) e.classList.toggle("len", n.bottom - i.bottom < Math.min(216, e.scrollHeight) && i.top - n.top > n.bottom - i.bottom); }} aria-label={`${o.ten} có trong sổ`} hidden={!hien}>{hien && ds.map((b, i) => <li key={b.id} id={`${t.id}l${i}`} role="option" aria-selected={i === vt} ref={i === vt ? (e) => e?.scrollIntoView({ block: "nearest" }) : undefined}
      onMouseDown={(e) => { e.preventDefault(); lay(b); }}><span className="cat">{tenCua(b)}{b.o.ten && (b.o.ma_may || b.o.dia_chi) && <span className="nhat"> {b.o.ma_may || b.o.dia_chi}</span>}</span><span className="nhat">{dungBoi(b.id).length ? `${dungBoi(b.id).length} kênh` : "còn trống"}</span></li>)}</ul>
  </div>;
}

/** Ô mật khẩu có nút xem. */
export function OKin({ t, gia, doi, autoFocus, moi, khoa, goiY }: { t: ThuocTinh; gia: string; doi: (v: string) => void; autoFocus?: boolean; moi?: boolean; khoa?: boolean; goiY?: string }) {
  const [hien, setHien] = useState(false);
  return <div className="o-kin"><input {...t} {...TAT_SUA} autoFocus={autoFocus} type={hien ? "text" : "password"} autoComplete={moi ? "new-password" : "off"} disabled={khoa} placeholder={goiY} value={gia} onChange={(e) => doi(e.target.value)} />
    {gia && <button type="button" className="vuong" aria-label={hien ? "Ẩn chữ đang gõ" : "Xem chữ đang gõ"} title={hien ? "Ẩn" : "Xem"} onClick={() => setHien(!hien)}><Bieu ten={hien ? "an" : "xem"} /></button>}</div>;
}

/** Ngày gõ dở thì trình duyệt trả về ô rỗng; lưu luôn là mất ngày mà không ai biết. */
export const ngayDo = (f: HTMLFormElement | null) => [...(f?.querySelectorAll<HTMLInputElement>("input[type=date]") ?? [])].some((i) => i.validity.badInput) ? "Có ô ngày chưa đủ hoặc không có thật. Hãy ghi cả ngày, tháng, năm." : "";

/** Hộp thoại gốc của trình duyệt. `ban` = đang sửa dở: Esc lần đầu chỉ hỏi lại. */
export function Hop({ ten, lop = "", ban = false, khongDong = false, dong, gui, chan, loi, children }: { ten: string; lop?: string; ban?: boolean; khongDong?: boolean; dong: () => void; gui: () => void; chan: ReactNode; loi?: string | null; children: ReactNode }) {
  const r = useRef<HTMLDialogElement>(null), id = useId();
  const [hoi, setHoi] = useState(false), [saiNgay, setSaiNgay] = useState("");
  useEffect(() => { if (!ban) setHoi(false); }, [ban]);
  const roi = useRef(false);
  // autoFocus của React chạy trước showModal nên không ăn; đặt con trỏ vào ô đầu tiên ở đây.
  // useLayoutEffect: phải đóng hộp trước khi nó rời trang thì trình duyệt mới trả con trỏ về nút đã mở hộp.
  useLayoutEffect(() => { const d = r.current!; roi.current = false; if (!d.open) d.showModal(); d.querySelector<HTMLElement>(".noi-dung :is(input:not([type=checkbox]), textarea, select):not(:disabled)")?.focus(); return () => { roi.current = true; d.close(); }; }, []);
  const thoat = () => { if (khongDong) return; if (ban && !hoi) setHoi(true); else dong(); };
  return <dialog ref={r} className={lop} aria-labelledby={id} onCancel={(e) => { if (e.target !== r.current) return; e.preventDefault(); thoat(); }}
    // Bấm Esc liền hai lần thì trình duyệt tự đóng hộp, bỏ qua cả câu hỏi lại.
    onClose={(e) => { if (e.target !== r.current || roi.current) return; if (khongDong || ban) { r.current!.showModal(); setHoi(ban && !khongDong); } else dong(); }}>
    <form onInput={() => { setHoi(false); setSaiNgay(""); }} onSubmit={(e) => { e.preventDefault(); const l = ngayDo(e.currentTarget); setSaiNgay(l); if (!l) gui(); }} noValidate>
      <h1 id={id}>{ten}</h1>
      <div className="noi-dung">{children}</div>
      <footer>
        <span className={"bao" + (loi || saiNgay || hoi ? " do" : "")} role="alert" id={id + "b"}>{(saiNgay || loi) ?? (hoi ? "Có thay đổi chưa lưu." : "")}</span>
        {hoi && <button type="button" className="nguy" autoFocus aria-describedby={id + "b"} onClick={dong}>Bỏ thay đổi</button>}
        {!khongDong && <button type="button" onClick={thoat}>Đóng</button>}{chan}
      </footer>
    </form>
  </dialog>;
}

export function Sang({ chu, tim }: { chu: string; tim: string }) {
  const doan = tim ? doanSang(chu, tim) : [];
  if (!doan.length) return <>{chu}</>;
  return <>{doan.map(([a, b], i) => <span key={a}>{chu.slice(i ? doan[i - 1][1] : 0, a)}<mark>{chu.slice(a, b)}</mark></span>)}{chu.slice(doan.at(-1)![1])}</>;
}

export function TrangThaiChu({ k }: { k?: string }) { const x = k && TRANG_THAI[k] ? k : "dang_dung"; return <span className={"tt " + x}>{TRANG_THAI[x]}</span>; }
/** Một ô mực; màu theo tình trạng. */
export const OMuc = ({ m }: { m: string }) => <i className={"o-muc " + m} aria-hidden="true" />;
export const demLoai = (n: number, l: Loai) => `${n} ${TEN_LOAI[l]}`;
