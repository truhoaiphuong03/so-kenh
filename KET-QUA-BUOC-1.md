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
Chưa kiểm: Hotmail thật, nút Chép và tự xoá 30 giây, kéo cửa sổ bằng thanh tiêu đề trên Mac.

### Nối Google Drive thật · 24/12/2026
Dự án Google Cloud `So Kenh` (trước là testgemini, Owner duyệt), Client ID loại Desktop, màn hình đăng nhập In production; trang quyền riêng tư `QUYEN-RIENG-TU.md` ở kho công khai. Muốn Publish phải điền trang chủ, trang quyền riêng tư và tên miền ở Branding.
Đã kiểm: app thật trên Mac cập nhật từ 0.1.3 lên 0.2.0; Mac gửi chìa khoá và gói đầu lên Drive lúc 06:03; PC thật cài 0.2.0 và gửi gói đầu vào cùng thư mục lúc 06:18.
CHƯA ĐẠT: đồng bộ hai chiều. Owner báo đúng, nhưng tới 06:36 Drive không có gói nào sau 06:18 và kho trên Mac không ghi gì từ 06:13. Cần thử lại khi cả hai app đang mở khoá.

## Bản 0.3.0 · 24/12/2026 · mã tự hiện từ Gmail
Owner chọn cách không tốn phí: Hotmail bật chuyển tiếp về một Gmail, app đọc Gmail đó. Owner đã thử một Hotmail, Gmail nhận được thư.
App xem Gmail mỗi 5 giây khi sổ đang mở, tự hiện mã kèm tên mail và kênh, có nút Chép. Quyền `gmail.readonly` xin riêng với Drive, dùng chung Client ID. Token Gmail nằm trong sổ mã hoá và đồng bộ sang máy kia; máy kia phải nối Google Drive và cùng bản 0.3.0.
Owner duyệt 24/12: đã bật Gmail API ở dự án So Kenh (Enabled), đã sửa trang quyền riêng tư (6304375), đã phát hành.
Đã kiểm: lõi 37/37, app 1/1, tách danh sách 19/19, tự cập nhật Mac đạt, Windows đạt 3/3 ở lượt 51474651820, giao diện bấm thử với Gmail giả. Soát chéo ba lượt ra 14, 9 và 7 phát hiện, đã sửa trừ mã có lẫn chữ cái (A7K2QX) chưa nhận; phần sửa sau lượt ba chỉ qua bài kiểm.
Chưa kiểm: Gmail thật, thư chuyển tiếp thật của Outlook trong app, cửa sổ bị thu nhỏ lâu trên Windows (WebView2 có thể làm chậm lượt quét), đồng bộ hai chiều.

## Bản 0.3.1 · 24/12/2026 · nút mở hộp thư fviainboxes
Một số kênh của Owner dùng mail tạm fviainboxes.com. Web này không có API chính thức, điều khoản cấm dịch ngược, và hộp thư công khai (ai biết địa chỉ cũng đọc được), nên app không tự đọc. Hồ sơ có nút chép tên mail và mở trang, kèm lời nhắc nên đổi sang mail riêng.
Đã kiểm: lõi 37/37, app 1/1, giao diện 20/20, tự cập nhật Mac đạt, Windows đạt 3/3 ở lượt 51513440658, bộ cài công khai khớp tệp đã ký. Chưa kiểm: bấm nút trong app thật, dán tên vào trang thật.

## Tên miền riêng nhận mã · 24/12/2026
Owner duyệt: Cloudflare Email Routing của hoaiphuong.click bật Catch-all, mọi địa chỉ @hoaiphuong.click chuyển về Gmail mà app đang canh. Trước đó Catch-all tắt, không có luật nào khác; đã thêm Gmail này vào danh sách nơi nhận (Verified). Không đụng Brevo và DNS. Muốn thôi: tắt công tắc Catch-all.
Owner đã kết nối Gmail thật, app ghi "Đang canh". Đã thử 24/12: thư mã giả gửi từ Gmail khác tới thu1@hoaiphuong.click về Hộp thư đến, Owner xác nhận mã hiện trên app. Chưa kiểm: TikTok có nhận địa chỉ này không. Tên miền hết hạn 10/09/2027.

