// Chạy trong trang fviainboxes.com: điền tên mail một lần, rồi trả về các thư đang hiện.
// Chỉ làm những việc người dùng vẫn bấm: điền ô, bấm Get Email, bấm vào thư.
JSON.stringify((() => {
  try {
    if (location.hostname !== "fviainboxes.com") return { buoc: "tai" };
    const w = (window.__soKenh ??= { dien: false, doc: {}, mo: null });
    if (!w.dien) {
      const o = document.querySelector("#username"), n = [...document.querySelectorAll("button[type=submit]")].find((b) => /get email/i.test(b.textContent));
      if (!o || !n) return { buoc: "tai" };
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(o, __TEN__);
      o.dispatchEvent(new Event("input", { bubbles: true }));
      w.dien = true; setTimeout(() => n.click(), 400);
      return { buoc: "dien" };
    }
    const li = [...document.querySelectorAll("main section li")].slice(0, 30);
    const thu = li.map((e, i) => {
      const s = [...e.querySelectorAll("span")].filter((x) => !x.children.length && x.textContent.trim()).map((x) => x.textContent.trim());
      const tieu_de = e.querySelector("p")?.textContent.trim() ?? "", nguoi_gui = s[0] ?? "";
      return { e, ma: `${li.length - i}|${nguoi_gui}|${tieu_de}`, nguoi_gui, tieu_de, tuoi: s.at(-1) ?? "" };
    });
    const khung = () => [...document.querySelectorAll('main section iframe[title="Email content"]')].at(-1)?.getAttribute("srcdoc") ?? null;
    if (w.mo) {
      const k = khung(); w.mo.lan++;
      // Thư trước còn nằm trên trang tới khi thư mới tải xong, nên phải thấy nội dung đổi.
      if (k !== null && (k !== w.mo.cu || w.mo.lan > 2)) { w.doc[w.mo.ma] = k; w.mo = null; } else if (w.mo.lan > 5) { w.doc[w.mo.ma] = ""; w.mo = null; }
    }
    if (!w.mo) { const t = thu.slice(0, 5).find((x) => !(x.ma in w.doc)); if (t) { w.mo = { ma: t.ma, cu: khung(), lan: 0 }; t.e.click(); } }
    return { buoc: "xem", thu: thu.slice(0, 5).map(({ e, ma, ...x }) => ({ ...x, noi_dung: (w.doc[ma] ?? "").slice(0, 200000) })) };
  } catch (e) { return { buoc: "loi", chu: String(e).slice(0, 200) }; }
})())
