# SPEC — DownloadVideo

- Version: v1.0
- Trạng thái: CONFIRMED (Gate 1: chủ repo, 2026-12-23)
- Liên quan: USER-STORY.md, ARCHITECTURE.md, ../guide/GUIDE.md

## 1. Vấn đề và mục tiêu
- Vấn đề: dùng yt-dlp qua dòng lệnh khó với người không quen terminal. Hay gặp lỗi như tên file quá dài với tiêu đề Facebook (`Errno 63 File name too long` trên macOS), quên cập nhật yt-dlp khi trang đổi cấu trúc, và không có cách tải nhiều link với chất lượng khác nhau.
- Mục tiêu đo được:
  - Tải thành công link `facebook.com/reel/...` có caption dài hơn 1.000 byte, tên file ≤ 255 byte `[Evidence: lỗi tái hiện 2026-12-22, title 1144 byte]`
  - Có core đầy đủ trong ≤ 2 thao tác từ lần chạy đầu (bấm "Tải core") `[AI assum]`
  - Giao diện không đứng quá 100 ms khi đang tải hoặc phân tích `[AI assum]`
- Người dùng: cá nhân dùng macOS hoặc Windows muốn lưu video và audio cho mục đích cá nhân.

## 2. Phạm vi
| IN | OUT |
|---|---|
| App desktop macOS (arm64, x86_64) và Windows x64 | Linux, mobile, web |
| Quản lý core yt-dlp và ffmpeg: tải, kiểm checksum, cảnh báo và cập nhật | Tự cập nhật chính app DownloadVideo (backlog F-08) |
| Phân tích link qua yt-dlp, gợi ý trang hỗ trợ, dò link media trong HTML khi yt-dlp không hỗ trợ | Vượt DRM, giải mã nội dung có bản quyền bảo vệ |
| Tùy chọn đầu ra: video, mp3 hoặc cả hai; chất lượng; thư mục; mẫu tên file | Chỉnh sửa hay cắt ghép video |
| Hàng đợi tải lần lượt, tùy chọn riêng cho từng link | Tải song song nhiều link cùng lúc (backlog) |
| Help ngay trong app | Đa ngôn ngữ giao diện (MVP chỉ có tiếng Việt) |
| | Ký số app: Apple Developer, chứng chỉ Windows (tốn phí, xem RELEASE) |

## 3. Tính năng

| ID | Tính năng | Ưu tiên | Ghi chú |
|---|---|---|---|
| F-01 | Quản lý core (yt-dlp, ffmpeg): tải, kiểm SHA256, cảnh báo bản mới, cập nhật | Must | ADR-0002 |
| F-02 | Tùy chọn đầu ra: thư mục (mặc định `~/Downloads`), kiểu (video, mp3, cả hai), chất lượng, mẫu tên file | Must | Lưu thành cài đặt mặc định |
| F-03 | Phân tích link: nhận diện nguồn, thông tin, định dạng, danh sách trang hỗ trợ, dò link media khi yt-dlp không hỗ trợ | Must | |
| F-04 | Tải và hàng đợi: nhập danh sách link, mỗi link một tùy chọn, chạy lần lượt, tiến độ, hủy, thử lại | Must | Tải một link cũng đi qua hàng đợi |
| F-05 | Help trong app: tóm tắt flow và chi tiết từng tùy chọn | Must | |
| F-06 | Dùng cookie trình duyệt cho video cần đăng nhập | Should | `--cookies-from-browser` |
| F-07 | Livestream: tải từ đầu, chờ live bắt đầu | Should | `--live-from-start` |
| F-08 | Tự cập nhật chính app | Could | Cần nơi phát hành bản build |
| F-09 | Tải song song N link | Could | |

Ưu tiên: Must (làm trong MVP) · Should / Could (backlog).
Backlog chưa làm ở bản hiện tại: F-06, F-07, F-08, F-09. Trong lúc chờ, F-06 và F-07 dùng được qua ô "Tham số yt-dlp thêm" của F-02.

