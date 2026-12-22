# ARCHITECTURE — DownloadVideo

- Version: v1.0 · Liên quan: SPEC.md, USER-STORY.md, ADR-0001, ADR-0002

## 1. Component

```mermaid
flowchart LR
  subgraph App[downloadvideo - một tiến trình Rust]
    UI[ui: egui tabs Tải / Hàng đợi / Core / Cài đặt / Help]
    ST[settings: đọc ghi settings.json]
    CM[core_mgr: detect, check, install core]
    AN[analyze: yt-dlp -J, sniffer HTML]
    OP[options: dựng tham số yt-dlp, kiểm mẫu tên]
    QU[queue: hàng đợi, worker, queue.json]
  end
  YT[[yt-dlp tiến trình con]]
  FF[[ffmpeg]]
  GH[[GitHub Releases API]]
  MR[[ffmpeg.martin-riedl.de]]
  WEB[[Trang video]]
  UI <-->|mpsc channel| CM & AN & QU
  UI --> ST
  QU --> OP --> YT --> FF
  AN --> YT
  AN -->|sniffer HTTPS| WEB
  CM --> GH & MR
```

Luồng: UI chạy ở luồng chính. Mọi việc nặng (tiến trình con, HTTP) chạy ở `std::thread` riêng và gửi sự kiện về UI qua `std::sync::mpsc`. UI gọi `ctx.request_repaint()` khi có sự kiện mới.

