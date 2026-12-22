# F-03 — Phân tích link

- Trạng thái: Đang làm (chưa code)
- Mục đích: yt-dlp -J, gợi ý trang hỗ trợ, dò link media trong HTML · Story: US-05, US-06, US-07 · Spec: `docs/spec/SPEC.md`
- Điểm vào: `src/app.rs` (tab Tải) · dự kiến src/analyze/, src/ui/download.rs
- Dữ liệu/state: MediaInfo (không lưu)
- Quyết định: sniffer dùng regex + url; link tìm được tải kèm `--referer`
- Test chính: test_US05/06/07_* với JSON/HTML giả (không dữ liệu thật)
- Cạm bẫy khi sửa: chỉ nhận http/https; HTML có link escape `\/`
- Việc dở / backlog: toàn bộ
- Cập nhật: 2026-12-23 · PR khung
