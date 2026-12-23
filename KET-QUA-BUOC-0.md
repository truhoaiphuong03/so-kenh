# Kết quả Bước 0 — 23/12/2026 (Claude)

| Phép thử | Kết quả | Bằng chứng / còn thiếu |
| --- | --- | --- |
| Tự cập nhật, Mac | ĐẠT phần lõi | `kiem-thu/tu-cap-nhat.sh`: 0.0.1 → 0.0.2; tệp bị sửa bị từ chối. Khoá thử, máy chủ nội bộ, không qua cửa sổ app |
| Tự cập nhật, Windows | CHƯA THỬ | Cần GitHub Actions hoặc máy Windows |
| Kho mã hoá, mã khôi phục | ĐẠT | `cargo test`: không thấy chữ rõ trong tệp; sai khoá không mở |
| Ghép dữ liệu nhiều máy | ĐẠT (giả lập) | 25 kịch bản × 3 máy, lệch giờ, rớt mạng: cùng kết quả, không mất thay đổi |
| Google Drive thật | CHƯA THỬ | Cần Client ID của Google |
| Hotmail thật | CHƯA THỬ | Cần Client ID của Microsoft. Luồng PKCE đã thử với máy chủ giả |
| Một token trên hai máy | CHƯA THỬ | Cần Hotmail thật và app Windows |
| Lọc mã OTP | ĐẠT với thư mẫu tự soạn | Cần thư TikTok thật |
| Keychain sau cập nhật, Smart App Control | CHƯA THỬ | App chưa dùng Keychain; kiểm Smart App Control trên máy Windows |

Khác thiết kế: Microsoft trả về `http://localhost:<cổng>` thay cho `127.0.0.1`, vì Microsoft chỉ bỏ qua số cổng dễ dàng với `localhost`; cổng vẫn chỉ mở trên máy.