Thư mục dữ liệu (`directories::ProjectDirs`, ghi đè bằng `DV_DATA_DIR`):
| Nền tảng | Đường dẫn mặc định |
|---|---|
| macOS | `~/Library/Application Support/<id app>/` |
| Windows | `%APPDATA%\<id app>\data\` |

Trong đó: `bin/yt-dlp[.exe]`, `bin/ffmpeg[.exe]`, `bin/ffprobe[.exe]`, `settings.json`, `queue.json`, `core-state.json` (phiên bản, lần kiểm cuối).

## 2. Quyết định công nghệ

| Hạng mục | Lựa chọn | Lý do | Chi phí ước tính | Nguồn |
|---|---|---|---|---|
| Ngôn ngữ | Rust stable | Yêu cầu của người dùng; một binary cho mỗi nền tảng | 0 | `[Ref: https://www.rust-lang.org, 2026-12-22]` |
| GUI | eframe/egui 0.38.x | Viết hoàn toàn bằng Rust, không cần Node | 0 (MIT/Apache-2.0) | `[Evidence: cargo search eframe → 0.38.1, 2026-12-22]` · `[Confirmed: người dùng, 2026-12-22]` · ADR-0001 |
| Chọn thư mục | rfd 0.18 | Hộp thoại gốc của macOS và Windows | 0 (MIT) | `[Evidence: cargo search rfd → 0.18.0, 2026-12-22]` |
| HTTP | reqwest 0.13 (blocking, rustls) | Không phụ thuộc OpenSSL hệ thống | 0 (MIT/Apache-2.0) | `[Evidence: cargo search reqwest → 0.13.5, 2026-12-22]` |
| Dữ liệu | serde + serde_json | settings, queue, JSON của yt-dlp | 0 | `[Evidence: cargo search, 2026-12-22]` |
| Checksum | sha2 0.11 | Kiểm SHA256 của core | 0 | `[Evidence: cargo search sha2 → 0.11.3]` |
| Giải nén | zip (ffmpeg dạng zip) | | 0 | `[AI assum]` ghim version khi code F-01 |
| Thư mục hệ thống | directories 6 | Thư mục home và thư mục dữ liệu app đúng chuẩn mỗi OS | 0 | `[Evidence: cargo search directories → 6.0.0]` |
| Dò link | regex 1.x + url 2.x | Sniffer HTML | 0 | `[Evidence: cargo search]` |
| Core tải | yt-dlp standalone (`yt-dlp_macos`, `yt-dlp.exe`) | Bản chính thức, có `SHA2-256SUMS` | 0 (Unlicense) | `[Evidence: gh api repos/yt-dlp/yt-dlp/releases/latest → 2026.12.12, 2026-12-22]` · ADR-0002 |
| ffmpeg Windows | yt-dlp/FFmpeg-Builds `latest` win64-gpl | Bản dành cho yt-dlp, có `checksums.sha256` | 0 (GPL, tải lúc chạy, repo không phân phối lại) | `[Evidence: gh api repos/yt-dlp/FFmpeg-Builds/releases/latest]` |
| ffmpeg macOS | ffmpeg.martin-riedl.de bản release (arm64/amd64) | Bản static có file `.sha256` | 0 | `[Evidence: curl https://ffmpeg.martin-riedl.de/, 2026-12-22]` |
| Phát hành | GitHub Releases của repo, build tay trên từng máy | Không ký số | 0 | `[AI assum]` · ký số Apple 99 USD/năm nằm ngoài phạm vi |

Phương án đã loại:
- Tauri 2: cần Node và frontend web; người dùng chọn egui `[Confirmed: người dùng, 2026-12-22]`.
- Nhúng Python bằng PyO3: build chéo nền tảng phức tạp và nặng `[AI assum]`.
- Đóng sẵn core trong bộ cài: nặng thêm khoảng 100 MB và phải tuân thủ GPL khi phân phối ffmpeg `[AI assum]`.

## 3. Data model

```mermaid
erDiagram
  SETTINGS ||--|| OUTPUT_OPTIONS : default
  QUEUE_ITEM ||--|| OUTPUT_OPTIONS : uses
  CORE_STATE ||--o{ CORE_TOOL : tracks
  SETTINGS { path output_dir string filename_template bool auto_check_updates string extra_args }
  OUTPUT_OPTIONS { enum kind "Video|Audio|Both" enum video_quality enum container enum audio_bitrate }
  QUEUE_ITEM { u64 id string url enum status float progress string error string referer }
  CORE_STATE { datetime last_check }
  CORE_TOOL { enum name "YtDlp|Ffmpeg" string version enum source "Managed|Path|Custom" string latest_version }
```

## 4. Contract nội bộ (tham số yt-dlp)
| Tùy chọn | Tham số yt-dlp | Feature |
|---|---|---|
| Video, chất lượng H | `-f "bv*[height<=H]+ba/b[height<=H]" --merge-output-format <mp4\|mkv>` (Tốt nhất: `bv*+ba/b`) | F-02 |
| MP3, bitrate B | `-f "ba/b" -x --audio-format mp3 --audio-quality <B>K` | F-02 |
| Cả hai | Video như trên, thêm `-x --audio-format mp3 --audio-quality <B>K -k` `[AI assum]` SPEC §6 #6 | F-02 |
| Thư mục, mẫu tên | `-P <dir> -o <template>` | F-02 |
| Luôn có | `--ffmpeg-location <bin> --newline --no-colors --progress-template "download:DV|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s" --retries 10 --fragment-retries 10 --no-mtime` | F-04 |
| Link từ sniffer | thêm `--referer <trang gốc>` | F-03 |
| Phân tích | `-J --flat-playlist --no-warnings` | F-03 |
| Ô "Tham số thêm" | tách theo khoảng trắng có xét dấu nháy, nối vào cuối; chặn `--exec`, `-o`, `-P`, `--ffmpeg-location` | F-02 |

## 5. Cấu hình (env)
| Biến | Bắt buộc | Mô tả | Ví dụ (không chứa secret) |
|---|---|---|---|
| `DV_DATA_DIR` | Không | Ghi đè thư mục dữ liệu (test, bản portable) | `/tmp/dv-test` |
| `DV_GITHUB_TOKEN` | Không | Token GitHub chỉ đọc cho API releases. Chỉ đặt ở máy, không commit, không ghi log | để trống |

## 6. Bảo mật và vận hành
- AuthN/AuthZ: không có tài khoản. App không lưu mật khẩu. F-06 (cookie trình duyệt) để yt-dlp tự đọc, app không sao chép cookie.
- Tiến trình con: `std::process::Command` với mảng tham số, không qua shell. Windows dùng cờ `CREATE_NO_WINDOW`.
- Core: chỉ HTTPS, kiểm SHA256 trước khi thay, ghi ra file tạm rồi rename. Sai checksum thì xóa file tạm.
- Nhập liệu: URL phải là http/https; mẫu tên không có `..` và không phải đường dẫn tuyệt đối; tham số thêm có danh sách chặn.
- Logging: log 100 dòng cuối của mỗi mục trong bộ nhớ. Không ghi token. Đường dẫn home chỉ hiện trên máy người dùng.
- Repo public: sub-agent `.claude/agents/security-reviewer.md` và `security-check.sh` chạy trước mỗi lần push hoặc PR.

## 7. Rủi ro kỹ thuật
| Rủi ro | Mức | Cách giảm | Nguồn |
|---|---|---|---|
| Trang build ffmpeg macOS đổi cấu trúc trang hoặc ngừng hoạt động | TB | Ưu tiên ffmpeg trong PATH; cho chọn file ffmpeg tay; báo lỗi rõ | `[Evidence: phải parse HTML trang chủ, không có URL "latest" cố định — redirect/latest trả 404, 2026-12-22]` |
| Font mặc định của egui thiếu glyph CJK hoặc emoji trong tiêu đề | TB | Nạp font hệ thống làm fallback (macOS PingFang/Arial Unicode, Windows Segoe UI/Microsoft YaHei) | `[AI assum]` |
| Gatekeeper chặn `yt-dlp_macos` tải về | Thấp | Tải bằng reqwest không gắn cờ quarantine; nếu vẫn bị chặn thì gỡ `com.apple.quarantine` | `[AI assum]` kiểm khi code F-01 |
| Giới hạn 60 lượt/giờ của GitHub API | Thấp | Kiểm tối đa mỗi 24 giờ; hỗ trợ `DV_GITHUB_TOKEN` | `[Ref: https://docs.github.com/rest/using-the-rest-api/rate-limits-for-the-rest-api, 2026-12-22]` |
| Hủy không dừng được tiến trình ffmpeg con trên Windows | TB | Kill cây tiến trình (`taskkill /T /F /PID`) | `[AI assum]` |
| Bản build không ký số bị cảnh báo | Thấp | Hướng dẫn mở trong RELEASE và GUIDE | `[AI assum]` |
