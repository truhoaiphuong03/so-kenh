import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { lenh, type BanGhi, type Loai, type TrangThai } from "./lenh";
import { chuDoiKhoa, chuLoi, dangGoDau, Hop, nhoMay, UngCtx, type CanhMa, type LocBang, type Trang, type Ung } from "./chung";
import { Bieu, type TenBieu } from "./bieu";
import { nguoc, tenCua, tenMailTam, TEN_LOAI } from "./loai";
import { Cua } from "./man/Cua";
import { TongQuan } from "./man/TongQuan";
import { KetQuaTim, TrangDS } from "./man/Bang";
import { HoSo } from "./man/HoSo";
import { BieuMau } from "./man/BieuMau";
import { SuaNhieu } from "./man/SuaNhieu";
import { LayMa } from "./man/LayMa";
import { LichSu } from "./man/LichSu";
import { CaiDat } from "./man/CaiDat";
import { Nhap } from "./man/Nhap";

export function App() {
  const [tt, setTT] = useState<TrangThai | null>(null), [loi, setLoi] = useState("");
  const [nhoHong, setNhoHong] = useState(false), daMo = useRef(false);
  const napTT = useCallback(() => lenh.trangThai().then((t) => { document.documentElement.dataset.he = t.he; setTT(t); }, (e) => setLoi(chuLoi(e))), []);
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

const MUC: [Trang, string, TenBieu][] = [["tong_quan", "Tổng quan", "o_ly"], ["tk", "Kênh TikTok", "kenh"], ["mail", "Mail", "mail"], ["may_ip", "Máy và IP", "may"], ["otp", "Lấy mã", "ma"], ["lich_su", "Lịch sử", "lich_su"], ["cai_dat", "Cài đặt", "cai_dat"]];
const coHop = () => !!document.querySelector("dialog[open]");
type TB = { chu: string; viec?: { ten: string; lam: () => void } };
type Ban = { ban: string; noi_dung: string | null };

function TrongSo({ tt, napTT }: { tt: TrangThai; napTT: () => Promise<void> }) {
  const [ds, setDs] = useState<BanGhi[] | null>(null), jsonCu = useRef("");
  const [noi, setNoi] = useState<{ trang: Trang; loc: LocBang; lan: number }>({ trang: "tong_quan", loc: {}, lan: 0 }), { trang } = noi;
  const [chonId, setChonId] = useState<string | null>(null), [tim, setTim] = useState(""), [ganDay, setGanDay] = useState<string[]>(() => nhoMay.doc("gan_day", []));
  const [mau, setMau] = useState<{ loai: Loai; id?: string } | null>(null), [nhapLoai, setNhap] = useState<Loai | null>(null), [nhieu, setNhieu] = useState<string[] | null>(null), [hoiXoa, setHoiXoa] = useState<string[] | null>(null);
  const [cho, setCho] = useState<{ id: string; lan: number; kp?: boolean } | null>(null);
  const [thongBao, setThongBao] = useState<TB | null>(null);
  const [dongBo, setDB] = useState<Ung["dongBo"]>({ luc: null, loi: null, dang: false, lech: 0 });
  const [banMoi, setBanMoi] = useState<Ban | null>(null), [hopBan, setHopBan] = useState(false);
  const [canhMa, setCanhMa] = useState<CanhMa>({ ds: [], loi: [] }), [chuaXem, setChuaXem] = useState(0);
  const oTim = useRef<HTMLInputElement>(null), dangDB = useRef(false);

  const bao = useCallback<Ung["bao"]>((chu, viec, nhe) => setThongBao((c) => (nhe && c?.viec ? c : { chu, viec })), []);
  // Không có gì đổi thì giữ nguyên dữ liệu cũ, để các màn khỏi vẽ và tải lại mỗi 30 giây.
  const nap = useCallback(async () => { try { const x = await lenh.danhSach(), j = JSON.stringify(x); if (j !== jsonCu.current) { jsonCu.current = j; setDs(x); } } catch (e) { bao(chuLoi(e)); void napTT(); } }, [bao, napTT]);
  const lam = useCallback<Ung["lam"]>(async (f, xong) => { try { await f(); if (xong) bao(xong); return true; } catch (e) { bao(chuLoi(e)); return false; } }, [bao]);
  useEffect(() => { void nap(); }, [nap]);

  // Đồng bộ: lúc mở, mỗi 30 giây, và khi bấm.
  const dongBoNgay = useCallback(async () => {
    if (dangDB.current) return;
    dangDB.current = true; setDB((d) => ({ ...d, dang: true }));
    try { const k = await lenh.dongBo(); setDB({ luc: Date.now(), loi: null, dang: false, lech: k.lech_phut }); if (chuDoiKhoa(k)) bao(chuDoiKhoa(k)); await nap(); } catch (e) { setDB((d) => ({ ...d, loi: chuLoi(e), dang: false })); }
    dangDB.current = false;
  }, [nap, bao]);
  useEffect(() => { if (!tt.google) return; void dongBoNgay(); const t = setInterval(dongBoNgay, 30_000); return () => clearInterval(t); }, [tt.google, dongBoNgay]);

  // Tìm bản mới lúc mở, mỗi 5 phút, và khi quay lại cửa sổ app (cách lần trước hơn 1 phút); tự kiểm thì lỗi mạng im lặng.
  // Có bản mới thì tự mở bảng cập nhật, mỗi bản một lần; đang dở hộp khác thì chỉ hiện nút vàng.
  const daHien = useRef("");
  const lanKiem = useRef(0);
  const kiemBan = useCallback(async (tay = false) => {
    lanKiem.current = Date.now();
    try {
      const b = await lenh.kiemCapNhat(); setBanMoi(b);
      if (b && (tay || (daHien.current !== b.ban && !coHop()))) { daHien.current = b.ban; setHopBan(true); }
      return b ? `Có bản mới ${b.ban}.` : "Đang dùng bản mới nhất.";
    } catch { return "Chưa kiểm được bản mới. Hãy xem lại mạng rồi thử lại."; }
  }, []);
  useEffect(() => { void kiemBan(); const t = setInterval(() => void kiemBan(), 300_000), ve = () => { if (Date.now() - lanKiem.current > 60_000) void kiemBan(); }; addEventListener("focus", ve); return () => { clearInterval(t); removeEventListener("focus", ve); }; }, [kiemBan]);

  const khoa = useCallback(async (tay: boolean) => { try { await lenh.khoaKho(tay); } finally { await napTT(); } }, [napTT]);
  useEffect(() => {
    // So bằng giờ thật: máy ngủ dậy thì khoá ngay, không đợi đếm lại từ đầu.
    let cuoi = Date.now();
    const han = () => { const p = nhoMay.doc("tu_khoa", 10); return p ? p * 60_000 : Infinity; };
    const kiem = () => { if (Date.now() - cuoi >= han()) void khoa(false); };
    const cham = () => { if (Date.now() - cuoi < han()) cuoi = Date.now(); };
    const su = ["pointerdown", "pointermove", "keydown", "wheel"] as const;
    su.forEach((s) => addEventListener(s, cham, { passive: true })); addEventListener("focus", kiem); document.addEventListener("visibilitychange", kiem);
    const t = setInterval(kiem, 5000);
    return () => { su.forEach((s) => removeEventListener(s, cham)); removeEventListener("focus", kiem); document.removeEventListener("visibilitychange", kiem); clearInterval(t); };
  }, [khoa]);

  const chon = useCallback((id: string | null) => setChonId((cu) => {
    // Đóng hồ sơ thì trả con trỏ về đúng dòng đã mở.
    if (!id && cu) requestAnimationFrame(() => { if (!coHop()) document.querySelector<HTMLElement>(`[data-dong="${cu}"]`)?.focus(); });
    return id;
  }), []);
  useEffect(() => { if (chonId) setGanDay((g) => { const m = [chonId, ...g.filter((x) => x !== chonId)].slice(0, 8); nhoMay.ghi("gan_day", m); return m; }); }, [chonId]);
  const di = useCallback<Ung["di"]>((t, loc = {}) => { setNoi((n) => ({ trang: t, loc, lan: n.lan + 1 })); setTim(""); setChonId(null); setCho(null); }, []);
  const themGi: Loai = trang === "mail" ? "mail" : trang === "may_ip" ? "may" : "tk";
  useEffect(() => {
    const f = (e: KeyboardEvent) => {
      if (coHop() || dangGoDau(e)) return;
      const lenhPhim = (e.metaKey || e.ctrlKey) && !e.altKey && !e.shiftKey, k = e.key.toLowerCase();
      if (lenhPhim) {
        const so = Number(k);
        if (k === "k" || k === "f") { oTim.current?.focus(); oTim.current?.select(); }
        else if (k === "n") setMau({ loai: themGi });
        else if (k === "l") void khoa(true);
        else if (k === ",") di("cai_dat");
        else if (so >= 1 && so <= MUC.length) di(MUC[so - 1][0]);
        else return;
        e.preventDefault();
      } else if (k === "escape" && !e.defaultPrevented) { if (document.activeElement === oTim.current && oTim.current?.value) setTim(""); else chon(null); }
    };
    addEventListener("keydown", f); return () => removeEventListener("keydown", f);
  }, [themGi, khoa, di, chon]);

  const so = useMemo(() => new Map((ds ?? []).map((b) => [b.id, b])), [ds]);
  const dungBoi = useMemo(() => { const m = nguoc(so), khong: BanGhi[] = []; return (id: string) => m.get(id) ?? khong; }, [so]);
  // Máy kia vừa xoá đúng hồ sơ đang mở: đóng lại, kẻo sửa tiếp vào một hồ sơ không còn trong danh sách.
  const biXoa = chonId && so.get(chonId)?.xoa ? chonId : null;
  useEffect(() => {
    if (!biXoa) return;
    setChonId(null);
    bao(`${tenCua(so.get(biXoa))} vừa bị xoá ở máy kia`, { ten: "Khôi phục", lam: () => void lam(async () => { await lenh.datXoa([biXoa], false); await nap(); setChonId(biXoa); }) });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [biXoa]);
  // Canh mã: có Gmail đã kết nối thì cứ 5 giây xem một lượt; Gmail nào lỗi thì lõi tự thử thưa ra.
  const coGmail = (ds ?? []).some((b) => !b.xoa && b.ket_noi && b.gmail), xemOtp = useRef(false), soRef = useRef(so), diRef = useRef(di); soRef.current = so; diRef.current = di;
  xemOtp.current = trang === "otp" && !tim.trim();
  useEffect(() => {
    if (!coGmail) { setCanhMa((c) => (c.loi.length ? { ...c, loi: [] } : c)); return; }
    let song = true, t = 0, dau = true;
    const quet = async () => {
      let nghi = 5_000;
      try {
        const k = await lenh.quetMa(dau);
        if (k.cu === null) { if (song) t = window.setTimeout(quet, 1_000); return; } // lượt trước còn đang chạy
        const nhan = [...k.moi, ...k.cu]; dau = false;
        // Đã nhận thì luôn đưa ra, kể cả khi vòng này vừa bị thay: lõi không trả lại mã cũ lần hai.
        setCanhMa((c) => (!nhan.length && JSON.stringify(c.loi) === JSON.stringify(k.loi) ? c : { ds: [...new Map([...c.ds, ...nhan].map((m) => [m.luc + m.ma + m.dia_chi, m])).values()].sort((a, b) => b.luc.localeCompare(a.luc)).slice(0, 30), loi: k.loi }));
        if (k.moi.length) {
          const m = k.moi.reduce((a, b) => (b.luc > a.luc ? b : a)), x = m.mail ? soRef.current.get(m.mail) : undefined, ve = x ? tenCua(x) : m.dia_chi;
          if (!xemOtp.current) setChuaXem((n) => n + new Set(k.moi.map((y) => y.luc + y.dia_chi + y.tieu_de)).size);
          if (!m.chac) bao(`Có thư gửi mã về ${ve}, hãy xem số nào đúng`, { ten: "Mở Lấy mã", lam: () => diRef.current("otp") });
          else bao(`Mã ${m.ma} gửi về ${ve}`, { ten: "Chép mã", lam: () => void lam(() => lenh.chep(m.ma, true), "Đã chép mã, tự xoá sau 30 giây") });
          await nap();
        }
      } catch { nghi = 30_000; }
      if (song) t = window.setTimeout(quet, nghi);
    };
    void quet();
    return () => { song = false; clearTimeout(t); };
  }, [coGmail, bao, lam, nap]);
  useEffect(() => { if (trang === "otp" && !tim.trim()) setChuaXem(0); }, [trang, tim]);
  if (!ds) return null;

  const xoaLuon = (ids: string[]) => lam(async () => {
    const ten = ids.length === 1 ? tenCua(so.get(ids[0])) : `${ids.length} hồ sơ`;
    await lenh.datXoa(ids, true); setChonId((c) => (c && ids.includes(c) ? null : c)); await nap();
    bao(`Đã xoá ${ten}`, { ten: "Hoàn tác", lam: () => void lam(async () => { await lenh.datXoa(ids, false); await nap(); }, `Đã trả lại ${ten}`) });
  });
  const ung: Ung = {
    so, dungBoi, tt, nap, napTT, bao, lam, di, dongBo, dongBoNgay, chonId, chon, ganDay,
    sua: (loai, id) => setMau({ loai, id }), suaNhieu: setNhieu, nhap: (l = "tk") => setNhap(l),
    xoa: (ids) => { if (ids.length > 1 || ids.some((i) => dungBoi(i).length)) setHoiXoa(ids); else void xoaLuon(ids); },
    canhMa,
    // Gmail đã được canh sẵn: chỉ cần mở màn Lấy mã, mã về là hiện.
    choMa: (id, kp) => { const b = so.get(id); di("otp"); if (kp || (b?.ket_noi && !b.gmail) || tenMailTam(b?.o.dia_chi)) setCho({ id, lan: Date.now(), kp }); else { const l = canhMa.loi.find((x) => x.id === (b?.gmail ? id : b?.nhan_qua)); bao(l ? `Chưa nhận được mã: ${l.chu}` : "App đang canh. Bấm gửi mã đi, mã về sẽ hiện ở đây."); } },
  };
  const dem = (l: Loai) => ds.filter((b) => b.loai === l && !b.xoa).length;
  const soLuong: Partial<Record<Trang, number>> = { tk: dem("tk"), mail: dem("mail"), may_ip: dem("may") + dem("ip"), otp: chuaXem || undefined };
  const hoSo = chonId ? so.get(chonId) : undefined, xemMa = trang === "otp" && !tim.trim(), dangTim = !!tim.trim(), phimLenh = tt.he === "macos" ? "⌘" : "Ctrl ";
  const phimTim = (e: React.KeyboardEvent) => {
    if (dangGoDau(e) || (e.key !== "Enter" && e.key !== "ArrowDown")) return;
    const d = document.querySelector<HTMLElement>("[data-dong]"); if (!d) return;
    e.preventDefault(); d.focus(); if (e.key === "Enter" && dangTim) d.click();
  };
  return <UngCtx value={ung}>
    <div className="khung">
      <div className="gay" data-tauri-drag-region="">
        <div className="ten-app" data-tauri-drag-region="deep">Sổ Kênh</div>
        <nav aria-label="Các trang">{MUC.map(([k, ten, b]) => <button key={k} aria-current={trang === k && !dangTim ? "page" : undefined} onClick={() => di(k)}><Bieu ten={b} /><span className="cat">{ten}</span>{soLuong[k] !== undefined && <span className={"so dem" + (k === "otp" ? " moi" : "")}>{soLuong[k]}{k === "otp" && <span className="an"> mã chưa xem</span>}</span>}</button>)}</nav>
        <div className="cuoi">
          {banMoi && <button className="co-ban" onClick={() => setHopBan(true)}>Cập nhật bản {banMoi.ban}</button>}
          <button className="dong-bo" onClick={() => di("cai_dat")}><i className={dongBo.loi || dongBo.lech ? "hong" : tt.google ? "tot" : ""} aria-hidden="true" />{!tt.google ? "Chỉ lưu trên máy này" : dongBo.loi ? "Chưa đồng bộ được" : dongBo.lech ? "Đồng hồ máy bị sai" : dongBo.luc ? `Đồng bộ lúc ${new Date(dongBo.luc).toLocaleTimeString("vi-VN", { hour: "2-digit", minute: "2-digit" })}` : "Đang đồng bộ…"}</button>
          <button className="khoa-so" title={`${phimLenh}L`} onClick={() => khoa(true)}><Bieu ten="khoa" />Khoá sổ</button>
        </div>
      </div>
      <main className="trang">
        <div className="thanh" data-tauri-drag-region="deep">
          <search><Bieu ten="tim" /><input ref={oTim} type="search" aria-label="Tìm trong sổ" aria-keyshortcuts="Meta+K Control+K" placeholder="Tìm kênh, mail, mã máy, tên IP, ghi chú" value={tim} onKeyDown={phimTim} onChange={(e) => { setTim(e.target.value); setChonId(null); }} autoComplete="off" autoCorrect="off" spellCheck={false} />{!tim && <kbd aria-hidden="true">{phimLenh}K</kbd>}</search>
          <div className="viec-trang">
            <button onClick={() => setNhap(themGi)}><Bieu ten="dan" />Nhập danh sách</button>
            {trang === "may_ip" && <button onClick={() => setMau({ loai: "ip" })}><Bieu ten="them" />Thêm IP</button>}
            <button className="chinh" title={`${phimLenh}N`} onClick={() => setMau({ loai: themGi })}><Bieu ten="them" />Thêm {TEN_LOAI[themGi]}</button>
          </div>
        </div>
        <div className={"ruot" + (hoSo ? " mo" : "")}>
          <div className="cuon" hidden={!xemMa}><LayMa batDau={cho} hien={xemMa} /></div>
          {!xemMa && <div className={"cuon" + (trang === "tong_quan" && !dangTim ? " vo" : "")} key={dangTim ? "tim" : trang + noi.lan}>
            {dangTim ? <KetQuaTim tim={tim} />
              : trang === "tong_quan" ? <TongQuan />
              : trang === "tk" || trang === "mail" ? <TrangDS loai={trang} locDau={noi.loc} />
              : trang === "may_ip" ? <><h1 className="dau">Máy và IP</h1><TrangDS loai="may" locDau={noi.loc.loai === "may" ? noi.loc : {}} /><TrangDS loai="ip" locDau={noi.loc.loai === "ip" ? noi.loc : {}} cuonToi={noi.loc.loai === "ip"} /></>
              : trang === "lich_su" ? <LichSu /> : <CaiDat kiemBan={() => kiemBan(true)} />}
          </div>}
          {hoSo && <HoSo key={hoSo.id} b={hoSo} />}
        </div>
      </main>
    </div>
    {mau && <BieuMau key={mau.loai + mau.id} {...mau} dong={() => setMau(null)} />}
    {nhieu && <SuaNhieu ids={nhieu} dong={() => setNhieu(null)} />}
    {nhapLoai && <Nhap loaiDau={nhapLoai} dong={() => setNhap(null)} />}
    {hoiXoa && <HopXoa ids={hoiXoa} ung={ung} dong={() => setHoiXoa(null)} xoa={() => xoaLuon(hoiXoa)} />}
    {hopBan && banMoi && <HopBan b={banMoi} nho={tt.nho} dong={() => setHopBan(false)} />}
    <div role="status">{thongBao && <ThongBao x={thongBao} xong={() => setThongBao(null)} />}</div>
  </UngCtx>;
}

/** Chờ hộp thoại đóng mới hiện, và không tắt khi đang rê chuột hay đứng ở nút bên trong. */
function ThongBao({ x, xong }: { x: TB; xong: () => void }) {
  const r = useRef<HTMLDivElement>(null), [an, setAn] = useState(coHop), dong = useRef(xong); dong.current = xong;
  useEffect(() => {
    let con = x.viec ? 9000 : Math.max(3500, x.chu.length * 70);
    const t = setInterval(() => { const h = coHop(); setAn(h); if (!h && !r.current?.matches(":hover, :focus-within") && (con -= 250) <= 0) dong.current(); }, 250);
    return () => clearInterval(t);
  }, [x]);
  if (an) return null;
  return <div ref={r} className="bao-duoi"><span>{x.chu}</span>{x.viec && <button onClick={() => { xong(); x.viec!.lam(); }}>{x.viec.ten}</button>}</div>;
}

function HopXoa({ ids, ung, dong, xoa }: { ids: string[]; ung: Ung; dong: () => void; xoa: () => Promise<boolean> }) {
  const { so, dungBoi } = ung, loai = so.get(ids[0])?.loai as Loai, mot = ids.length === 1;
  const kenh = [...new Set(ids.flatMap((i) => dungBoi(i)))].filter((b) => !ids.includes(b.id));
  const [dang, setDang] = useState(false);
  return <Hop lop="hep" ten={mot ? `Xoá ${tenCua(so.get(ids[0]))}?` : `Xoá ${ids.length} ${TEN_LOAI[loai]}?`} dong={dong} gui={async () => { setDang(true); await xoa(); dong(); }} chan={<button className="nguy dac" disabled={dang}>Xoá</button>}>
    {kenh.length > 0 && <div><p>{kenh.length} kênh đang dùng {mot ? TEN_LOAI[loai] + " này" : "các hồ sơ này"} và sẽ bị ghi là chưa có:</p><p className="nhat">{kenh.slice(0, 6).map(tenCua).join(", ")}{kenh.length > 6 ? ` và ${kenh.length - 6} kênh khác` : ""}</p></div>}
    <p>Xoá rồi vẫn khôi phục được ở Lịch sử, mục Hồ sơ đã xoá.</p>
  </Hop>;
}

function HopBan({ b, nho, dong }: { b: Ban; nho: boolean; dong: () => void }) {
  const [loi, setLoi] = useState<string | null>(null), [dang, setDang] = useState(false);
  return <Hop lop="hep" ten={`Có bản mới ${b.ban}`} khongDong={dang} dong={dong} loi={loi} gui={async () => { setDang(true); setLoi(null); try { await lenh.capNhat(); } catch (e) { setLoi(chuLoi(e)); setDang(false); } }} chan={<button className="chinh" disabled={dang}>{dang ? "Đang tải và cài…" : "Cập nhật"}</button>}>
    {b.noi_dung && <p style={{ whiteSpace: "pre-wrap" }}>{b.noi_dung}</p>}
    <p>{dang ? "Đang cài, đừng tắt máy. App sẽ tự đóng rồi mở lại." : `App sẽ sao lưu sổ, cài bản mới rồi tự đóng và mở lại. ${nho ? "Nếu sổ không tự mở, bạn nhập mật khẩu chính một lần." : "Mở lại xong, bạn nhập mật khẩu chính như mọi lần."}`}</p></Hop>;
}
