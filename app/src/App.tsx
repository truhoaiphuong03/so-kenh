import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { lenh, type BanGhi, type Loai, type TrangThai } from "./lenh";
import { chuLoi, Hop, UngCtx, type LocBang, type Trang, type Ung } from "./chung";
import { Cua } from "./man/Cua";
import { TongQuan } from "./man/TongQuan";
import { KetQuaTim, TrangDS } from "./man/Bang";
import { HoSo } from "./man/HoSo";
import { BieuMau } from "./man/BieuMau";
import { LayMa } from "./man/LayMa";
import { LichSu } from "./man/LichSu";
import { CaiDat } from "./man/CaiDat";
import { Nhap } from "./man/Nhap";

export function App() {
  const [tt, setTT] = useState<TrangThai | null>(null), [loi, setLoi] = useState("");
  const [nhoHong, setNhoHong] = useState(false), daMo = useRef(false);
  const napTT = useCallback(() => lenh.trangThai().then(setTT, (e) => setLoi(chuLoi(e))), []);
  // Mở app thì tự mở sổ nếu máy đã nhớ; chỉ thử một lần, hỏng thì hỏi mật khẩu chính.
  useEffect(() => {
    if (daMo.current) return; daMo.current = true;
    void (async () => {
      try { const t = await lenh.trangThai(); if (t.co_kho && !t.dang_mo && t.tu_mo) await lenh.moNho().catch(() => setNhoHong(true)); } catch { /* napTT báo lỗi */ }
      await napTT();
    })();
  }, [napTT]);
  if (loi) return <div className="cua"><main><h1>Không mở được app</h1><p className="do">{loi}</p></main></div>;
  if (!tt) return null;
  return tt.dang_mo ? <TrongSo tt={tt} napTT={napTT} /> : <Cua key={String(tt.co_kho)} tt={tt} nhoHong={nhoHong} xong={() => { setNhoHong(false); void napTT(); }} />;
}

const MUC: [Trang, string][] = [["tong_quan", "Tổng quan"], ["tk", "TikTok"], ["mail", "Mail"], ["may_ip", "Máy và IP"], ["otp", "Lấy mã"], ["lich_su", "Lịch sử"], ["cai_dat", "Cài đặt"]];
const TU_KHOA = 10 * 60_000;

