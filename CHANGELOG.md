# Changelog

Định dạng theo [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/), version theo SemVer.

## [Unreleased]
### Added
- Tài liệu INIT: SPEC, USER-STORY, ARCHITECTURE, ADR-0001 (egui), ADR-0002 (core tự quản lý).
- Script dòng lệnh tạm `scripts/dl.sh` và `scripts/yt-dlp.conf` (sửa lỗi tên file quá dài).
- Sub-agent `security-reviewer` cho repo public.
- Khung app Rust + eframe/egui 0.38: cửa sổ 5 tab (Tải, Hàng đợi, Core, Cài đặt, Help), thư mục dữ liệu (`DV_DATA_DIR`), thư mục đầu ra mặc định `~/Downloads`, chạy tiến trình con không qua shell, font fallback cho tiếng Việt và CJK.
