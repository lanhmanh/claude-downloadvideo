# GUIDE — DownloadVideo

- Version: v1.0 · Trạng thái: [DRAFT]
- Cài đặt, build, chạy nhanh: xem `README.md`. File này chỉ chứa phần chi tiết, không chép lại README. Hướng dẫn hiển thị trong app nằm ở `docs/guide/HELP.md` (F-05).

## Tóm tắt flow
```mermaid
flowchart LR
  I[1. Cài đặt + chạy] --> K[2. Tải core] --> C[3. Cấu hình] --> U[4. Phân tích + tải]
  U -. core cũ .-> N[5. Cập nhật core / app]
  N -. lỗi .-> T[6. Lỗi thường gặp]
```

| # | Bước | Lần đầu | Lần sau | Chi tiết |
|---|---|---|---|---|
| 1 | Cài đặt, build, chạy | Bảng "Bắt đầu nhanh" | Bỏ qua | [README](../../README.md#quick-start) |
| 2 | Tải core | Tab Core → Tải core | Khi có banner vàng → Cập nhật | [→](#core) |
| 3 | Cấu hình | Thư mục, kiểu đầu ra, chất lượng, mẫu tên | Chỉ khi muốn đổi | [→](#config) |
| 4 | Phân tích + tải | Dán link → Phân tích → Thêm vào hàng đợi → Bắt đầu | Như lần đầu | [→](#usage) |
| 5 | Nâng cấp | — | Đọc CHANGELOG → pull → build | [→](#upgrade) |
| 6 | Có lỗi | [Lỗi thường gặp](#troubleshoot) | [Rollback](#upgrade) | |

<a id="checklist-first-install"></a>
## Checklist cài đặt lần đầu
- [ ] `cargo --version` chạy được → [README](../../README.md#quick-start)
- [ ] `cargo build --release` exit code 0, có file `target/release/downloadvideo`
- [ ] (Tùy chọn) `.env` tạo từ `.env.example` → [chi tiết](#config)
- [ ] Mở app, tab Core hiện phiên bản yt-dlp và ffmpeg sau khi bấm Tải core → [chi tiết](#core)
- [ ] `cargo test` pass
- [ ] Thử từng tính năng F-02…F-05, mỗi tính năng ra đúng kết quả nêu trong mục → [chi tiết](#usage)

<a id="checklist-upgrade"></a>
## Checklist những lần sau (nâng cấp)
- [ ] Đọc `CHANGELOG.md`: có breaking hay biến env mới không → [chi tiết](#upgrade)
- [ ] `git pull && cargo build --release` exit code 0
- [ ] Thêm biến env mới vào `.env` nếu có → [chi tiết](#config)
- [ ] `cargo test` pass, app hiển thị version mới ở tab Help → [chi tiết](#usage)
- [ ] Có lỗi → [Lỗi thường gặp](#troubleshoot) hoặc [Rollback](#upgrade)

<a id="config"></a>
## 1. Cấu hình nâng cao
| Biến hoặc cài đặt | Mặc định | Khi nào đổi |
|---|---|---|
| `DV_DATA_DIR` | Thư mục dữ liệu của app (ARCHITECTURE §1) | Chạy test hoặc bản portable |
| `DV_GITHUB_TOKEN` | trống | Bị báo giới hạn lượt gọi GitHub khi kiểm bản mới |
| Cài đặt → Tự kiểm bản mới | Bật, mỗi 24 giờ | Muốn app không gọi mạng khi mở |
| Cài đặt → Đường dẫn ffmpeg | Tự dò (bản app tải hoặc PATH) | Muốn dùng bản ffmpeg riêng |

<a id="usage"></a>
## 2. Sử dụng theo tính năng
<a id="core"></a>
### F-01 — Core (US-01, US-02)
1. Tab **Core** → **Tải core** → thấy tiến độ, rồi phiên bản yt-dlp và ffmpeg, cột Nguồn ghi "App" hoặc "PATH".
2. Có banner vàng "Có bản mới" → **Cập nhật** → phiên bản mới hiện trong tab Core.

### F-02 — Tùy chọn đầu ra (US-03, US-04) [DRAFT]
1. Tab **Cài đặt** → chọn thư mục (mặc định `~/Downloads`), kiểu đầu ra, chất lượng → dòng "Xem trước tên file" cập nhật ngay.
2. Chọn preset mẫu tên hoặc tự nhập → mẫu sai thì báo lỗi đỏ dưới ô nhập.

### F-03 — Phân tích link (US-05, US-06, US-07) [DRAFT]
1. Tab **Tải** → dán link → **Phân tích** → thấy nguồn, tiêu đề, thời lượng, bảng định dạng.
2. Báo "trang chưa được hỗ trợ" → **Dò link trong trang** → chọn một link media → **Thêm vào hàng đợi**.

### F-04 — Hàng đợi (US-08, US-09, US-10) [DRAFT]
1. Tab **Hàng đợi** → dán danh sách (cú pháp trong Help) → **Thêm** → các mục ở trạng thái Chờ.
2. **Bắt đầu** → từng mục chạy lần lượt, hiện %, tốc độ, ETA → Xong thì có nút mở thư mục.

### F-05 — Help (US-11) [DRAFT]
1. Tab **Help** → đọc tóm tắt flow, chi tiết tùy chọn, cú pháp hàng đợi, lỗi thường gặp.

<a id="troubleshoot"></a>
## 3. Lỗi thường gặp
| Triệu chứng | Nguyên nhân | Cách xử lý |
|---|---|---|
| `File name too long` (`Errno 63` trên macOS) | Tiêu đề, ví dụ caption Facebook, dài hơn 255 byte | Mẫu tên có cắt byte `%(title).120B` (mặc định của app) `[Evidence: tái hiện 2026-12-22]` |
| `Unsupported URL` | yt-dlp chưa hỗ trợ trang | Cập nhật core → Dò link trong trang → xem Help mục grab link thủ công |
| Video riêng tư hoặc cần đăng nhập | Thiếu cookie | Ô tham số thêm: `--cookies-from-browser chrome` (F-06 trong backlog) |
| macOS: "không thể mở vì không xác minh được nhà phát triển" | Bản build không ký số | Chuột phải vào app → Open, hoặc System Settings → Privacy & Security → Open Anyway `[AI assum]` |
| Video AV1 phát không được trên máy cũ | Codec AV1 | Ô tham số thêm: `-S vcodec:h264` |

<a id="upgrade"></a>
## 4. Nâng cấp và rollback
- Nâng cấp app: `git pull && cargo build --release`. Đọc `CHANGELOG.md` trước.
- Rollback app: `git checkout v<bản trước> && cargo build --release`. `settings.json` và `queue.json` giữ nguyên.
- Rollback core: xóa thư mục `bin/` trong thư mục dữ liệu rồi Tải core lại.

<a id="uninstall"></a>
## 5. Gỡ cài đặt / dọn dữ liệu
- Xóa file app, rồi xóa thư mục dữ liệu: macOS `~/Library/Application Support/<id app>/` · Windows `%APPDATA%\<id app>\`. Video đã tải ở thư mục đầu ra không bị xóa.
