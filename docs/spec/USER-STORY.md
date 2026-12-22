# USER STORY — DownloadVideo

- Version: v1.0 · Liên quan: SPEC.md (F-01…F-05)

## Bảng story

| ID | Story | Feature | Ưu tiên |
|---|---|---|---|
| US-01 | Là người dùng mới, tôi muốn app tự tải yt-dlp và ffmpeg để không phải cài tay | F-01 | Must |
| US-02 | Là người dùng, tôi muốn được báo khi yt-dlp có bản mới và cập nhật bằng một nút để link không bị hỏng khi trang đổi cấu trúc | F-01 | Must |
| US-03 | Là người dùng, tôi muốn chọn thư mục, kiểu đầu ra (video, mp3, cả hai) và chất lượng để nhận đúng file cần | F-02 | Must |
| US-04 | Là người dùng, tôi muốn đặt tên file theo mẫu, và tên dài vẫn tải được | F-02 | Must |
| US-05 | Là người dùng, tôi muốn dán link và xem nguồn, tiêu đề, thời lượng, các định dạng trước khi tải | F-03 | Must |
| US-06 | Là người dùng, tôi muốn xem danh sách trang được hỗ trợ và gợi ý trang phổ biến | F-03 | Must |
| US-07 | Là người dùng, tôi muốn app dò link video thật khi trang không được yt-dlp hỗ trợ | F-03 | Must |
| US-08 | Là người dùng, tôi muốn dán nhiều link, mỗi link một tùy chọn, và app tải lần lượt | F-04 | Must |
| US-09 | Là người dùng, tôi muốn xem tiến độ, hủy, thử lại từng mục | F-04 | Must |
| US-10 | Là người dùng, tôi muốn đóng app rồi mở lại mà hàng đợi vẫn còn | F-04 | Must |
| US-11 | Là người dùng, tôi muốn đọc hướng dẫn ngắn gọn ngay trong app | F-05 | Must |

## US-01 — Tải core lần đầu
```mermaid
sequenceDiagram
  actor U as Người dùng
  participant UI as UI (egui)
  participant CM as core_mgr (luồng nền)
  participant GH as GitHub / trang build ffmpeg
  U->>UI: Mở app
  UI->>CM: detect()
  CM-->>UI: Thiếu yt-dlp, ffmpeg
  UI-->>U: Banner "Thiếu core" + nút Tải core
  U->>UI: Bấm Tải core
  UI->>CM: install(YtDlp), install(Ffmpeg)
  CM->>GH: Tải binary + file checksum (HTTPS)
  CM->>CM: So SHA256, giải nén, chmod +x, thay bản cũ an toàn
  CM-->>UI: Tiến độ %, rồi phiên bản đã cài
```
**Acceptance criteria**
- AC-01.1 Given máy chưa có core, When mở app, Then thấy banner thiếu core và nút "Tải core".
- AC-01.2 Given bấm "Tải core", When tải xong và SHA256 khớp, Then tab Core hiện phiên bản yt-dlp và ffmpeg, banner biến mất.
- AC-01.3 Given SHA256 không khớp, When tải xong, Then file tạm bị xóa, báo lỗi, không ghi đè bản đang có.
- AC-01.4 Given ffmpeg đã có trong PATH, When detect, Then dùng bản đó và ghi rõ nguồn "PATH".

**Luồng lỗi**
| Lỗi | Hành vi mong đợi |
|---|---|
| Mất mạng | Báo lỗi, giữ nguyên trạng thái, cho bấm lại |
| GitHub giới hạn lượt gọi (HTTP 403/429) | Báo "thử lại sau hoặc đặt DV_GITHUB_TOKEN" |
| Không ghi được thư mục dữ liệu | Báo đường dẫn và lỗi quyền |

**Test tương ứng:** `test_US01_*`

## US-02 — Cảnh báo và cập nhật core
**Acceptance criteria**
- AC-02.1 Given yt-dlp đang ở bản cũ hơn bản trên GitHub, When app kiểm bản mới, Then hiện banner vàng có phiên bản mới và nút "Cập nhật".
- AC-02.2 Given đã kiểm trong 24 giờ qua, When mở app, Then không gọi mạng lại (trừ khi bấm "Kiểm tra ngay").
- AC-02.3 Given đang có mục tải chạy, When bấm Cập nhật, Then app chờ mục đó xong mới thay core.
- AC-02.4 So sánh phiên bản dạng ngày `YYYY.MM.DD[.N]` đúng thứ tự (`2026.12.12` mới hơn `2026.10.26`).

**Test tương ứng:** `test_US02_*`

## US-03 — Kiểu đầu ra và chất lượng
**Acceptance criteria**
- AC-03.1 Given chưa đổi cài đặt, When mở app, Then thư mục đầu ra là `~/Downloads` của người dùng (Windows `%USERPROFILE%\Downloads`); máy không có thư mục này thì dùng thư mục home.
- AC-03.2 Given kiểu Video 720p mp4, Then tham số là `-f "bv*[height<=720]+ba/b[height<=720]" --merge-output-format mp4`.
- AC-03.3 Given kiểu MP3 192, Then tham số là `-f ba/b -x --audio-format mp3 --audio-quality 192K`.
- AC-03.4 Given kiểu Cả hai, Then ra một file video và một file mp3 cùng tên gốc.
- AC-03.5 Cài đặt được lưu và nạp lại khi mở app.

