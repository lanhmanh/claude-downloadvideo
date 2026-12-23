# Changelog

Định dạng theo [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/), version theo SemVer.

## [Unreleased]
### Added (v0.6.0 — F-05 Help trong app)
- Tab Help: hiển thị phần "Sử dụng" tới hết "Lỗi thường gặp" của README (nhúng lúc build, một nguồn duy nhất); sơ đồ flow thành một dòng 4 bước; có số phiên bản.
- Thư viện `egui_commonmark` 0.27 (MIT OR Apache-2.0) để hiển thị markdown.
- Tab Tải: ô "Định dạng khi thêm" (Theo Cài đặt / Video / MP3 / Cả hai + chất lượng) cho Thêm vào hàng đợi, Thêm tất cả và link dò được.
### Changed
- Bố cục: mỗi phần một khung có tiêu đề, khoảng cách và lề thống nhất, cột nhãn thẳng hàng, ô nhập giãn theo bề rộng cửa sổ, thanh tab to hơn.
### Fixed
- README: dòng trạng thái còn ghi v0.2.0.
- Không dán (Cmd+V / Ctrl+V) hay sao chép được trong app, và không mở được link: bật lại feature `clipboard`, `links` của eframe (bị tắt khi khởi tạo dự án). Có test giữ hai feature này.
### Added (v0.5.0 — F-04 Tải và hàng đợi)
- Tab Hàng đợi: dán danh sách `URL | video 720` / `mp3 192` / `both 1080`, báo lỗi theo dòng; tải lần lượt một mục một lúc với tiến độ, tốc độ, thời gian còn lại; Hủy (dừng cả ffmpeg con, xóa `.part`), Thử lại, Log 100 dòng (che Cookie/Authorization), Dừng sau mục này.
- `queue.json` lưu sau mỗi thay đổi; mở lại app mục đang tải dở về Chờ; mục có URL hoặc referer không phải http/https bị bỏ khi nạp.
- Tab Tải: nút Thêm vào hàng đợi (video, cả playlist, link dò được kèm `--referer`).
- Tab Core: bấm Cập nhật khi đang tải thì chờ mục hiện tại xong (AC-02.3).
### Changed
- Ô tham số thêm không nhận link trơn (`https://…`), vì yt-dlp tải nó cùng mọi mục; dùng dạng `--tùy-chọn=giá-trị`.
### Added (v0.4.0 — F-03 Phân tích link)
- Tab Tải: phân tích link bằng `yt-dlp -J --flat-playlist` ở luồng nền (tối đa 180 giây): nguồn, tiêu đề, kênh, thời lượng, live, bảng định dạng, danh sách playlist. Chỉ nhận http/https.
- Dò link trong trang khi yt-dlp báo `Unsupported URL`: tìm m3u8, mpd, mp4, webm, og:video, thẻ video/source, kể cả link escape trong JSON; bỏ trùng, ghi cách tìm thấy, sao chép link.
- Trang hỗ trợ: bảng 10 trang phổ biến kèm ghi chú, danh sách đầy đủ từ `yt-dlp --list-extractors` có ô tìm.
- Thư viện `regex` 1 và `url` 2 (MIT OR Apache-2.0).
### Added (v0.3.0 — F-02 Tùy chọn đầu ra)
- Tab Cài đặt: thư mục lưu (hộp thoại chọn thư mục), kiểu Video / MP3 / Cả hai, chất lượng video và mp4/mkv, bitrate mp3, mẫu tên file có preset, bảng token và xem trước tên, tham số yt-dlp thêm, xem trước lệnh yt-dlp.
- Lưu cài đặt vào `settings.json` (ghi file tạm rồi đổi tên); file hỏng hoặc giá trị không hợp lệ thì dùng mặc định cho mục đó.
- Kiểm mẫu tên: phải kết thúc bằng `%(ext)s`, không có `..`, không là đường dẫn tuyệt đối; cảnh báo token dài không cắt theo byte.
- Chặn tham số yt-dlp nguy hiểm, do app quản lý hoặc chứa thông tin đăng nhập, kể cả tên viết tắt, alias ẩn và cờ ngắn ghép.
- Mẫu tên chặn biến môi trường, tiền tố `loại:` và thư mục con chỉ gồm token.
### Changed
- "Cả hai" chạy yt-dlp hai lần (video, rồi mp3) thay vì `-x -k`, vì `-k` để lại file trung gian `.fNNN.*`.
- Thêm thư viện `rfd` 0.18 (MIT) cho hộp thoại chọn thư mục.

### Added (v0.2.0 — F-01 Quản lý core)
- Tab Core: tải yt-dlp và ffmpeg/ffprobe chính thức, kiểm SHA256 trước khi cài, ghi file tạm rồi thay bản cũ; sai checksum thì hủy và giữ bản cũ.
- Dùng ffmpeg có sẵn trên máy (PATH, Homebrew, MacPorts).
- Banner đỏ khi thiếu core, banner vàng khi có bản mới; tự kiểm bản mới mỗi 24 giờ (tắt được), nút Kiểm tra ngay.
### Removed
- Biến `DV_GITHUB_TOKEN`: bản mới nhất của yt-dlp đọc từ redirect `/releases/latest`, không dùng GitHub API.

### Added
- README: hướng dẫn cài đặt và sử dụng đầy đủ (tùy chọn đầu ra, mẫu tên, cú pháp hàng đợi, dò link, lỗi thường gặp).
- Script dòng lệnh tạm `scripts/dl.sh` và `scripts/yt-dlp.conf` (sửa lỗi tên file quá dài).
- Sub-agent `security-reviewer` cho repo public.
- Khung app Rust + eframe/egui 0.38: cửa sổ 5 tab (Tải, Hàng đợi, Core, Cài đặt, Help), thư mục dữ liệu (`DV_DATA_DIR`), thư mục đầu ra mặc định `~/Downloads`, chạy tiến trình con không qua shell, font fallback cho tiếng Việt và CJK.
### Changed
- Thư mục `docs/` chỉ giữ cục bộ (đưa vào `.gitignore`); README là tài liệu duy nhất trên repo.
