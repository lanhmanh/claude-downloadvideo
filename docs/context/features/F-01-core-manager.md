# F-01 — Quản lý core (yt-dlp, ffmpeg)

- Trạng thái: Đang làm (chưa code)
- Mục đích: tải, kiểm SHA256, cảnh báo bản mới, cập nhật core · Story: US-01, US-02 · Spec: `docs/spec/SPEC.md`
- Điểm vào: `src/paths.rs` (bin_dir, data_dir) · `src/process.rs` · dự kiến src/core_mgr/ (chưa tạo)
- Dữ liệu/state: thư mục dữ liệu/bin, core-state.json (phiên bản, lần kiểm cuối)
- Quyết định: ADR-0002; nguồn ffmpeg macOS phải parse HTML trang chủ martin-riedl.de (không có URL latest cố định)
- Test chính: `test_US01_*`, `test_US02_*` (dự kiến)
- Cạm bẫy khi sửa: không ghi đè bản đang có khi checksum sai; Windows phải giải nén `bin/ffmpeg.exe` từ thư mục con trong zip; không log `DV_GITHUB_TOKEN`
- Việc dở / backlog: toàn bộ
- Cập nhật: 2026-12-23 · PR khung
