import { useMemo, useState } from "react";
import type { BanGhi, Loai } from "../lenh";
import { dung, nhoMay, OMuc, theoTen, useXuatSo, type LocBang, type Trang } from "../chung";
import { CAC_LOAI, conNgay, hetHan, LOC, oMuc, tenCua, TEN_LOAI, TEN_TRANG, tinhTrang, TRANG_THAI } from "../loai";

const trangCua = (l: Loai): Trang => (l === "may" || l === "ip" ? "may_ip" : l);
const THU_TU = ["dang_dung", "can_xac_minh", "bi_khoa", "ngung", "trong"];
/** Hiệu ứng viết mực chỉ chạy một lần mỗi lần mở app. */
let daViet = false;
const hanIP = (b: BanGhi) => { if (!b.o.het_han) return ""; const c = conNgay(b.o.het_han); return c < 0 ? " het" : c <= 7 ? " sap" : ""; };

/** Cả trang là một tờ vở ô ly: số ở ngoài lề đỏ, mỗi hồ sơ là một ô được tô mực. */
export function TongQuan() {
  const { so, dungBoi, di, sua, nhap, chon, ganDay, tt } = dung(), xuat = useXuatSo();
  const [viet] = useState(() => { const v = !daViet; daViet = true; return v; });
  const theoLoai = useMemo(() => Object.fromEntries(CAC_LOAI.map((l) => [l, [...so.values()].filter((b) => b.loai === l && !b.xoa)])) as Record<Loai, BanGhi[]>, [so]);
  const d = new Date(), ngay = `${["Chủ nhật", "Thứ hai", "Thứ ba", "Thứ tư", "Thứ năm", "Thứ sáu", "Thứ bảy"][d.getDay()]}, ngày ${d.getDate()} tháng ${d.getMonth() + 1} năm ${d.getFullYear()}`;
  const dau = <><h1 className="an">Tổng quan</h1><p className="ngay-viet">{ngay}</p></>;

  if (!CAC_LOAI.some((l) => theoLoai[l].length)) return <div className="to-vo">{dau}<section className="trong-vo">
    <h2>Trang đầu còn trắng</h2>
    <p>Chép danh sách bạn đang có trong Excel rồi dán vào đây, hoặc mở thẳng tệp. App tự nối kênh với mail, máy và IP theo tên.</p>
    <div className="hang"><button className="chinh" onClick={() => nhap("tk")}>Nhập danh sách kênh</button><button onClick={() => nhap("mail")}>Nhập danh sách mail</button><button onClick={() => sua("tk")}>Thêm từng kênh</button></div>
  </section></div>;

  const { tk, mail, ip } = theoLoai, dem = (ds: BanGhi[], k: string) => ds.filter((b) => LOC[k].la(b, so, dungBoi)).length, demTT = (ds: BanGhi[], k: string) => ds.filter((b) => tinhTrang(b) === k).length;
  const viec: [number, string, string, Trang, LocBang][] = [
    [dem(tk, "trung"), "kênh có mật khẩu sửa khác nhau ở hai máy", "Chọn cái đúng", "tk", { loc: "trung" }],
    [dem(mail, "trung"), "mail có mật khẩu sửa khác nhau ở hai máy", "Chọn cái đúng", "mail", { loc: "trung" }],
    [dem(ip, "trung"), "IP có mật khẩu sửa khác nhau ở hai máy", "Chọn cái đúng", "may_ip", { loc: "trung", loai: "ip" }],
    [demTT(tk, "can_xac_minh"), "kênh cần xác minh", "Xem", "tk", { tt: "can_xac_minh" }],
    [demTT(tk, "bi_khoa"), "kênh bị khoá", "Xem", "tk", { tt: "bi_khoa" }],
    [dem(ip, "het_han"), "IP hết hạn hoặc còn không quá 7 ngày", "Xem", "may_ip", { loc: "het_han", loai: "ip" }],
    [dem(tk, "chua_mail"), "kênh chưa ghi mail đăng nhập", "Bổ sung", "tk", { loc: "chua_mail" }],
    [dem(tk, "chua_may"), "kênh chưa ghi chạy trên máy nào", "Bổ sung", "tk", { loc: "chua_may" }],
    [dem(tk, "chua_ip"), "kênh chưa ghi dùng IP nào", "Bổ sung", "tk", { loc: "chua_ip" }],
    [dem(mail, "ket_noi"), "Hotmail chưa nhận được mã trên app", "Xem", "mail", { loc: "ket_noi" }],
  ];
  const can = viec.filter((v) => v[0] > 0), nhac = !tt.google && Date.now() - nhoMay.doc("xuat_luc", 0) > 30 * 864e5;
  const gan = ganDay.map((id) => so.get(id)).filter((b): b is BanGhi => !!b && !b.xoa).slice(0, 6);
  return <div className="to-vo">{dau}
    {CAC_LOAI.map((l) => theoLoai[l].length > 0 && <HangMuc key={l} loai={l} ds={theoLoai[l]} viet={viet} />)}
    <h2>{can.length || nhac ? "Cần xử lý" : "Không còn việc nào cần xử lý"}</h2>
    <ul className="viec-vo">
      {can.map(([n, chu, nut, trang, loc]) => <li key={chu}><b className="so">{n}</b><span>{chu}</span><button className="nho" aria-label={`${nut}: ${n} ${chu}`} onClick={() => di(trang, loc)}>{nut}</button></li>)}
      {nhac && <li><b aria-hidden="true">!</b><span>Sổ chỉ nằm trên máy này. Hãy xuất một tệp sổ, cất ra ổ rời.</span><button className="nho" onClick={() => void xuat()}>Xuất tệp sổ</button></li>}
    </ul>
    {gan.length > 0 && <><h2>Mở gần đây</h2><ul className="gan-day">{gan.map((b) => <li key={b.id}><button className="chu" data-dong={b.id} onClick={() => chon(b.id)}>{tenCua(b)}</button> <span className="nhat">{TEN_LOAI[b.loai as Loai]}</span></li>)}</ul></>}
  </div>;
}

