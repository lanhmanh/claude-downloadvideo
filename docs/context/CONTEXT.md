<!-- TỰ SINH bởi context.sh build. Không sửa tay: sửa PROJECT.md, STATE.md, features/*.md rồi build lại. -->
# CONTEXT — đọc trước mọi việc

## PROJECT — DownloadVideo

- Mục đích: app desktop macOS/Windows tải video, mp3 từ link (YouTube, Facebook, Dailymotion…) qua yt-dlp + ffmpeg do app tự quản lý.
- Stack: Rust edition 2024 · eframe/egui 0.38 · directories 6 `[Evidence: Cargo.toml]`
- Version app: v0.1.0 · Repo: lanhmanh/claude-downloadvideo (PUBLIC) · Nền tảng: macOS arm64/x86_64, Windows x64
- Lệnh: build `cargo build --release` · chạy `cargo run --release` · test `cargo test` · lint `cargo fmt --check && cargo clippy --all-targets -- -D warnings`
- Thư mục: `src/main.rs` khởi động · `src/app.rs` tab · `src/ui/` giao diện · `src/paths.rs` · `src/process.rs` tiến trình con · `src/fonts.rs`
- Quy ước: test đặt tên `test_USxx_*`; mọi việc nặng ở luồng nền + mpsc; tiến trình con chỉ qua `process::command` (không shell).
- Repo public: email commit = noreply GitHub (đã đặt trong `.git/config` cục bộ); `docs/history/`, `.env` không commit; chạy sub-agent `security-reviewer` + `security-check.sh` trước mỗi lần push.
- Tài liệu: `README.md` · `docs/spec/` · `docs/adr/` · `docs/guide/`

## STATE — DownloadVideo

- Skill version: v1.14.0 · Cập nhật: 2026-12-23 00:15
- Flow / bước: INIT 1.1.6 — PR khung (`init/scaffold`): tài liệu + khung egui 5 tab
- Gate 1: OK (chủ repo, 2026-12-23) · Gate 2: chưa
- PR đang mở: branch `init/scaffold` (khung, chưa có F-xx)
- Release: chưa · chi tiết `docs/guide/RELEASE.md`
- `[AI assum]` / quyết định đang chờ: SPEC §6 #6 ("Cả hai" dùng `-x -k`) kiểm khi code F-04
- Bước kế tiếp: sau khi PR khung merge → branch `init/f01-core-manager`, làm F-01 theo thẻ F-01.

## Handoff (cuối session hoặc trước khi context đầy)
- Đã xong: Gate 1; khung app chạy được, 6 test pass
- Đang dở: PR `init/scaffold` chờ Gate 2
- Cần người dùng: duyệt PR khung

## Tính năng
| Thẻ | Tính năng | Trạng thái |
|---|---|---|
| [`F-01-core-manager`](features/F-01-core-manager.md) | F-01 — Quản lý core (yt-dlp, ffmpeg) | Đang làm (chưa code) |
| [`F-02-output-options`](features/F-02-output-options.md) | F-02 — Tùy chọn đầu ra | Đang làm (chưa code) |
| [`F-03-analyze-link`](features/F-03-analyze-link.md) | F-03 — Phân tích link | Đang làm (chưa code) |
| [`F-04-queue`](features/F-04-queue.md) | F-04 — Tải và hàng đợi | Đang làm (chưa code) |
| [`F-05-help`](features/F-05-help.md) | F-05 — Help trong app | Đang làm (chưa code) |

### F-01 — Quản lý core (yt-dlp, ffmpeg)

- Trạng thái: Đang làm (chưa code)
- Mục đích: tải, kiểm SHA256, cảnh báo bản mới, cập nhật core · Story: US-01, US-02 · Spec: `docs/spec/SPEC.md`
- Điểm vào: `src/paths.rs` (bin_dir, data_dir) · `src/process.rs` · dự kiến src/core_mgr/ (chưa tạo)
- Dữ liệu/state: thư mục dữ liệu/bin, core-state.json (phiên bản, lần kiểm cuối)
- Quyết định: ADR-0002; nguồn ffmpeg macOS phải parse HTML trang chủ martin-riedl.de (không có URL latest cố định)
- Test chính: `test_US01_*`, `test_US02_*` (dự kiến)
- Cạm bẫy khi sửa: không ghi đè bản đang có khi checksum sai; Windows phải giải nén `bin/ffmpeg.exe` từ thư mục con trong zip; không log `DV_GITHUB_TOKEN`
- Việc dở / backlog: toàn bộ
- Cập nhật: 2026-12-23 · PR khung

### F-02 — Tùy chọn đầu ra

- Trạng thái: Đang làm (chưa code)
- Mục đích: thư mục (mặc định ~/Downloads), kiểu Video/MP3/Cả hai, chất lượng, mẫu tên · Story: US-03, US-04 · Spec: `docs/spec/SPEC.md`
- Điểm vào: `src/paths.rs` (default_output_dir) · dự kiến src/options.rs, src/settings.rs, src/ui/settings.rs
- Dữ liệu/state: settings.json trong thư mục dữ liệu
- Quyết định: mẫu tên mặc định cắt byte `%(uploader).40B - %(title).120B [%(id)s].%(ext)s` (lỗi Errno 63 ngày 2026-12-22)
- Test chính: `src/paths.rs` test_US03_*; test_US04_* (dự kiến)
- Cạm bẫy khi sửa: cắt theo byte (`.NB`), không theo ký tự; chặn `..`, đường dẫn tuyệt đối, `--exec` trong tham số thêm
- Việc dở / backlog: toàn bộ trừ default_output_dir
- Cập nhật: 2026-12-23 · PR khung

### F-03 — Phân tích link

- Trạng thái: Đang làm (chưa code)
- Mục đích: yt-dlp -J, gợi ý trang hỗ trợ, dò link media trong HTML · Story: US-05, US-06, US-07 · Spec: `docs/spec/SPEC.md`
- Điểm vào: `src/app.rs` (tab Tải) · dự kiến src/analyze/, src/ui/download.rs
- Dữ liệu/state: MediaInfo (không lưu)
- Quyết định: sniffer dùng regex + url; link tìm được tải kèm `--referer`
- Test chính: test_US05/06/07_* với JSON/HTML giả (không dữ liệu thật)
- Cạm bẫy khi sửa: chỉ nhận http/https; HTML có link escape `\/`
- Việc dở / backlog: toàn bộ
- Cập nhật: 2026-12-23 · PR khung

### F-04 — Tải và hàng đợi

- Trạng thái: Đang làm (chưa code)
- Mục đích: danh sách link, tùy chọn riêng, chạy lần lượt, tiến độ, hủy, thử lại · Story: US-08, US-09, US-10 · Spec: `docs/spec/SPEC.md`
- Điểm vào: `src/process.rs` (command, kill_tree) · `src/app.rs` (tab Hàng đợi) · dự kiến src/queue/
- Dữ liệu/state: queue.json
- Quyết định: cú pháp `URL | video 720`; một mục một lúc
- Test chính: test_US08/09/10_* (dự kiến)
- Cạm bẫy khi sửa: hủy phải dừng cả ffmpeg con; mục đang chạy khi mở lại app → về Chờ
- Việc dở / backlog: toàn bộ
- Cập nhật: 2026-12-23 · PR khung

### F-05 — Help trong app

- Trạng thái: Đang làm (chưa code)
- Mục đích: tóm tắt flow và chi tiết tùy chọn ngay trong app · Story: US-11 · Spec: `docs/spec/SPEC.md`
- Điểm vào: `src/app.rs` (tab Help) · `src/ui/mod.rs` · dự kiến docs/guide/HELP.md nhúng bằng include_str!
- Dữ liệu/state: không
- Quyết định: một nguồn duy nhất HELP.md, render markdown đơn giản
- Test chính: test_US11_* (dự kiến)
- Cạm bẫy khi sửa: đổi tùy chọn F-02/F-04 phải sửa HELP.md cùng PR
- Việc dở / backlog: toàn bộ
- Cập nhật: 2026-12-23 · PR khung