## Tự lấy mã fviainboxes (24/12/2026, Claude, nhánh `tu-lay-ma-tam`)
- Hồ sơ có mail `@fviainboxes.com`: bấm "Lấy mã fviainboxes", app mở trang ở cửa sổ riêng, tự điền tên, nhận thư tới từ 3 phút trước lúc bấm, hiện mã rồi tự đóng cửa sổ. Tối đa 5 phút mỗi lần bấm, không quét ngầm.
- Thử trên trang thật với hộp thử và mã giả (Mac): `TAM 9.2s Ok([("641950", true, …)]) con-cua-so false`, lấy đúng mã mới nhất trong 3 thư. Chạy lại: `./kiem-thu/mail-tam.sh ten@fviainboxes.com 30`.
- Giao diện bấm thử bằng sổ giả: đạt. Chưa kiểm: Windows (bước "Mail tam" trên Actions), thư TikTok thật, luồng đủ trong app đã cài.
- Soát độc lập (24/12, 2 góc, có phản biện): 5 lỗi chọn nhầm mã cũ, đã sửa hết và có bài kiểm trang giả trong `kiem-thu/tach.ts`; phần an toàn không có lỗi. Thử lại trên trang thật: bỏ qua 3 mã cũ, lấy đúng mã gửi sau khi bấm (`380627`).
- Đã phát hành 0.3.2 (24/12 13:14) từ commit `9ead77e`: Actions 51522922762 đạt 3/3, tự cập nhật Mac và Windows đạt, bản công khai khớp SHA và chữ ký.
- CHƯA kiểm: cửa sổ fviainboxes trên Windows. Bước thử sai đường dẫn, đã sửa ở `90717bd`, nhưng GitHub ngừng chạy Actions vì thanh toán / hết hạn mức (lượt 51524198277). Chưa mở lại thì chưa dựng được bản Windows mới.

## Bản 0.3.3 · 24/12/2026 · tự điền kênh từ TikTok
Gõ username (hoặc dán link, hoặc gõ @ten vào ô ID kênh): app tự điền tên, ID, gắn ảnh đại diện, người theo dõi, đang theo dõi, lượt thích. Đọc từ khung nhúng công khai `tiktok.com/embed/@ten`, không đăng nhập. Số liệu chỉ lấy lại khi bấm "Cập nhật số liệu". App tìm bản mới mỗi 5 phút và khi quay lại cửa sổ.
Đã kiểm: `cargo test --workspace` đạt hết, tsc sạch, `npm run thu` đạt; bấm thật trong sổ giả với TikTok thật (vtv24news, khaby.lame, tiktok, một kênh không có). Soát độc lập ra 10 điểm, đã sửa hết.
Chưa kiểm: kênh riêng tư, kênh mới ít người theo dõi, bản Windows, cửa sổ app thật.
Đã phát hành cho Mac (Owner duyệt): bài kiểm trên máy đạt hết, `tu-cap-nhat.sh` đạt, tệp công khai khớp SHA `0a040b0b7438…` và chữ ký đúng khoá trong app.
Windows thêm sau cùng ngày: kho mã chuyển sang công khai (Owner duyệt) nên Actions chạy lại miễn phí; lượt 51531786270 đạt 3/3 (lõi, bộ cài, tự cập nhật), mở được trang mail tạm bằng WebView2. Bản công khai hai máy khớp SHA (`0a040b0b7438…`, `37fad8ffe81b…`) và chữ ký đúng.
Kho mã CÔNG KHAI: không đưa địa chỉ mail thật, khoá, dữ liệu sổ vào git, kể cả trong tệp ghi chép.

## Bản 0.3.4 · 24/12/2026 · nút "Lấy mã Microsoft"
Hồ sơ Hotmail có mail khôi phục @fviainboxes.com: bấm là app đọc mã Microsoft gửi về đó. Bài kiểm lõi, tsc, giao diện đạt; bấm thử trong sổ giả đạt. Phần đọc trang đã lấy đúng một mã Microsoft thật trên Mac. Actions 51570609970 đạt 3/3; bản công khai hai máy khớp SHA (`3e866dbbc2a0…`, `29f9d08b1c7b…`) và chữ ký đúng. Chưa thử nút này trên PC thật.
