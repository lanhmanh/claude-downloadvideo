# DownloadVideo

App desktop cho macOS và Windows, viết bằng Rust (egui), dùng để tải video và mp3 từ link YouTube, Facebook, Dailymotion, TikTok và hơn 1.000 trang khác. Bên dưới app dùng [yt-dlp](https://github.com/yt-dlp/yt-dlp) và ffmpeg. App tự tải hai công cụ này, kiểm tra checksum, báo khi có bản mới và cập nhật bằng một nút bấm.

> Trạng thái: **v0.6.0, bản đầu tiên đủ tính năng.** Bản build sẵn cho macOS (universal) và Windows x64 ở [Releases](https://github.com/lanhmanh/claude-downloadvideo/releases). Đã chạy thử trên macOS Intel; Windows và macOS Apple Silicon chưa thử trên máy thật.

| Tính năng | Mô tả | Trạng thái |
|---|---|---|
| Core | Tự tải, kiểm tra và cập nhật yt-dlp, ffmpeg | Có (v0.2.0) |
| Tùy chọn đầu ra | Thư mục, Video / MP3 / Cả hai, chất lượng, mẫu tên file | Có (v0.3.0) |
| Phân tích link | Xem thông tin, định dạng; dò link video thật trong trang | Có (v0.4.0) |
| Hàng đợi | Dán nhiều link, mỗi link một tùy chọn, tải lần lượt | Có (v0.5.0) |
| Help | Hướng dẫn ngay trong app | Có (v0.6.0) |

<a id="install"></a>
## Cài đặt

### Yêu cầu
| Thành phần | Phiên bản |
|---|---|
| macOS | 10.15 trở lên (Apple Silicon hoặc Intel) |
| Windows | 10/11 x64 |
| Rust (chỉ khi tự build) | 1.85 trở lên: <https://www.rust-lang.org/tools/install> |
| Windows, khi tự build | Visual Studio Build Tools, workload "Desktop development with C++" |

<a id="download"></a>
### Tải bản build sẵn
| Hệ điều hành | File trong [Releases](https://github.com/lanhmanh/claude-downloadvideo/releases) | Cách cài |
|---|---|---|
| macOS 10.15+ (Intel và Apple Silicon) | `DownloadVideo-<version>-macos-universal.zip` | Giải nén, kéo `DownloadVideo.app` vào Applications |
| Windows 10/11 x64 | `DownloadVideo-<version>-windows-x64.zip` | Giải nén, chạy `DownloadVideo.exe` |

Kiểm file tải về khớp checksum trong file `.sha256` đi kèm: macOS `shasum -a 256 <file.zip>`, Windows PowerShell `Get-FileHash <file.zip>`.

### Build từ source
| # | Bước | Lệnh | Kết quả mong đợi |
|---|---|---|---|
| 1 | Kiểm tra Rust | `cargo --version` | `cargo 1.85` trở lên |
| 2 | Lấy source | `git clone https://github.com/lanhmanh/claude-downloadvideo.git && cd claude-downloadvideo` | Có file `Cargo.toml` |
| 3 | Build | `cargo build --release` | Có `target/release/downloadvideo` (Windows: `downloadvideo.exe`) |
| 4 | Chạy | `cargo run --release` | Cửa sổ app mở với 5 tab: Tải, Hàng đợi, Core, Cài đặt, Help |
| 5 | Kiểm thử (tùy chọn) | `cargo test` | Tất cả test pass |

<a id="package"></a>
### Đóng gói bản phát hành (script)
| Script | Chạy trên | Kết quả trong `dist/` |
|---|---|---|
| `scripts/build-macos.sh` | macOS | `DownloadVideo-<version>-macos-universal.zip` + `.sha256` (app universal, ký ad-hoc) |
| `scripts/build-macos.sh --arch x86_64` hoặc `--arch arm64` | macOS | Bản một kiến trúc, không cần thêm target |
| `scripts/build-windows.sh` | macOS/Linux (build chéo) hoặc Windows Git Bash | `DownloadVideo-<version>-windows-x64.zip` + `.sha256` |

Script chạy `cargo test` trước (bỏ bằng `--no-test`), build `--locked --release`, tự thêm target Rust còn thiếu. Cần chuẩn bị một lần:
- Bản universal và build chéo Windows cần [rustup](https://rustup.rs). Rust cài bằng Homebrew chỉ build được cho kiến trúc của máy. Trên macOS: `brew install rustup mingw-w64`, rồi `rustup toolchain install stable`.
- Build chéo Windows cần mingw-w64 (`x86_64-w64-mingw32-gcc`). Trên máy Windows, script dùng target MSVC, cần Visual Studio Build Tools.

### Lần đầu mở app
- **macOS:** bản build chưa ký số. Nếu máy báo "không xác minh được nhà phát triển", chuột phải vào app → Open, hoặc vào System Settings → Privacy & Security → Open Anyway.
- **Windows:** nếu SmartScreen cảnh báo, bấm More info → Run anyway.
- Lần đầu mở app, banner đỏ báo **Thiếu core** → bấm **Tải core**. App tải yt-dlp (khoảng 35 MB) và ffmpeg kèm ffprobe (khoảng 130 MB trên macOS), kiểm SHA256 từng file rồi mới cài.
- Máy đã có ffmpeg và ffprobe (MacPorts, Homebrew hoặc trong PATH) thì app dùng luôn bản đó: tìm theo PATH, rồi `/opt/local/bin` (MacPorts), `/opt/homebrew/bin`, `/usr/local/bin`. App chỉ nhận thư mục có cả ffmpeg và ffprobe **chạy được**; bản hỏng (ví dụ thiếu thư viện sau khi brew cleanup) bị bỏ qua và tab Core cảnh báo. Cột Nguồn ghi "Hệ thống", và bản này do brew/port cập nhật, app không cập nhật.

<a id="usage"></a>
## Sử dụng

Phần từ đây tới hết "Lỗi thường gặp" cũng hiển thị trong tab **Help** của app.

```mermaid
flowchart LR
  A[1. Tải core] --> B[2. Chọn tùy chọn đầu ra] --> C[3. Dán link, Phân tích] --> D[4. Thêm vào hàng đợi, Bắt đầu]
```

| # | Bước | Thao tác | Kết quả |
|---|---|---|---|
| 1 | Tải core | Banner đỏ hoặc tab **Core** → **Tải core**. Lần sau: banner vàng **Có bản mới** → **Cập nhật** | Tab Core hiện phiên bản, nguồn, bản mới nhất, đường dẫn |
| 2 | Tùy chọn | Tab **Cài đặt**: thư mục, kiểu đầu ra, chất lượng, mẫu tên → **Lưu** | Dòng "Xem trước" cập nhật ngay; mở lại app vẫn giữ cài đặt |
| 3 | Phân tích | Tab **Tải** → dán link → **Phân tích** | Thấy nguồn, tiêu đề, thời lượng, các định dạng |
| 4 | Tải | **Thêm vào hàng đợi** → tab **Hàng đợi** → **Bắt đầu** | Từng mục chạy lần lượt, có %, tốc độ, thời gian còn lại |

### Tab Core
| Thành phần | Ý nghĩa |
|---|---|
| Bảng công cụ | Phiên bản đang dùng, nguồn (App / Hệ thống / Chưa có), bản mới nhất, đường dẫn |
| **Tải core** / **Cập nhật** | Tải bản còn thiếu hoặc cũ hơn bản mới nhất. Sai SHA256 thì hủy và giữ bản cũ |
| **Kiểm tra ngay** | Kiểm bản mới ngay, không chờ hết 24 giờ |
| Tự kiểm bản mới mỗi 24 giờ | Bật sẵn. Tắt đi thì app không gọi mạng lúc mở |
| **Mở thư mục core** | Mở thư mục chứa yt-dlp, ffmpeg do app cài |

Nguồn tải: yt-dlp từ GitHub Releases chính thức (`SHA2-256SUMS`). ffmpeg cho Windows từ `yt-dlp/FFmpeg-Builds` (`checksums.sha256`), cho macOS từ `ffmpeg.martin-riedl.de` (file `.sha256` đi kèm).

### Tùy chọn đầu ra
| Tùy chọn | Giá trị | Mặc định |
|---|---|---|
| Thư mục | **Chọn…** hoặc gõ đường dẫn đầy đủ; chưa có thì yt-dlp tự tạo | `~/Downloads` (không có thì dùng thư mục home) |
| Kiểu | Video · MP3 · Cả hai (một file video và một file mp3 cùng tên; app tải video trước rồi tải riêng phần tiếng) | Video |
| Chất lượng video | Tốt nhất · 2160p · 1440p · 1080p · 720p · 480p · 360p | Tốt nhất |
| Định dạng video | mp4 · mkv | mp4 |
| Bitrate mp3 | 320 · 192 · 128 kbps | 192 |
| Mẫu tên file | Token của yt-dlp, xem bảng dưới | `%(uploader).40B - %(title).120B [%(id)s].%(ext)s` |
| Tham số yt-dlp thêm | Ví dụ `--cookies-from-browser chrome`, `--live-from-start`, `-S vcodec:h264`. Giá trị có khoảng trắng đặt trong nháy | trống |

**Mẫu tên file:**

| Token | Ý nghĩa |
|---|---|
| `%(title)s` | Tiêu đề |
| `%(uploader)s` | Kênh / người đăng |
| `%(id)s` | ID video |
| `%(upload_date)s` | Ngày đăng (YYYYMMDD) |
| `%(extractor_key)s` | Tên trang (Youtube, Facebook…) |
| `%(ext)s` | Đuôi file, bắt buộc có |
| `.120B` sau tên token | Cắt còn tối đa 120 byte, ví dụ `%(title).120B` |

Cài đặt lưu ở `settings.json` trong thư mục dữ liệu của app. Nút **Lưu** chỉ bật khi có thay đổi hợp lệ; **Hoàn tác** về bản đã lưu; **Khôi phục mặc định** điền lại giá trị mặc định. Mục **Tham số yt-dlp sẽ dùng** cho xem lệnh thật.

**Mẫu có sẵn:** Kênh - Tiêu đề [ID] (mặc định) · Kênh - Tiêu đề · Ngày - Tiêu đề · Chỉ ID. Dùng `/` trong mẫu để tạo thư mục con, ví dụ `[%(extractor_key)s]/%(title).120B.%(ext)s`. Mỗi thư mục con cần có chữ cố định ngoài token (ở đây là `[ ]`), để dữ liệu từ trang không biến thành `..`.

Nên giữ phần cắt theo byte (`.NB`). Caption Facebook hay tiêu đề tiếng Việt rất dài. macOS và Windows chỉ cho tên file tối đa 255 byte, mà mỗi ký tự có dấu tốn 2–3 byte. Vượt giới hạn này sẽ bị lỗi `File name too long`. Mẫu tên phải kết thúc bằng `%(ext)s`, không có thư mục `..`, không bắt đầu bằng `/`, `\`, `~`, ổ đĩa (`C:`) hay tiền tố `loại:` (`infojson:`…), không chứa biến môi trường (`$HOME`, `%USERPROFILE%`). Dấu `%` chỉ dùng cho token hoặc `%%`. Token chỉ nhận dạng đơn giản `%(tên)s`, `%(tên)d`, `%(tên).NB`; không nhận giá trị mặc định `|`, thay thế `&`, định dạng ngày `>`.

Ô tham số thêm không nhận link trơn (`https://…` không đi sau tùy chọn dạng `--x=`), vì yt-dlp sẽ tải link đó cùng mọi mục: dùng `--proxy=http://…`.

**Tham số bị chặn** trong ô tham số thêm, kể cả tên viết tắt (yt-dlp nhận `--exe` là `--exec`) và cờ ngắn ghép (`-xo`, `-4o`):

| Nhóm | Tùy chọn |
|---|---|
| App tự quản lý | `-o`/`--output`, `-P`/`--paths`, `--ffmpeg-location`, `--avconv-location`, `-U`/`--update`, `--update-to` |
| Chạy lệnh hoặc code ngoài | `--exec`, `--netrc-cmd`, `--downloader`, `--downloader-args`, `--postprocessor-args`/`--ppa`, `--use-postprocessor`, `--plugin-dirs`, `--alias`, `--js-runtimes`, `--remote-components` |
| Đọc ghi file ngoài thư mục tải | `--cookies`, `--download-archive`, `-a`/`--batch-file`, `--config-locations`, `--load-info-json`, `--print-to-file`, `--enable-file-urls`, `--cache-dir`, `--netrc-location`, `--write-pages`, `--load-pages` |
| Làm yếu bảo mật hoặc lộ cookie ra log | `--no-check-certificates`, `--legacy-server-connect`, `--prefer-insecure`, `--no-windows-filenames`, `--compat-options`, `--output-na-placeholder`, `-v`/`--verbose`, `--print-traffic`, `--dump-pages`, `-j`/`--dump-json`, `-J`/`--dump-single-json`, `-O`/`--print`, `--print-json`, `--write-info-json` (info JSON có thể chứa cookie khi dùng `--cookies-from-browser`) |
| Thông tin đăng nhập (sẽ bị lưu dạng chữ thường) | `-u`/`--username`, `-p`/`--password`, `-2`/`--twofactor`, `-n`/`--netrc`, `--video-password`, `--ap-*`, `--add-headers`, `--client-certificate*`. Video cần đăng nhập: dùng `--cookies-from-browser` |

### Hàng đợi: cú pháp dán nhiều link
Mỗi dòng một link. Muốn tùy chọn riêng cho link nào thì thêm sau dấu `|`:

```text
https://www.youtube.com/watch?v=XXXXXXXXXXX
https://www.facebook.com/reel/000000000000000 | video 720
https://www.dailymotion.com/video/xxxxxxx | mp3 320
https://vimeo.com/000000000 | both 1080
# dòng bắt đầu bằng # được bỏ qua
```

| Cú pháp sau `\|` | Ý nghĩa |
|---|---|
| (không có) | Dùng tùy chọn mặc định ở tab Cài đặt |
| `video [best\|2160\|1440\|1080\|720\|480\|360]` | Video, chất lượng tối đa (thiếu thì lấy mặc định) |
| `mp3 [320\|192\|128]` | Chỉ MP3, bitrate |
| `both [chất lượng video]` | Một file video và một file mp3 |

Dòng sai cú pháp được báo "Dòng N: …", các dòng đúng vẫn được thêm.

### Tab Hàng đợi
| Thao tác | Kết quả |
|---|---|
| Dán danh sách → **Thêm vào hàng đợi** | Các mục ở trạng thái **Chờ**, kèm nhãn tùy chọn |
| Tab Tải → **Thêm vào hàng đợi** / **Thêm tất cả** / link dò được | Mục mới dùng định dạng chọn ở ô **Định dạng khi thêm** (mặc định: theo Cài đặt), app chuyển sang tab Hàng đợi; link dò được gửi kèm `--referer` là trang gốc |
| **Bắt đầu** | Tải lần lượt từng mục Chờ, một mục một lúc; thanh tiến độ, tốc độ, thời gian còn lại |
| **Hủy** | Dừng yt-dlp và ffmpeg con, xóa file `.part` dở, mục thành **Đã hủy**, chuyển mục kế |
| **Thử lại** | Mục Lỗi hoặc Đã hủy về lại Chờ |
| **Log** | 100 dòng cuối của yt-dlp (đã che Cookie, Authorization) |
| **Dừng sau mục này** | Tải xong mục đang chạy thì dừng |
| **Xóa mục đã xong**, **Mở thư mục tải** | Dọn danh sách, mở thư mục đầu ra |

- Hàng đợi lưu ở `queue.json` trong thư mục dữ liệu sau mỗi thay đổi. Mở lại app thấy các mục Chờ, Lỗi, Đã hủy; mục đang tải dở trở về Chờ.
- Thư mục, mẫu tên, tham số thêm lấy theo cài đặt đã lưu lúc mục bắt đầu tải; kiểu và chất lượng cố định từ lúc thêm.
- Bấm **Cập nhật** core khi đang tải: app chờ mục hiện tại xong mới thay core, trong lúc đó không bắt đầu mục mới.
- Mỗi lần tải app chạy `yt-dlp --ignore-config --newline --progress-template … --retries 10 --fragment-retries 10 --no-mtime --ffmpeg-location <thư mục ffmpeg>` kèm tham số đầu ra, rồi `-- URL`.

### Tab Tải: phân tích link
| Thao tác | Kết quả |
|---|---|
| Dán link → **Phân tích** (hoặc Enter) | Nguồn, tiêu đề, kênh, thời lượng, trạng thái live; mục **Định dạng** liệt kê ID, đuôi, độ phân giải, codec, dung lượng (`~` là ước tính) |
| Link playlist | Số video và danh sách tiêu đề, thời lượng |
| Ô **Định dạng khi thêm** | Chọn **Theo Cài đặt** (mặc định), **Video**, **MP3** hoặc **Cả hai**, rồi chọn độ phân giải, đuôi, bitrate MP3. Áp dụng cho Thêm vào hàng đợi, Thêm tất cả và link dò được. Mỗi lần phân tích link mới, ô trở về Theo Cài đặt |
| Link không phải http/https | Báo lỗi ngay, không chạy yt-dlp |
| Lỗi khác (riêng tư, cần đăng nhập, bị chặn vùng) | Dòng lỗi của yt-dlp; thử cập nhật core hoặc thêm `--cookies-from-browser chrome` ở tab Cài đặt |

Khi phân tích, app chạy `yt-dlp --ignore-config -J --flat-playlist` kèm tham số thêm ở tab Cài đặt, tối đa 180 giây. File config riêng của yt-dlp trên máy không được dùng.

### Trang hỗ trợ và cách dò link video
- yt-dlp hỗ trợ hơn 1.000 trang. Tab **Tải** → **Trang hỗ trợ** có bảng 10 trang phổ biến kèm ghi chú (cần cookie, live…), và nút **Xem danh sách đầy đủ của yt-dlp** có ô tìm.
- Gặp `Unsupported URL`: trước tiên cập nhật core, rồi bấm **Dò link trong trang**. App tải HTML của trang (tối đa 5 MB) và tìm link `.m3u8`, `.mpd`, `.mp4`, `.webm`, `og:video`, thẻ `<video>` / `<source>`, kể cả link viết dạng `https:\/\/` trong JSON. Mỗi link ghi cách tìm thấy, có nút **Sao chép**. Dán link `.m3u8`/`.mp4` đó vào ô phân tích để xem định dạng. Khi tải từ hàng đợi, app gửi kèm referer là trang gốc.
- Bộ dò chỉ đọc HTML tĩnh: link do JavaScript tạo sau khi trang tải xong thì không thấy, dùng cách dò tay bên dưới.
- Dò tay bằng trình duyệt: mở DevTools (F12) → tab Network → lọc `m3u8` hoặc `mpd` → phát video → copy URL → dán vào app.
- Video có DRM (Netflix, nhiều trang phim bản quyền) thì không tải được.

<a id="config"></a>
## Cấu hình (tùy chọn)
App không cần token hay secret nào. Biến môi trường dưới đây đặt trên máy, không commit lên repo (mẫu ở `.env.example`).

| Biến | Ý nghĩa | Ví dụ |
|---|---|---|
| `DV_DATA_DIR` | Đổi thư mục lưu core, cài đặt và hàng đợi | `/tmp/dv-test` |

Thư mục dữ liệu mặc định: macOS `~/Library/Application Support/DownloadVideo/`, Windows `%APPDATA%\DownloadVideo\data\`.

<a id="troubleshoot"></a>
## Lỗi thường gặp
| Triệu chứng | Cách xử lý |
|---|---|
| `File name too long` | Dùng mẫu tên có cắt byte, ví dụ `%(title).120B` |
| `Unsupported URL` | Cập nhật core → Dò link trong trang → dò tay bằng DevTools |
| Video riêng tư, cần đăng nhập | Tham số thêm: `--cookies-from-browser chrome` (hoặc `firefox`, `edge`, `safari`) |
| Video AV1 không phát được trên máy cũ | Tham số thêm: `-S vcodec:h264` |
| Tải core báo sai checksum | App đã hủy file tải và giữ nguyên bản cũ. Bấm Tải core lại; vẫn lỗi thì có thể nguồn đang cập nhật, thử lại sau |
| Ra hai file `.fNNN.mp4` riêng (hình, tiếng), mục báo Lỗi "chưa ghép hình và tiếng" | ffmpeg không chạy được. Tab Core → **Kiểm tra ngay** (app bỏ qua bản hỏng) hoặc **Tải core**, rồi **Thử lại**. Ghép tay hai file đã có (giữ ngoặc kép vì tên file có dấu cách, `[`): `ffmpeg -i "<hình>.fNNN.mp4" -i "<tiếng>.fNNN.mp4" -map 0:v -map 1:a -c copy "<tên>.mp4"` |
| Không tải được core (mạng, proxy) | Kiểm tra mạng, hoặc cài ffmpeg bằng `brew install ffmpeg` rồi bấm Kiểm tra ngay |

## Gỡ cài đặt
Xóa file app, rồi xóa thư mục dữ liệu ở mục [Cấu hình](#config). Video đã tải không bị xóa.

## Script dòng lệnh
`scripts/dl.sh` dùng trực tiếp yt-dlp cài sẵn trên máy (macOS/Linux): `./scripts/dl.sh -i URL` để phân tích, `./scripts/dl.sh URL` để tải. Xem đầu file để biết thêm tùy chọn.

## Lưu ý
Chỉ tải nội dung bạn có quyền sử dụng. App không vượt DRM và không gửi dữ liệu sử dụng đi đâu. License: [MIT](LICENSE).
