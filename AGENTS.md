# Sổ Kênh — app quản lý tài khoản (Mac + Windows)
- Thiết kế: `~/Projects/AI-CHUNG/ke-hoach/KE-HOACH-APP-QUAN-LY-TAI-KHOAN-23-12.md`. Kết quả thử: `KET-QUA-BUOC-0.md`.
- `loi/` = lõi Rust (két, kho, đồng bộ, đăng nhập, OTP), kiểm được không cần giao diện. `app/` = vỏ Tauri 2.
- Trước khi build: `. ./moi-truong.sh` (Rust nằm trong `.cong-cu/`, không cài vào máy).
- Kiểm: `cargo test --workspace` và `kiem-thu/tu-cap-nhat.sh` (Mac); Windows chạy tự động ở GitHub Actions khi đẩy lên main. App Mac mở thử: `./dong-goi-mac.sh` → `ban-thu/`.
- `npx tauri build` cần FSEvents nên không chạy trong hộp cát của AI; chạy ở Terminal hoặc GitHub Actions.
- Không ghi mật khẩu, token, mã OTP, nội dung thư ra log hay git. Khoá ký cập nhật không vào git.
- Không push, không phát hành khi Owner chưa bảo.
