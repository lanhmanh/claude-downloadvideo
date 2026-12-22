# ADR-0002 — App tự tải và tự cập nhật core yt-dlp và ffmpeg

- Ngày: 2026-12-22 · Trạng thái: Accepted
- Bối cảnh: yt-dlp là Python và cần cập nhật thường xuyên khi trang đổi cấu trúc. ffmpeg cần cho gộp video và xuất mp3. Cần "đóng gói như thư viện" mà vẫn cập nhật được.
- Quyết định: chạy yt-dlp và ffmpeg dạng tiến trình con. App tải bản standalone chính thức vào thư mục dữ liệu của app, kiểm SHA256 do nguồn công bố, rồi thay bản cũ an toàn. Ưu tiên ffmpeg đã có trong PATH. Kiểm bản mới tối đa mỗi 24 giờ `[Confirmed: người dùng, 2026-12-22]`.
- Phương án đã loại: đóng sẵn trong bộ cài (nặng, phải tuân thủ GPL khi phân phối ffmpeg); nhúng Python bằng PyO3 (build chéo phức tạp) `[AI assum]`.
- Hệ quả: bộ cài nhỏ; lần đầu cần mạng; phụ thuộc vào cấu trúc trang ffmpeg.martin-riedl.de (macOS) — xem ARCHITECTURE §7. Nguồn: `[Evidence: gh api yt-dlp releases (SHA2-256SUMS), yt-dlp/FFmpeg-Builds (checksums.sha256), curl ffmpeg.martin-riedl.de, 2026-12-22]`.