function HangMuc({ loai, ds, viet }: { loai: Loai; ds: BanGhi[]; viet: boolean }) {
  const { dungBoi, di, chon } = dung();
  const [noi, setNoi] = useState<{ b: BanGhi; x: number; y: number } | null>(null);
  const xep = useMemo(() => ds.map((b) => ({ b, m: oMuc(b, dungBoi) })).sort((x, y) => THU_TU.indexOf(x.m) - THU_TU.indexOf(y.m) || theoTen(x.b, y.b)), [ds, dungBoi]);
  const dem = (m: string) => xep.filter((x) => x.m === m).length, trang = trangCua(loai);
  const sapHet = loai === "ip" ? ds.filter(hanIP).length : 0;
  const tenMuc = (m: string) => (m === "trong" ? "Còn trống" : m === "dang_dung" && loai !== "tk" ? "Đã gắn kênh" : TRANG_THAI[m]);
  const loc = (m: string): LocBang => ({ loai, ...(m === "trong" ? { loc: "con_trong" } : m === "dang_dung" && loai !== "tk" ? { loc: "co_kenh" } : { tt: m }) });
  const id = (e: React.SyntheticEvent) => (e.target as HTMLElement).dataset.id;
  return <section className="hang-muc">
    <button className="so-le" aria-label={`${ds.length} ${TEN_LOAI[loai]}, mở danh sách`} onClick={() => di(trang, { loai })}><b className="so">{ds.length}</b><span>{loai === "tk" ? "Kênh" : TEN_TRANG[loai]}</span></button>
    <div>
      {/* Lưới ô chỉ để nhìn và bấm bằng chuột; bàn phím và trình đọc dùng hàng chú giải bên dưới. */}
      <div className={"luoi-muc" + (xep.length > 240 ? " nho" : "") + (viet ? " viet" : "")} aria-hidden="true" onClick={(e) => { const i = id(e); if (i) chon(i); }} onPointerLeave={() => setNoi(null)}
        onPointerOver={(e) => { const i = id(e), b = i && ds.find((x) => x.id === i); if (!b) return setNoi(null); const r = (e.target as HTMLElement).getBoundingClientRect(); setNoi({ b, x: r.left + r.width / 2, y: r.top }); }}>
        {xep.map(({ b, m }, i) => <i key={b.id} data-id={b.id} className={"o-muc " + m + (loai === "ip" ? hanIP(b) : "")} style={viet ? { animationDelay: `${Math.min(i * 9, 650)}ms` } : undefined} />)}
      </div>
      <div className="chu-giai">{THU_TU.map((m) => dem(m) > 0 && <button key={m} className="nho tran" onClick={() => di(trang, loc(m))}><OMuc m={m} />{tenMuc(m)} <b className="so">{dem(m)}</b></button>)}{sapHet > 0 && <button className="nho tran" onClick={() => di(trang, { loai, loc: "het_han" })}><i className="o-muc dang_dung sap" aria-hidden="true" />Hết hạn hoặc sắp hết <b className="so">{sapHet}</b></button>}</div>
    </div>
    {noi && <div className="nhan-noi" style={{ left: noi.x, top: noi.y }}><b>{tenCua(noi.b)}</b><span>{loai === "ip" && noi.b.o.het_han ? hetHan(noi.b.o.het_han) : loai === "tk" ? TRANG_THAI[tinhTrang(noi.b)] : dungBoi(noi.b.id).length ? `${dungBoi(noi.b.id).length} kênh` : tenMuc(oMuc(noi.b, dungBoi))}</span></div>}
  </section>;
}
