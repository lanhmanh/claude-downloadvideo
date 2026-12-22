# F-04 — Tải và hàng đợi

- Trạng thái: Đang làm (chưa code)
- Mục đích: danh sách link, tùy chọn riêng, chạy lần lượt, tiến độ, hủy, thử lại · Story: US-08, US-09, US-10 · Spec: `docs/spec/SPEC.md`
- Điểm vào: `src/process.rs` (command, kill_tree) · `src/app.rs` (tab Hàng đợi) · dự kiến src/queue/
- Dữ liệu/state: queue.json
- Quyết định: cú pháp `URL | video 720`; một mục một lúc
- Test chính: test_US08/09/10_* (dự kiến)
- Cạm bẫy khi sửa: hủy phải dừng cả ffmpeg con; mục đang chạy khi mở lại app → về Chờ
- Việc dở / backlog: toàn bộ
- Cập nhật: 2026-12-23 · PR khung
