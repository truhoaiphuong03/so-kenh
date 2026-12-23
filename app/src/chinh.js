const goi = window.__TAURI__.core.invoke, $ = (i) => document.getElementById(i);
async function lamMoi() {
  const t = await goi("trang_thai");
  $("ban").textContent = t.phien_ban;
  $("tao").disabled = $("lay").disabled = t.co_kho; $("mo").disabled = $("moma").disabled = !t.co_kho || t.dang_mo;
  $("luu").disabled = $("db").disabled = $("noih").disabled = $("cho").disabled = !t.dang_mo;
  $("mail").replaceChildren(...t.hotmail.map((m) => new Option(m)));
  if (t.dang_mo) { const d = await goi("doc_thu"); if (document.activeElement !== $("gc")) $("gc").value = d.gia_tri ?? ""; if (d.trung.length) $("r3").textContent += `\nHai máy sửa trùng: ${d.trung.join(" | ")}. Lưu lại giá trị đúng.`; }
}
function nut(id, ra, viec) {
  $(id).onclick = async () => {
    $(id).disabled = true; $(ra).className = ""; $(ra).textContent = "Đang làm…";
    try { $(ra).textContent = (await viec()) ?? "Xong"; } catch (e) { $(ra).textContent = "Lỗi: " + e; }
    $(id).disabled = false; await lamMoi();
  };
}
const mk = async (lenh, them) => { const r = await goi(lenh, { matKhau: $("mk").value, ...them }); $("mk").value = ""; return r; };
nut("kiem", "r1", async () => { const u = await goi("kiem_cap_nhat"); $("cai").hidden = !u; return u ? `Có bản ${u.ban}\n${u.noi_dung ?? ""}` : "Đang dùng bản mới nhất"; });
nut("cai", "r1", () => goi("cap_nhat"));
nut("tao", "r2", async () => "Ghi mã khôi phục này ra giấy:\n" + (await mk("tao_kho")));
nut("mo", "r2", () => mk("mo_kho", { bangMa: false }));
nut("moma", "r2", () => mk("mo_kho", { bangMa: true }));
nut("lay", "r2", () => mk("lay_tu_drive"));
nut("noig", "r3", async () => { await goi("noi_google", { id: $("gid").value, biMat: $("gsec").value }); $("gsec").value = ""; return "Đã kết nối Google"; });
nut("luu", "r3", () => goi("ghi_thu", { giaTri: $("gc").value }));
nut("db", "r3", () => goi("dong_bo"));
nut("noih", "r4", async () => "Đã kết nối " + (await goi("noi_hotmail", { id: $("mid").value })));
nut("cho", "r4", async () => {
  const ds = await goi("cho_ma", { mail: $("mail").value, giay: 300 });
  if (!ds.length) return "Hết giờ, chưa thấy mã";
  if (ds[0].chac) $("r4").className = "ma";
  return ds.map((u) => `${u.ma}  ${u.nguoi_gui}  ${new Date(u.luc).toLocaleTimeString("vi")}`).join("\n");
});
lamMoi();
