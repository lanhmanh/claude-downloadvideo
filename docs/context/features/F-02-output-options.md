# F-02 — Tùy chọn đầu ra

- Trạng thái: Đang làm (chưa code)
- Mục đích: thư mục (mặc định ~/Downloads), kiểu Video/MP3/Cả hai, chất lượng, mẫu tên · Story: US-03, US-04 · Spec: `docs/spec/SPEC.md`
- Điểm vào: `src/paths.rs` (default_output_dir) · dự kiến src/options.rs, src/settings.rs, src/ui/settings.rs
- Dữ liệu/state: settings.json trong thư mục dữ liệu
- Quyết định: mẫu tên mặc định cắt byte `%(uploader).40B - %(title).120B [%(id)s].%(ext)s` (lỗi Errno 63 ngày 2026-12-22)
- Test chính: `src/paths.rs` test_US03_*; test_US04_* (dự kiến)
- Cạm bẫy khi sửa: cắt theo byte (`.NB`), không theo ký tự; chặn `..`, đường dẫn tuyệt đối, `--exec` trong tham số thêm
- Việc dở / backlog: toàn bộ trừ default_output_dir
- Cập nhật: 2026-12-23 · PR khung