### F-01 — Quản lý core
```mermaid
flowchart TD
  S[App khởi động] --> D{Có yt-dlp và ffmpeg?}
  D -- Không --> W[Banner đỏ: Thiếu core, nút Tải core]
  D -- Có --> C{Đã kiểm bản mới trong 24h?}
  C -- Chưa --> Q[Gọi GitHub API và trang build ffmpeg ở luồng nền]
  Q --> N{Có bản mới hơn?}
  N -- Có --> B[Banner vàng: Có bản mới, nút Cập nhật]
  N -- Không --> OK[Tab Core: phiên bản hiện tại]
  C -- Rồi --> OK
  W --> T[Tải file + file checksum]
  B --> T
  T --> V{SHA256 khớp?}
  V -- Không --> E[Xóa file tạm, báo lỗi, giữ bản cũ]
  V -- Có --> R[Thay bản cũ an toàn, chmod +x] --> OK
```
Acceptance: US-01, US-02.

### F-02 — Tùy chọn đầu ra
```mermaid
flowchart TD
  A[Người dùng mở phần Tùy chọn] --> K{Kiểu đầu ra}
  K -- Video --> V[Chất lượng: Tốt nhất, 2160p, 1440p, 1080p, 720p, 480p, 360p; định dạng mp4/mkv]
  K -- MP3 --> M[Bitrate: 320, 192, 128 kbps]
  K -- Cả hai --> V & M
  V --> T[Mẫu tên file và thư mục]
  M --> T
  T --> P{Mẫu hợp lệ? không chứa .., không phải đường dẫn tuyệt đối}
  P -- Không --> E[Báo lỗi ngay dưới ô nhập]
  P -- Có --> X[Xem trước tên file, lưu làm mặc định]
```
Acceptance: US-03, US-04.

### F-03 — Phân tích link
```mermaid
flowchart TD
  U[Dán link, bấm Phân tích] --> H{http/https hợp lệ?}
  H -- Không --> E[Báo link không hợp lệ]
  H -- Có --> Y[yt-dlp -J ở luồng nền]
  Y --> R{Thành công?}
  R -- Có --> I[Hiển thị nguồn, tiêu đề, thời lượng, live, danh sách định dạng, playlist]
  R -- Không, Unsupported URL --> S[Dò link: tải HTML, tìm m3u8, mpd, mp4, og:video, thẻ video/source]
  S --> F{Tìm thấy?}
  F -- Có --> L[Danh sách link media + cách đã tìm; chọn một để thêm vào hàng đợi]
  F -- Không --> G[Gợi ý: cập nhật core, dùng cookie, hướng dẫn DevTools trong Help]
  I --> Q[Thêm vào hàng đợi]
```
Acceptance: US-05, US-06, US-07.

### F-04 — Tải và hàng đợi
```mermaid
flowchart TD
  A[Dán danh sách: mỗi dòng một link, có thể kèm tùy chọn sau dấu gạch đứng] --> P[Tách dòng, kiểm từng dòng]
  P --> E[Dòng lỗi: báo số dòng, bỏ qua]
  P --> Q[Thêm vào hàng đợi, trạng thái Chờ]
  Q --> W{Bấm Bắt đầu}
  W --> N[Lấy mục Chờ đầu tiên] --> R[Chạy yt-dlp, hiển thị % tốc độ ETA]
  R --> X{Kết quả}
  X -- Xong --> D[Xong, mở thư mục] --> N
  X -- Lỗi --> F[Lỗi + log, nút Thử lại] --> N
  X -- Bấm Hủy --> C[Đã hủy, xóa file .part] --> N
  N -- Hết mục --> Z[Thông báo hoàn tất]
```
Acceptance: US-08, US-09, US-10.

### F-05 — Help trong app
```mermaid
flowchart LR
  H[Tab Help] --> F[Tóm tắt flow 4 bước] --> O[Chi tiết từng tùy chọn] --> T[Mẫu tên file và token] --> Q[Cú pháp hàng đợi] --> X[Lỗi thường gặp và cách grab link thủ công]
```
Acceptance: US-11.

