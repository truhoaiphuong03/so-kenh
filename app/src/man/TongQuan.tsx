import { dung } from "../chung";
import { conNgay, laHotmail, noiToi } from "../loai";

export function TongQuan() {
  const { so, di, sua, nhap } = dung();
  const ds = [...so.values()].filter((b) => !b.xoa), tk = ds.filter((b) => b.loai === "tk"), mail = ds.filter((b) => b.loai === "mail"), ip = ds.filter((b) => b.loai === "ip");
  if (!tk.length && !mail.length) return <div className="moi"><h1>Sổ đang trống</h1><p>Nhập danh sách bạn đang có trong Excel hoặc tệp chữ. App sẽ tự nối kênh với mail, máy và IP theo tên.</p>
    <div className="hang"><button className="chinh" onClick={() => nhap("tk")}>Dán danh sách kênh</button><button onClick={() => nhap("mail")}>Dán danh sách mail</button><button onClick={() => sua("tk")}>Thêm từng kênh</button></div></div>;
  const tt = (k: string) => tk.filter((b) => (b.o.trang_thai || "dang_dung") === k).length;
  const dangChay = tk.filter((b) => !["ngung", "bi_khoa"].includes(b.o.trang_thai));
  const viec: [number, string, string, () => void][] = [
    [tk.filter((b) => b.trung.length).length, "kênh có mật khẩu sửa khác nhau ở hai máy", "Chọn cái đúng", () => di("tk", { thieu: "trung" })],
    [mail.filter((b) => b.trung.length).length, "mail có mật khẩu sửa khác nhau ở hai máy", "Chọn cái đúng", () => di("mail", { thieu: "trung" })],
    [tt("bi_khoa"), "kênh bị khoá", "Xem", () => di("tk", { tt: "bi_khoa" })],
    [tt("can_xac_minh"), "kênh cần xác minh", "Xem", () => di("tk", { tt: "can_xac_minh" })],
    [ip.filter((b) => b.o.het_han && conNgay(b.o.het_han) <= 7).length, "IP đã hoặc sắp hết hạn trong 7 ngày", "Xem", () => di("may_ip", { thieu: "het_han" })],
    [tk.filter((b) => !noiToi(so, b, "mail")).length, "kênh chưa ghi mail đăng nhập", "Bổ sung", () => di("tk", { thieu: "mail" })],
    [mail.filter((b) => laHotmail(b.o.dia_chi) && !b.ket_noi).length, "Hotmail chưa kết nối để nhận mã", "Xem", () => di("mail", { thieu: "ket_noi" })],
    [dangChay.filter((b) => !noiToi(so, b, "may")).length, "kênh chưa ghi đang chạy trên máy nào", "Bổ sung", () => di("tk", { thieu: "may" })],
    [dangChay.filter((b) => !noiToi(so, b, "ip")).length, "kênh chưa ghi dùng IP nào", "Bổ sung", () => di("tk", { thieu: "ip" })],
  ];
  const can = viec.filter((v) => v[0] > 0);
  return <><div className="dau"><h1>{can.length ? "Việc cần xử lý" : "Không có việc nào cần xử lý"}</h1></div>
    <p className="nhat">Sổ đang giữ {tk.length} kênh, {tt("dang_dung")} kênh đang dùng, {mail.length} mail và {ip.length} IP.</p>
    <ul className="viec-can" style={{ marginTop: 10, maxWidth: 720 }}>{can.map(([n, chu, nut, f]) => <li key={chu}><b>{n}</b><span>{chu}</span><button aria-label={`${nut}: ${chu}`} onClick={f}>{nut}</button></li>)}</ul></>;
}
