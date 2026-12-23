# Kết quả Bước 1: bản dùng được (0.1.0) · 23/12/2026

| Phần | Kết quả | Cách kiểm |
| --- | --- | --- |
| Hồ sơ TikTok, mail, máy, IP và liên kết | ĐẠT | Bài thử lõi, và bấm thật trên giao diện nối với lõi thật |
| Tìm chung (không dấu), lọc, tổng quan việc cần xử lý | ĐẠT | Bấm thật trên giao diện |
| Dán danh sách Excel/CSV, chặn dòng lỗi, bỏ qua dòng trùng | ĐẠT | Bài thử lõi + giao diện |
| Mã 2FA | ĐẠT | Số mẫu của chuẩn RFC 6238 |
| Lịch sử, trả lại giá trị cũ, xoá và hoàn tác | ĐẠT | Bài thử lõi + giao diện |
| Sao lưu, kiểm bản sao, khôi phục | ĐẠT | Lệnh thật qua cầu nối Tauri + giao diện |
| Màn Lấy mã và màn chọn mật khẩu trùng | Mới xem bằng dữ liệu giả | Chờ Hotmail thật và Drive thật |
| Nút Chép và tự xoá sau 30 giây | CHƯA THỬ | Không thử tự động để khỏi ghi đè bộ nhớ tạm của Owner |
| Cửa sổ app thật trên Mac, Windows | CHƯA MỞ | Hộp cát của AI không mở được cửa sổ |

Chưa làm so với thiết kế: đổi mật khẩu chính, xuất CSV, xuất bản sao lưu ra ổ rời, ô tự thêm, mở bằng vân tay, lớp mã hoá thứ hai cho ô bí mật (hiện cả kho đã mã hoá bằng SQLCipher), giữ sao lưu theo tuần/tháng (hiện giữ 7 bản gần nhất).
Số điện thoại đang là một ô chữ, chưa phải hồ sơ SIM riêng.

Bộ cài thử: `ban-thu/So Kenh.app` (Mac), `ban-thu/windows/So Kenh_0.1.0_x64-setup.exe`. Windows đạt 3/3 ở GitHub Actions lượt 51242908060 (lõi, bộ cài, tự cập nhật). Quét OSV 517 thư viện: chỉ 3 cảnh báo ngừng bảo trì của nhánh Linux, không vào bản Mac/Windows.

## Bản 0.1.1 · 23/12/2026
Tự tách danh sách mail/kênh mua: 10/10 kiểu đạt (`cd app && npm run thu`), nhập thử trên giao diện với dữ liệu giả đạt (bỏ dòng trùng, không lưu token người bán, ghi chung ngày mua/nơi mua/giá). Lõi 21/21, app 1/1, tự cập nhật Mac đạt; Windows đạt 3/3 ở lượt 51246046041.
Bản thử: `ban-thu/0.1.1/` (Mac và Windows). Chưa thử với danh sách thật của Owner.

## Bản 0.1.3 · 23/12/2026 · phát hành đầu tiên
Kho công khai `truhoaiphuong03/so-kenh-phat-hanh` (Owner duyệt 23/12), chỉ có bộ cài và `latest.json`. App tự hiện bảng khi có bản mới (lúc mở sổ và mỗi giờ).
Đã kiểm: app thử 0.1.2 tải từ kho thật, kiểm chữ ký, tự cài lên 0.1.3; bảng cập nhật hiện đúng trên app thật của Owner; Windows đạt 3/3 ở lượt 51247716643. Chưa kiểm: PC thật cập nhật từ kho thật.
Mac cài ở `/Applications/So Kenh.app`; đã dọn bản 0.1.0, 0.1.1 và bộ cài cũ trong `ban-thu/`, `tam/`.

## Bản 0.1.4 · 23/12/2026 · nhớ mật khẩu chính trên máy
Cất khoá của sổ (không cất mật khẩu chính) vào Keychain / Credential Manager; bật tắt ở màn mở sổ và Cài đặt. Tự khoá sau 10 phút thì mở lại bằng một nút; tự tay Khoá sổ thì phải nhập mật khẩu.
Mac: chữ ký app đổi sau mỗi lần cập nhật nên phải nhập mật khẩu chính một lần (đã thử với Keychain thật: bản khác chữ ký không đọc, không sửa được mục cũ). Hết cảnh này khi có chứng chỉ Apple Developer.
0.1.4 đã phát hành; Windows đạt 3/3 ở lượt 51249876324.

## Bản 0.2.0 · 24/12/2026 · giao diện mới
Mới: viết lại mọi màn (sáng, tối, cửa sổ từ 900×640), biểu tượng mới, nhập từ Excel/CSV và xuất Excel, đổi mật khẩu chính, mã khôi phục mới, đổi hoặc xoá nhiều hồ sơ một lần, chuyển sổ bằng tệp `.sokenh`, bàn giao khoá đã nhớ khi tự cập nhật (có tác dụng từ lần cập nhật sau 0.2.0).
Đã kiểm: lõi 35/35, app 1/1, tách danh sách 19/19, tự cập nhật Mac đạt, Windows đạt 3/3 ở lượt 51390484230. Soát chéo hai lượt ra 19 và 8 phát hiện, đã sửa. Hai bộ cài trên kho công khai tải về khớp tệp đã ký.
Đổi mật khẩu chính hay mã khôi phục: tệp sổ và bản trên Drive tạo trước đó vẫn mở được bằng cái cũ. Phải cập nhật cả hai máy lên 0.2.0 trước khi đổi, vì 0.1.4 có thể báo sổ khác.
Chưa kiểm: Hotmail thật, Google Drive thật, nút Chép và tự xoá 30 giây, PC thật, kéo cửa sổ bằng thanh tiêu đề trên Mac, app thật của Owner cập nhật từ 0.1.4 lên 0.2.0.
