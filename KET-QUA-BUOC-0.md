# Kết quả Bước 0 — 23/12/2026 (Claude)

| Phép thử | Kết quả | Bằng chứng / còn thiếu |
| --- | --- | --- |
| Tự cập nhật, Mac | ĐẠT phần lõi | `kiem-thu/tu-cap-nhat.sh`: 0.0.1 → 0.0.2; tệp bị sửa bị từ chối; dữ liệu còn nguyên. Khoá thử, máy chủ nội bộ, không qua cửa sổ app |
| Tự cập nhật, Windows | ĐẠT phần lõi | GitHub Actions lượt 51238886636: cài 0.0.1 → tự lên 0.0.2, tệp bị sửa bị từ chối, dữ liệu còn nguyên. Chưa thử trên máy Windows của Owner |
| Kho mã hoá, mã khôi phục | ĐẠT | `cargo test`: không thấy chữ rõ trong tệp; sai khoá không mở |
| Ghép dữ liệu nhiều máy | ĐẠT (giả lập) | 25 kịch bản × 3 máy, lệch giờ, rớt mạng: cùng kết quả, không mất thay đổi |
| Google Drive thật | CHƯA THỬ | Cần Client ID của Google |
| Hotmail thật | CHƯA THỬ | Cần Client ID của Microsoft. Luồng PKCE đã thử với máy chủ giả |
| Một token trên hai máy | CHƯA THỬ | Cần Hotmail thật và app Windows |
| Lọc mã OTP | ĐẠT với thư mẫu tự soạn | Cần thư TikTok thật |
| Keychain sau cập nhật, Smart App Control | CHƯA THỬ | App chưa dùng Keychain; kiểm Smart App Control trên máy Windows |

Khác thiết kế: Microsoft trả về `http://localhost:<cổng>` thay cho `127.0.0.1`, vì Microsoft chỉ bỏ qua số cổng dễ dàng với `localhost`; cổng vẫn chỉ mở trên máy.

## Soát sâu lần 2 (23/12, Claude tự soát)
Viết bài thử trước, thấy hỏng, rồi mới sửa:
- Khôi phục bản sao lưu rồi sửa tiếp: phần sửa mới trùng tên gói cũ, có thể không sang máy kia. Đã sửa (tên gói ngẫu nhiên, nhận lại cả gói của chính mình).
- Chép cả thư mục app sang máy khác: hai máy trùng mã thiết bị, bỏ qua dữ liệu của nhau. Đã sửa.
- Một gói hỏng chặn các gói sau. Đã sửa: nhận gói lành, vẫn báo lỗi.
- Gói bị xoá trên Drive: app tự gửi lại toàn bộ.
- SQLite 3.45.3 có cảnh báo RUSTSEC-2026-0459 → nâng lên rusqlite 0.44 (SQLite từ 3.54.1).

Sửa theo đọc mã, chưa có bài thử tự động: tìm thư mục Drive theo nhãn ẩn thay vì tên; ghi tệp chìa khoá an toàn khi tắt ngang; chờ OTP không dừng ở số lạ và chịu được mạng chập chờn.

Lần 3 (cùng ngày), có bài thử (`loi/tests/may_chu_gia.rs`):
- Đang chờ mạng để đồng bộ thì app vẫn đọc, ghi được.
- Phần Drive chạy với máy chủ giả: nhiều trang, đổi tên thư mục, xoá thư mục. Phần Hotmail: mã nằm trong Thư rác, mạng lỗi 429, token sai. Máy chủ giả không thay được tài khoản thật.
- Lần chờ OTP sau không trả lại mã cũ; app hiện giờ nhận. Cảnh báo khi đồng hồ máy lệch quá 2 phút so với Google.

Còn nợ cho Bước 1: nhật ký giữ mật khẩu cũ mãi. Muốn dọn phải xoá cả gói cũ trên Drive sau khi mọi máy đã nhận; Owner chốt giữ bao lâu.
Ba thư viện `zbus_names`, `zvariant`, `zvariant_derive` ngừng bảo trì: chỉ dùng cho Linux, không vào app Mac/Windows (đã kiểm bằng `cargo tree`).

## Nâng cấp hệ thống (lần 4, 23/12)
- Cấu trúc dữ liệu có số bậc. Nâng bậc trong một giao dịch, sao lưu trước; lỗi thì dữ liệu cũ vẫn nguyên. App cũ từ chối mở dữ liệu của app mới hơn.
- Bấm Cập nhật: app sao lưu kho trước (bản sao vẫn mã hoá, giữ 7 bản). Có kho mà chưa mở thì app yêu cầu mở trước.
- Windows dựng lần đầu mất 13–23 phút, có bộ nhớ đệm thì cả lượt khoảng 5 phút.

Chưa có để phát hành thật: khoá ký cập nhật thật, kho phát hành công khai, bộ cài Mac có chữ ký. Nút "Kiểm bản mới" trong app sẽ báo lỗi cho tới khi có các phần này.
