import { createContext, useContext, useEffect, useId, useRef, useState, type ReactNode } from "react";
import type { BanGhi, Loai, TrangThai } from "./lenh";
import type { So } from "./loai";

export type Trang = "tong_quan" | "tk" | "mail" | "may_ip" | "otp" | "lich_su" | "cai_dat";
export type LocBang = { tt?: string; thieu?: string };
export type Ung = {
  so: So; tt: TrangThai; nap: () => Promise<void>; napTT: () => Promise<void>;
  chon: (id: string | null) => void; sua: (loai: Loai, id?: string, dien?: Record<string, string>) => void; nhap: (l?: Loai) => void;
  di: (t: Trang, loc?: LocBang) => void; choMa: (id: string) => void;
  bao: (chu: string, viec?: { ten: string; lam: () => void }) => void;
  /** Chạy một việc; lỗi thì báo ở dưới màn hình. Trả về true nếu xong. */
  lam: (f: () => Promise<unknown>, xong?: string) => Promise<boolean>;
  dongBo: { luc: number | null; loi: string | null; dang: boolean }; dongBoNgay: () => Promise<void>;
};
export const UngCtx = createContext<Ung>(null!);
export const dung = () => useContext(UngCtx);
export const chuLoi = (e: unknown) => { const s = String(e instanceof Error ? e.message : e); return s.charAt(0).toUpperCase() + s.slice(1); };
export const theoTen = (ten: (b: BanGhi) => string) => (a: BanGhi, b: BanGhi) => ten(a).localeCompare(ten(b), "vi", { numeric: true });

export function Truong({ ten, goiY, loi, rong, children }: { ten: string; goiY?: ReactNode; loi?: string; rong?: boolean; children: (t: { id: string; "aria-describedby"?: string; "aria-invalid"?: true }) => ReactNode }) {
  const id = useId(), phu = goiY || loi;
  return <div className={"truong" + (rong ? " rong-ca" : "")}>
    <label htmlFor={id}>{ten}</label>
    {children({ id, "aria-describedby": phu ? id + "g" : undefined, "aria-invalid": loi ? true : undefined })}
    {phu && <small id={id + "g"} className={loi ? "do" : ""}>{loi ?? goiY}</small>}
  </div>;
}

/** Hộp thoại gốc của trình duyệt. `ban` = đang sửa dở: Esc lần đầu chỉ hỏi lại. */
export function Hop({ ten, lop = "", ban = false, dong, gui, chan, loi, children }: { ten: string; lop?: string; ban?: boolean; dong: () => void; gui: () => void; chan: ReactNode; loi?: string | null; children: ReactNode }) {
  const r = useRef<HTMLDialogElement>(null), id = useId();
  const [hoi, setHoi] = useState(false);
  useEffect(() => { const d = r.current!; if (!d.open) d.showModal(); return () => d.close(); }, []);
  const thoat = () => (ban && !hoi ? setHoi(true) : dong());
  return <dialog ref={r} className={lop} aria-labelledby={id} onCancel={(e) => { if (e.target !== r.current) return; e.preventDefault(); thoat(); }}>
    <form onSubmit={(e) => { e.preventDefault(); gui(); }} noValidate>
      <h1 id={id}>{ten}</h1>
      <div className="noi-dung">{children}</div>
      <footer>
        <span className={"bao" + (loi || hoi ? " do" : "")} role="alert" id={id + "b"}>{loi ?? (hoi ? "Có thay đổi chưa lưu." : "")}</span>
        {hoi && <button type="button" className="nguy" autoFocus aria-describedby={id + "b"} onClick={dong}>Bỏ thay đổi</button>}
        <button type="button" onClick={thoat}>Đóng</button>{chan}
      </footer>
    </form>
  </dialog>;
}

export function Sang({ chu, tim }: { chu: string; tim: string }) {
  if (!tim) return <>{chu}</>;
  const i = chu.toLowerCase().indexOf(tim.toLowerCase());
  return i < 0 ? <>{chu}</> : <>{chu.slice(0, i)}<mark>{chu.slice(i, i + tim.length)}</mark>{chu.slice(i + tim.length)}</>;
}