function TrongSo({ tt, napTT }: { tt: TrangThai; napTT: () => Promise<void> }) {
  const [ds, setDs] = useState<BanGhi[] | null>(null);
  const [trang, setTrang] = useState<Trang>("tong_quan"), [loc, setLoc] = useState<LocBang>({}), [chonId, setChon] = useState<string | null>(null), [tim, setTim] = useState("");
  const [mau, setMau] = useState<{ loai: Loai; id?: string; dien?: Record<string, string> } | null>(null), [nhapLoai, setNhap] = useState<Loai | null>(null);
  const [cho, setCho] = useState<{ id: string; lan: number } | null>(null);
  const [thongBao, setThongBao] = useState<{ chu: string; viec?: { ten: string; lam: () => void } } | null>(null);
  const [dongBo, setDB] = useState<Ung["dongBo"]>({ luc: null, loi: null, dang: false });
  const [banMoi, setBanMoi] = useState<{ ban: string; noi_dung: string | null } | null>(null), [hopBan, setHopBan] = useState(false);
  const oTim = useRef<HTMLInputElement>(null), dangDB = useRef(false), hen = useRef<number>(undefined);

  const bao = useCallback<Ung["bao"]>((chu, viec) => { clearTimeout(hen.current); setThongBao({ chu, viec }); hen.current = window.setTimeout(() => setThongBao(null), viec ? 9000 : 3500); }, []);
  const nap = useCallback(async () => { try { setDs(await lenh.danhSach()); } catch (e) { bao(chuLoi(e)); void napTT(); } }, [bao, napTT]);
  const lam = useCallback<Ung["lam"]>(async (f, xong) => { try { await f(); if (xong) bao(xong); return true; } catch (e) { bao(chuLoi(e)); return false; } }, [bao]);
  useEffect(() => { void nap(); }, [nap]);

  // Đồng bộ: lúc mở, mỗi 30 giây, và khi bấm.
  const dongBoNgay = useCallback(async () => {
    if (dangDB.current) return;
    dangDB.current = true; setDB((d) => ({ ...d, dang: true }));
    try { await lenh.dongBo(); setDB({ luc: Date.now(), loi: null, dang: false }); await nap(); } catch (e) { setDB((d) => ({ ...d, loi: chuLoi(e), dang: false })); }
    dangDB.current = false;
  }, [nap]);
  useEffect(() => { if (!tt.google) return; void dongBoNgay(); const t = setInterval(dongBoNgay, 30_000); return () => clearInterval(t); }, [tt.google, dongBoNgay]);

  // Tìm bản mới lúc mở và mỗi giờ; lỗi mạng thì im lặng, muốn biết thì bấm ở Cài đặt.
  // Có bản mới thì tự mở bảng cập nhật, mỗi bản một lần; đang dở hộp khác thì chỉ hiện nút vàng.
  const daHien = useRef("");
  const kiemBan = useCallback(async () => { try { const b = await lenh.kiemCapNhat(); setBanMoi(b); if (b && daHien.current !== b.ban && !document.querySelector("dialog[open]")) { daHien.current = b.ban; setHopBan(true); } return b ? `Có bản ${b.ban}.` : "Đang dùng bản mới nhất."; } catch { return "Chưa kiểm được: không có mạng, hoặc kênh phát hành chưa mở."; } }, []);
  useEffect(() => { void kiemBan(); const t = setInterval(kiemBan, 3600_000); return () => clearInterval(t); }, [kiemBan]);

  const khoa = useCallback(async (tay: boolean) => { try { await lenh.khoaKho(tay); } finally { await napTT(); } }, [napTT]);
  useEffect(() => {
    // So bằng giờ thật: máy ngủ dậy thì khoá ngay, không đợi đủ 10 phút đếm lại.
    let cuoi = Date.now();
    const cham = () => { if (Date.now() - cuoi < TU_KHOA) cuoi = Date.now(); };
    const su = ["pointerdown", "pointermove", "keydown", "wheel"] as const;
    su.forEach((s) => addEventListener(s, cham, { passive: true }));
    const t = setInterval(() => { if (Date.now() - cuoi >= TU_KHOA) void khoa(false); }, 5000);
    return () => { su.forEach((s) => removeEventListener(s, cham)); clearInterval(t); };
  }, [khoa]);
  useEffect(() => {
    const f = (e: KeyboardEvent) => {
      if (document.querySelector("dialog[open]")) return;
      if ((e.metaKey || e.ctrlKey) && (e.key === "k" || e.key === "f")) { e.preventDefault(); oTim.current?.select(); oTim.current?.focus(); }
      else if (e.key === "Escape" && !e.isComposing && e.keyCode !== 229) { if (document.activeElement === oTim.current && oTim.current?.value) setTim(""); else setChon(null); }
    };
    addEventListener("keydown", f); return () => removeEventListener("keydown", f);
  }, []);

  const so = useMemo(() => new Map((ds ?? []).map((b) => [b.id, b])), [ds]);
  if (!ds) return null;
  const di: Ung["di"] = (t, l = {}) => { setTrang(t); setLoc(l); setTim(""); setChon(null); setCho(null); };
  const ung: Ung = { so, tt, nap, napTT, bao, lam, di, dongBo, dongBoNgay, chon: setChon, sua: (loai, id, dien) => setMau({ loai, id, dien }), nhap: (l = "tk") => setNhap(l), choMa: (id) => { di("otp"); setCho({ id, lan: Date.now() }); } };
  const dem = (l: Loai) => ds.filter((b) => b.loai === l && !b.xoa).length;
  const soLuong: Partial<Record<Trang, number>> = { tk: dem("tk"), mail: dem("mail"), may_ip: dem("may") + dem("ip") };
  const chon = chonId ? so.get(chonId) : undefined;
  return <UngCtx value={ung}>
    <div className="khung">
      <div className="gay">
        <div className="ten-app">Sổ Kênh</div>
        <nav aria-label="Các trang">{MUC.map(([k, ten]) => <button key={k} aria-current={trang === k && !tim ? "page" : undefined} onClick={() => di(k)}>{ten}{soLuong[k] !== undefined && <span className="nhat so">{soLuong[k]}</span>}</button>)}</nav>
        <div className="cuoi">
          {banMoi && <button className="co-ban" onClick={() => setHopBan(true)}>Có bản {banMoi.ban}</button>}
          <span className={dongBo.loi ? "do" : "nhat"}>{!tt.google ? "Chỉ lưu trên máy này" : dongBo.loi ? "Chưa đồng bộ được" : dongBo.luc ? `Đồng bộ lúc ${new Date(dongBo.luc).toLocaleTimeString("vi-VN", { hour: "2-digit", minute: "2-digit" })}` : "Đang đồng bộ…"}</span>
          <button onClick={() => khoa(true)}>Khoá sổ</button>
        </div>
      </div>
      <main className="trang">
        <div className="thanh"><search><input ref={oTim} type="search" aria-label="Tìm trong sổ" placeholder="Tìm kênh, mail, mã máy, tên IP, ghi chú" value={tim} onChange={(e) => { setTim(e.target.value); setChon(null); }} autoComplete="off" autoCorrect="off" spellCheck={false} /></search>
          <button className="chinh day" onClick={() => setMau({ loai: "tk" })}>Thêm kênh</button></div>
        <div className={"ruot" + (chon ? " mo" : "")}>
          <div className="cuon" key={tim ? "tim" : trang}>
            {tim.trim() ? <KetQuaTim tim={tim} chonId={chonId} />
              : trang === "tong_quan" ? <TongQuan />
              : trang === "tk" || trang === "mail" ? <TrangDS key={trang} loai={trang} chonId={chonId} loc={loc} setLoc={setLoc} />
              : trang === "may_ip" ? <><div className="dau"><h1>Máy và IP</h1></div>{!loc.thieu && <TrangDS loai="may" chonId={chonId} loc={{}} setLoc={setLoc} />}<TrangDS loai="ip" chonId={chonId} loc={loc} setLoc={setLoc} /></>
              : trang === "otp" ? <LayMa batDau={cho} /> : trang === "lich_su" ? <LichSu /> : <CaiDat kiemBan={kiemBan} />}
          </div>
          {chon && <HoSo key={chon.id} b={chon} />}
        </div>
      </main>
    </div>
    {mau && <BieuMau {...mau} dong={() => setMau(null)} />}
    {nhapLoai && <Nhap loaiDau={nhapLoai} dong={() => setNhap(null)} />}
    {hopBan && banMoi && <HopBan b={banMoi} dong={() => setHopBan(false)} />}
    <div className="bao-duoi" role="status">{thongBao && <><span>{thongBao.chu}</span>{thongBao.viec && <button onClick={() => { const v = thongBao.viec!; setThongBao(null); v.lam(); }}>{thongBao.viec.ten}</button>}</>}</div>
  </UngCtx>;
}

function HopBan({ b, dong }: { b: { ban: string; noi_dung: string | null }; dong: () => void }) {
  const [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false);
  return <Hop lop="hep" ten={`Có bản mới ${b.ban}`} dong={() => { if (!dang) dong(); }} loi={loi} gui={async () => { setDang(true); setLoi(null); try { await lenh.capNhat(); } catch (e) { setLoi(chuLoi(e)); setDang(false); } }} chan={<button className="chinh" disabled={dang}>{dang ? "Đang tải và cài…" : "Cập nhật"}</button>}>
    {b.noi_dung && <p style={{ whiteSpace: "pre-wrap" }}>{b.noi_dung}</p>}<p>{dang ? "Đang cài, đừng tắt máy. App sẽ tự đóng rồi mở lại." : "App sẽ sao lưu sổ, cài bản mới rồi tự đóng và mở lại. Mở lại xong có thể cần nhập mật khẩu chính một lần."}</p></Hop>;
}
