# PROJECT — DownloadVideo

- Mục đích: app desktop macOS/Windows tải video, mp3 từ link (YouTube, Facebook, Dailymotion…) qua yt-dlp + ffmpeg do app tự quản lý.
- Stack: Rust edition 2024 · eframe/egui 0.38 · directories 6 `[Evidence: Cargo.toml]`
- Version app: v0.1.0 · Repo: lanhmanh/claude-downloadvideo (PUBLIC) · Nền tảng: macOS arm64/x86_64, Windows x64
- Lệnh: build `cargo build --release` · chạy `cargo run --release` · test `cargo test` · lint `cargo fmt --check && cargo clippy --all-targets -- -D warnings`
- Thư mục: `src/main.rs` khởi động · `src/app.rs` tab · `src/ui/` giao diện · `src/paths.rs` · `src/process.rs` tiến trình con · `src/fonts.rs`
- Quy ước: test đặt tên `test_USxx_*`; mọi việc nặng ở luồng nền + mpsc; tiến trình con chỉ qua `process::command` (không shell).
- Repo public: email commit = noreply GitHub (đã đặt trong `.git/config` cục bộ); `docs/history/`, `.env` không commit; chạy sub-agent `security-reviewer` + `security-check.sh` trước mỗi lần push.
- Tài liệu: `README.md` · `docs/spec/` · `docs/adr/` · `docs/guide/`
