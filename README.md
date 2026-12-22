# DownloadVideo

> Trạng thái: VERIFIED một phần (đã chạy build, test, mở app ngày 2026-12-23 trên macOS 26 arm64). Các tính năng F-01…F-05 đang phát triển.

App desktop viết bằng Rust (egui), chạy trên macOS và Windows. App tải video và audio từ link của YouTube, Facebook, Dailymotion, TikTok và hơn 1.000 trang khác. Phần tải dùng yt-dlp và ffmpeg do app tự quản lý: tự tải về, kiểm tra checksum, cảnh báo khi có bản mới và cập nhật bằng một nút bấm (F-01).
Có thể chọn kiểu đầu ra (video, mp3 hoặc cả hai), chất lượng và mẫu tên file (F-02). App phân tích link và tìm link video thật khi trang không được hỗ trợ trực tiếp (F-03), tải lần lượt theo hàng đợi với tùy chọn riêng cho từng link (F-04), và có phần Help ngay trong app (F-05).

<a id="quick-start"></a>
## Bắt đầu nhanh

| # | Bước | Lệnh | Kết quả mong đợi |
|---|---|---|---|
| 1 | Kiểm tra yêu cầu | `cargo --version` | `cargo 1.85` trở lên (edition 2024) |
| 2 | Lấy source | `git clone https://github.com/lanhmanh/claude-downloadvideo.git && cd claude-downloadvideo` | Có file `Cargo.toml` |
| 3 | Cấu hình (tùy chọn) | `cp .env.example .env` | Có file `.env` (app vẫn chạy khi không có file này) |
| 4 | Build | `cargo build --release` | Có file `target/release/downloadvideo` (Windows: `downloadvideo.exe`) |
| 5 | Chạy | `cargo run --release` | Cửa sổ app mở ra với 5 tab: Tải, Hàng đợi, Core, Cài đặt, Help |
| 6 | Kiểm thử | `cargo test` | Tất cả test pass |

Checklist: [cài đặt lần đầu](docs/guide/GUIDE.md#checklist-first-install) · [nâng cấp](docs/guide/GUIDE.md#checklist-upgrade) · [phát hành lần đầu](docs/guide/RELEASE.md#checklist-first-release) · [phát hành lần sau](docs/guide/RELEASE.md#checklist-next-release). Chi tiết: [cấu hình](docs/guide/GUIDE.md#config) · [lỗi thường gặp](docs/guide/GUIDE.md#troubleshoot) · [build và phát hành](docs/guide/RELEASE.md).

## Yêu cầu hệ thống
| Thành phần | Phiên bản tối thiểu | Nguồn |
|---|---|---|
| macOS | 10.15 (do yt-dlp_macos yêu cầu) | `[Ref: https://pypi.org/project/yt-dlp, 2026-12-22]` |
| Windows | 10 x64 | `[AI assum]` theo bản yt-dlp.exe x64 và ffmpeg win64 |
| Rust (chỉ để build) | 1.85+ (edition 2024) | `[Ref: https://www.rust-lang.org/tools/install, 2026-12-22]` |
| Mạng | Cần khi tải core lần đầu và khi tải video | |

## Biến cấu hình (đều tùy chọn)
App không cần secret nào để chạy. Đặt các biến dưới đây trong `.env` hoặc biến môi trường của máy, **không commit**.

| Biến | Ý nghĩa | Ví dụ (không chứa secret) |
|---|---|---|
| `DV_DATA_DIR` | Đổi thư mục lưu core, cấu hình và hàng đợi | `/tmp/dv-test` |
| `DV_GITHUB_TOKEN` | Token GitHub chỉ đọc, giúp tránh giới hạn 60 lượt/giờ khi kiểm tra bản mới | để trống |

## Tài liệu
- Chi tiết (sử dụng theo tính năng, lỗi thường gặp, nâng cấp, gỡ cài đặt): `docs/guide/GUIDE.md`
- Build và phát hành macOS và Windows: `docs/guide/RELEASE.md`
- Spec: `docs/spec/` · Quyết định kiến trúc: `docs/adr/` · Thay đổi: `CHANGELOG.md`
- Script dòng lệnh tạm thời (yt-dlp và zsh/bash): `scripts/dl.sh`

## Lưu ý sử dụng
Chỉ tải nội dung bạn có quyền sử dụng. App không vượt DRM và không gửi dữ liệu sử dụng đi đâu.