**Test tương ứng:** `test_US03_*`

## US-04 — Mẫu tên file
**Acceptance criteria**
- AC-04.1 Mẫu mặc định là `%(uploader).40B - %(title).120B [%(id)s].%(ext)s`.
- AC-04.2 Given tiêu đề 1.144 byte tiếng Việt, When tải, Then tên file ≤ 255 byte và không lỗi `File name too long`.
- AC-04.3 Given mẫu chứa `..` hoặc bắt đầu bằng `/`, `\`, `C:`, Then báo lỗi, không cho lưu.
- AC-04.4 Có danh sách preset (chỉ ID, Kênh - Tiêu đề, Ngày - Tiêu đề) và bảng token hay dùng.

**Test tương ứng:** `test_US04_*`

## US-05 — Phân tích link
```mermaid
sequenceDiagram
  actor U as Người dùng
  participant UI as UI
  participant AN as analyze (luồng nền)
  participant Y as yt-dlp
  U->>UI: Dán link, bấm Phân tích
  UI->>AN: analyze(url)
  AN->>Y: yt-dlp -J --flat-playlist url
  Y-->>AN: JSON
  AN-->>UI: MediaInfo (nguồn, tiêu đề, thời lượng, live, formats, playlist)
  UI-->>U: Thẻ thông tin + bảng định dạng + nút Thêm vào hàng đợi
```
**Acceptance criteria**
- AC-05.1 Given link không phải http/https, Then báo lỗi, không chạy yt-dlp.
- AC-05.2 Given link hợp lệ, Then hiện nguồn (extractor), tiêu đề, kênh, thời lượng, trạng thái live, bảng định dạng (độ phân giải, codec, dung lượng ước tính).
- AC-05.3 Given link playlist, Then hiện số video và cho thêm tất cả vào hàng đợi.

**Test tương ứng:** `test_US05_*` (parse JSON mẫu không chứa dữ liệu cá nhân)

## US-06 — Danh sách trang hỗ trợ
**Acceptance criteria**
- AC-06.1 Có bảng gợi ý các trang phổ biến (YouTube, Facebook, Dailymotion, TikTok, Vimeo, X, Instagram, Twitch, Bilibili, SoundCloud) kèm ghi chú (cần cookie, live...).
- AC-06.2 Có ô tìm trong danh sách đầy đủ lấy từ `yt-dlp --list-extractors`.

**Test tương ứng:** `test_US06_*`

## US-07 — Dò link media
**Acceptance criteria**
- AC-07.1 Given yt-dlp báo `Unsupported URL`, Then app đề nghị "Dò link trong trang".
- AC-07.2 Given HTML chứa `.m3u8`, `.mpd`, `.mp4`, `og:video`, `<video src>`, `<source src>` (kể cả dạng escape `\/`), Then liệt kê link tuyệt đối, bỏ trùng, ghi cách tìm thấy.
- AC-07.3 Chọn một link → thêm vào hàng đợi, tải bằng yt-dlp (generic extractor) với tham số `--referer` là trang gốc.

**Test tương ứng:** `test_US07_*` (HTML mẫu)

## US-08 — Hàng đợi từ danh sách
**Acceptance criteria**
- AC-08.1 Mỗi dòng: `URL` (dùng tùy chọn mặc định) hoặc `URL | <video|mp3|both> [chất lượng]`. Dòng trống hoặc bắt đầu bằng `#` bị bỏ qua.
- AC-08.2 Dòng sai cú pháp → báo "Dòng N: …", các dòng đúng vẫn được thêm.
- AC-08.3 Chạy lần lượt từng mục, một mục một lúc.

**Test tương ứng:** `test_US08_*`

## US-09 — Tiến độ, hủy, thử lại
**Acceptance criteria**
- AC-09.1 Mục đang chạy hiện %, tốc độ, ETA lấy từ `--progress-template`.
- AC-09.2 Bấm Hủy → dừng tiến trình yt-dlp (và tiến trình con), trạng thái Đã hủy, chuyển mục kế.
- AC-09.3 Mục Lỗi có nút Thử lại và xem log (100 dòng cuối).

**Test tương ứng:** `test_US09_*`

## US-10 — Lưu hàng đợi
**Acceptance criteria**
- AC-10.1 Hàng đợi ghi ra `queue.json` sau mỗi thay đổi; mở lại app thấy các mục Chờ, Lỗi, Đã hủy; mục đang chạy dở trở về Chờ.

**Test tương ứng:** `test_US10_*`

## US-11 — Help
**Acceptance criteria**
- AC-11.1 Tab Help có: tóm tắt flow 4 bước, chi tiết mọi tùy chọn F-02, token mẫu tên file, cú pháp hàng đợi, lỗi thường gặp, cách grab link thủ công bằng DevTools.
- AC-11.2 Nội dung lấy từ `docs/guide/HELP.md` (nhúng lúc build), không có bản thứ hai để khỏi lệch.

**Test tương ứng:** `test_US11_*`