## 4. Yêu cầu phi chức năng (NFR)
| ID | Nhóm | Yêu cầu | Ngưỡng | Nguồn |
|---|---|---|---|---|
| NFR-01 | Hiệu năng | Mọi việc chạy tiến trình, mạng hoặc đọc ghi lớn đều làm ở luồng nền | UI không đứng quá 100 ms | `[AI assum]` |
| NFR-02 | Bảo mật | Core tải về phải khớp SHA256 do nguồn chính thức công bố; chỉ dùng HTTPS | Sai checksum thì không cài | `[Ref: https://github.com/yt-dlp/yt-dlp/releases (SHA2-256SUMS), 2026-12-22]` |
| NFR-03 | Bảo mật | Không gọi shell; tham số truyền dạng mảng; URL chỉ nhận http/https; mẫu tên file không được thoát ra ngoài thư mục đầu ra | 0 chỗ dùng `sh -c` hay `cmd /C` | `[AI assum]` |
| NFR-04 | Riêng tư | Không telemetry; chỉ gọi mạng tới trang người dùng nhập, GitHub và trang build ffmpeg | | `[AI assum]` |
| NFR-05 | Tương thích | Tên file ≤ 255 byte UTF-8 | 100% | `[Evidence: lỗi Errno 63 ngày 2026-12-22]` |
| NFR-06 | Bền | Hàng đợi và cài đặt lưu ra file, mở lại app không mất mục đang Chờ | | `[AI assum]` |
| NFR-07 | Hiển thị | Hiện đúng tiếng Việt có dấu và tiêu đề CJK; thiếu glyph thì nạp font hệ thống | | `[AI assum]` cần kiểm khi code |

## 5. Ràng buộc và phụ thuộc
- yt-dlp (Unlicense) chạy dạng tiến trình con, bản standalone chính thức `[Ref: https://pypi.org/project/yt-dlp, 2026-12-22]`.
- ffmpeg tải lúc chạy, repo không chứa binary ffmpeg. Windows: `yt-dlp/FFmpeg-Builds` release `latest`, file `ffmpeg-master-latest-win64-gpl.zip` và `checksums.sha256` `[Evidence: gh api repos/yt-dlp/FFmpeg-Builds/releases/latest, 2026-12-22]`. macOS: `ffmpeg.martin-riedl.de`, đường dẫn `/download/macos/{arm64|amd64}/<id>_<version>/ffmpeg.zip` kèm `.sha256` `[Evidence: curl trang chủ, 2026-12-22]`. Đã có ffmpeg trong PATH (brew/port) thì dùng luôn.
- Repo public: không commit secret, email thật, đường dẫn máy cá nhân. Mỗi lần push đều qua review của sub-agent `security-reviewer` và `security-check.sh`.
- Bản build không ký số: macOS Gatekeeper và Windows SmartScreen sẽ cảnh báo lần đầu mở.

## 6. Câu hỏi mở / [AI assum] cần xác nhận
| # | Nội dung | Tag | Trạng thái |
|---|---|---|---|
| 1 | Thư mục đầu ra mặc định là `~/Downloads` (Windows `%USERPROFILE%\Downloads`) | [Confirmed: chủ repo, 2026-12-23] | Đã chốt |
| 2 | Giao diện tiếng Việt, chưa làm đa ngôn ngữ | [Confirmed: chủ repo, 2026-12-23] | Đã chốt |
| 3 | Cú pháp hàng đợi: `URL` hoặc `URL \| video 720` / `URL \| mp3 192` / `URL \| both 1080` | [Confirmed: chủ repo, 2026-12-23] | Đã chốt |
| 4 | Kiểm bản mới tự động mỗi 24 giờ khi mở app; có thể tắt trong Cài đặt | [Confirmed: chủ repo, 2026-12-23] | Đã chốt |
| 5 | License mã nguồn của repo: MIT | [Confirmed: chủ repo, 2026-12-23] | Đã chốt |
| 6 | "Cả hai" chạy yt-dlp một lần với `-x -k` để giữ cả video và mp3; nếu kiểm thử không ổn thì chạy hai lần | [AI assum] | Kiểm khi code F-04 |
| 7 | Không ký số bản build; chi phí 0 | [Confirmed: chủ repo, 2026-12-23] | Đã chốt |

## 7. Changelog
| Version | Ngày | Thay đổi | Người duyệt |
|---|---|---|---|
| v1.0 | 2026-12-22 | Khởi tạo | Chủ repo, Gate 1 2026-12-23 |
