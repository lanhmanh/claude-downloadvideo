# ADR-0001 — Giao diện bằng eframe/egui

- Ngày: 2026-12-22 · Trạng thái: Accepted
- Bối cảnh: cần app desktop Rust cho macOS và Windows, có tab, bảng hàng đợi, form tùy chọn và trang Help.
- Quyết định: eframe/egui 0.38.x (immediate mode), một binary cho mỗi nền tảng, không cần Node.js `[Confirmed: người dùng, 2026-12-22]`.
- Phương án đã loại: Tauri 2 — giao diện web đẹp hơn nhưng phải có thêm toolchain Node và frontend TS `[Ref: https://v2.tauri.app/blog/, 2026-12-22]`; Iced/Slint — không được đề xuất trong lượt chọn.
- Hệ quả: build đơn giản (`cargo build`). Giao diện mang kiểu công cụ. Help phải tự render markdown đơn giản. Font mặc định có thể thiếu glyph CJK, cần nạp font hệ thống `[AI assum]`.
