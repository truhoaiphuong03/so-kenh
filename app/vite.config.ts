import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
// assetsInlineLimit 0: CSP của app không cho font dạng data:.
// /lenh chỉ dùng khi xem thử bằng trình duyệt, nối tới bài thử may_chu_xem_thu.
export default defineConfig({
  plugins: [react()],
  build: { target: "es2022", assetsInlineLimit: 0 },
  server: { port: 38201, strictPort: true, host: "127.0.0.1", proxy: { "/lenh": "http://127.0.0.1:38200" } },
});
