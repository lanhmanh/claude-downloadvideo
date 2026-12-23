//! Tùy chọn đầu ra (F-02): kiểu, chất lượng, mẫu tên, tham số thêm.
//! Chỉ dựng danh sách tham số; chạy yt-dlp là việc của hàng đợi (F-04).

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Mẫu tên mặc định: cắt theo byte để tên file không vượt 255 byte (AC-04.1, AC-04.2).
pub const DEFAULT_TEMPLATE: &str = "%(uploader).40B - %(title).120B [%(id)s].%(ext)s";

/// Preset mẫu tên (AC-04.4): (nhãn, mẫu).
pub const TEMPLATE_PRESETS: [(&str, &str); 4] = [
    ("Kênh - Tiêu đề [ID] (mặc định)", DEFAULT_TEMPLATE),
    ("Kênh - Tiêu đề", "%(uploader).40B - %(title).150B.%(ext)s"),
    ("Ngày - Tiêu đề", "%(upload_date)s - %(title).150B.%(ext)s"),
    ("Chỉ ID", "%(id)s.%(ext)s"),
];

/// Token hay dùng (AC-04.4): (token, ý nghĩa).
pub const TEMPLATE_TOKENS: [(&str, &str); 8] = [
    ("%(title).120B", "Tiêu đề, cắt còn 120 byte"),
    ("%(uploader).40B", "Kênh hoặc người đăng, cắt còn 40 byte"),
    ("%(id)s", "Mã video trên trang"),
    ("%(upload_date)s", "Ngày đăng, dạng YYYYMMDD"),
    ("%(extractor_key)s", "Tên trang (Youtube, Facebook…)"),
    ("%(height)sp", "Độ cao khung hình, ví dụ 720p"),
    ("%(playlist_index)s", "Số thứ tự trong playlist"),
    ("%(ext)s", "Đuôi file, bắt buộc ở cuối mẫu"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputKind {
    #[default]
    Video,
    Audio,
    Both,
}

impl OutputKind {
    pub const ALL: [OutputKind; 3] = [OutputKind::Video, OutputKind::Audio, OutputKind::Both];

    pub fn label(self) -> &'static str {
        match self {
            OutputKind::Video => "Video",
            OutputKind::Audio => "MP3",
            OutputKind::Both => "Cả hai",
        }
    }
}

/// Chất lượng video: `None` là tốt nhất, `Some(h)` là cao tối đa h pixel.
pub const VIDEO_HEIGHTS: [Option<u32>; 7] = [
    None,
    Some(2160),
    Some(1440),
    Some(1080),
    Some(720),
    Some(480),
    Some(360),
];

pub const AUDIO_BITRATES: [u32; 3] = [320, 192, 128];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Container {
    #[default]
    Mp4,
    Mkv,
}

impl Container {
    pub const ALL: [Container; 2] = [Container::Mp4, Container::Mkv];

    pub fn ext(self) -> &'static str {
        match self {
            Container::Mp4 => "mp4",
            Container::Mkv => "mkv",
        }
    }
}

pub fn height_label(h: Option<u32>) -> String {
    h.map_or_else(|| "Tốt nhất".to_string(), |h| format!("{h}p"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputOptions {
    pub kind: OutputKind,
    pub max_height: Option<u32>,
    pub container: Container,
    pub audio_kbps: u32,
}

impl Default for OutputOptions {
    fn default() -> Self {
        Self {
            kind: OutputKind::Video,
            max_height: None,
            container: Container::Mp4,
            audio_kbps: 192,
        }
    }
}

impl OutputOptions {
    fn video_args(&self) -> Vec<String> {
        let format = match self.max_height {
            None => "bv*+ba/b".to_string(),
            Some(h) => format!("bv*[height<={h}]+ba/b[height<={h}]"),
        };
        vec![
            "-f".into(),
            format,
            "--merge-output-format".into(),
            self.container.ext().into(),
        ]
    }

    fn audio_args(&self) -> Vec<String> {
        vec![
            "-f".into(),
            "ba/b".into(),
            "-x".into(),
            "--audio-format".into(),
            "mp3".into(),
            "--audio-quality".into(),
            format!("{}K", self.audio_kbps),
        ]
    }

    /// Tham số chọn định dạng cho từng lần chạy yt-dlp. "Cả hai" là hai lần chạy
    /// (video rồi mp3): `-x -k` để lại file trung gian `.fNNN.*` (SPEC §6 #6, đã thử 2026-12-23).
    pub fn format_runs(&self) -> Vec<Vec<String>> {
        match self.kind {
            OutputKind::Video => vec![self.video_args()],
            OutputKind::Audio => vec![self.audio_args()],
            OutputKind::Both => vec![self.video_args(), self.audio_args()],
        }
    }
}

/// Lỗi mẫu tên (AC-04.3). Chuỗi trả về là thông báo cho người dùng.
pub fn validate_template(t: &str) -> Result<(), String> {
    let t = t.trim();
    if t.is_empty() {
        return Err("Mẫu tên không được để trống.".into());
    }
    if t.chars().any(char::is_control) {
        return Err("Mẫu tên không được chứa ký tự điều khiển.".into());
    }
    let b = t.as_bytes();
    let drive = b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':';
    if t.starts_with(['/', '\\', '~']) || drive {
        return Err(
            "Mẫu tên phải là đường dẫn tương đối, không bắt đầu bằng /, \\, ~ hoặc ổ đĩa.".into(),
        );
    }
    // yt-dlp mở rộng biến môi trường trong mẫu ($HOME, %USERPROFILE%) trước khi ghép với -P.
    if t.contains('$') {
        return Err("Mẫu tên không được chứa $ (biến môi trường).".into());
    }
    // `-o` nhận dạng `TYPES:TEMPLATE` (infojson:, subtitle:…) cho file phụ.
    let head = t.split(['/', '\\', '%']).next().unwrap_or_default();
    if head.contains(':') {
        return Err("Mẫu tên không được có tiền tố dạng \"loại:\".".into());
    }
    let literal = template_literal(t)?;
    let parts: Vec<&str> = literal.split(['/', '\\']).collect();
    if parts.iter().any(|p| p.trim() == "..") {
        return Err("Mẫu tên không được chứa thư mục \"..\".".into());
    }
    // Thư mục con chỉ gồm token có thể thành ".." nếu trang trả giá trị đó.
    if parts[..parts.len() - 1].iter().any(|p| {
        !p.chars()
            .any(|c| c != '.' && c != '\u{1}' && !c.is_whitespace())
    }) {
        return Err(
            "Mỗi thư mục con trong mẫu cần có chữ cố định ngoài token, ví dụ [%(uploader)s]/…"
                .into(),
        );
    }
    if !t.ends_with("%(ext)s") {
        return Err("Mẫu tên phải kết thúc bằng %(ext)s.".into());
    }
    Ok(())
}

/// Phần chữ cố định của mẫu: mỗi token `%(…)x` thành ký tự giữ chỗ `\u{1}`, `%%` thành `%`.
/// `%` lẻ (ví dụ `%USERPROFILE%`) hoặc `%` bên trong token bị từ chối.
fn template_literal(t: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = t;
    while let Some(pos) = rest.find('%') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        if let Some(r) = after.strip_prefix('%') {
            out.push('%');
            rest = r;
            continue;
        }
        let Some(inner) = after.strip_prefix('(') else {
            return Err(
                "Dấu % chỉ dùng cho token %(…)s hoặc %% (biến môi trường không được phép).".into(),
            );
        };
        let Some(close) = inner.find(')') else {
            return Err("Token thiếu dấu ) đóng.".into());
        };
        // Chỉ nhận dạng token đơn giản: tên trường (chữ, số, _ . , : -), cờ, độ rộng, `.N`,
        // rồi một ký tự định dạng s/d/B. Không nhận `|` (giá trị mặc định), `&`, `>` hay `[hlL]`
        // vì yt-dlp ăn thêm ký tự sau đó và giá trị mặc định có thể là `..`.
        let name = &inner[..close];
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_.,:-".contains(c))
        {
            return Err(format!(
                "Token %({name}) không hỗ trợ: chỉ dùng tên trường, ví dụ %(title)s."
            ));
        }
        let tail = &inner[close + 1..];
        let spec_len = tail
            .find(|c: char| !(c.is_ascii_digit() || ".-+# ".contains(c)))
            .unwrap_or(tail.len());
        if !valid_format_spec(&tail[..spec_len]) {
            return Err(format!(
                "Token %({name}) có độ rộng hoặc độ chính xác không hợp lệ (tối đa 3 chữ số)."
            ));
        }
        let conv = tail[spec_len..].chars().next();
        if !matches!(conv, Some('s' | 'd' | 'B')) {
            return Err(format!(
                "Token %({name}) cần kết thúc bằng s, d hoặc B, ví dụ %({name})s hoặc %({name}).120B."
            ));
        }
        let conv = spec_len;
        out.push('\u{1}');
        rest = &tail[conv + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Phần giữa `)` và ký tự định dạng, đúng thứ tự Python: `[#0+- ]*\d{0,3}(\.\d{1,3})?`.
fn valid_format_spec(spec: &str) -> bool {
    let rest = spec.trim_start_matches(['#', '0', '+', '-', ' ']);
    let (width, prec) = match rest.split_once('.') {
        Some((w, p)) => (w, Some(p)),
        None => (rest, None),
    };
    let digits =
        |x: &str, min: usize| (min..=3).contains(&x.len()) && x.chars().all(|c| c.is_ascii_digit());
    digits(width, 0) && prec.is_none_or(|p| digits(p, 1))
}

/// Cảnh báo (không chặn): trường dài nhưng không cắt theo byte.
pub fn template_warning(t: &str) -> Option<String> {
    ["title", "fulltitle", "description", "uploader", "channel"]
        .iter()
        .find(|f| t.contains(&format!("%({f})s")))
        .map(|f| {
            format!("%({f})s không giới hạn độ dài; tên quá 255 byte sẽ lỗi. Nên dùng %({f}).120B.")
        })
}

/// Tùy chọn mà app tự quản lý hoặc có thể chạy lệnh, đọc ghi file ngoài ý muốn:
/// không cho nhập ở ô tham số thêm. Gồm cả alias ẩn (đã thử với yt-dlp 2026.10.26).
const BLOCKED_LONG: &[&str] = &[
    // Chạy lệnh hoặc code ngoài
    "--exec",
    "--exec-before-download",
    "--netrc-cmd",
    "--downloader",
    "--external-downloader",
    "--downloader-args",
    "--external-downloader-args",
    "--postprocessor-args",
    "--ppa",
    "--plugin-dirs",
    "--use-postprocessor",
    "--alias",
    "--js-runtimes",
    "--remote-components",
    // Đọc ghi file ngoài thư mục tải
    "--config-location",
    "--config-locations",
    "--batch-file",
    "--load-info-json",
    "--load-info",
    "--print-to-file",
    "--enable-file-urls",
    "--cache-dir",
    "--netrc-location",
    "--write-pages",
    "--load-pages",
    // App tự quản lý
    "--output",
    "--paths",
    "--ffmpeg-location",
    "--avconv-location",
    "--update",
    "--update-to",
    // Làm yếu bảo mật
    "--no-check-certificates",
    "--legacy-server-connect",
    // Thông tin đăng nhập: không lưu dạng chữ thường trong settings.json
    "--username",
    "--password",
    "--video-password",
    "--twofactor",
    "--ap-username",
    "--ap-password",
    "--ap-mso",
    "--add-headers",
    "--client-certificate",
    "--client-certificate-key",
    "--client-certificate-password",
    "--netrc",
    "--cookies",
    // Ghi file tùy ý, làm lỏng việc làm sạch tên file, hoặc in cookie/header ra log
    "--download-archive",
    "--prefer-insecure",
    "--prefer-unsecure",
    "--output-na-placeholder",
    "--no-windows-filenames",
    "--compat-options",
    "--print-traffic",
    "--dump-pages",
    "--verbose",
    // In hoặc ghi info JSON: có thể chứa cookie, và làm hỏng việc đọc tiến độ
    "--dump-json",
    "--dump-single-json",
    "--print-json",
    "--print",
    "--write-info-json",
];
const BLOCKED_SHORT: [char; 12] = ['o', 'P', 'a', 'U', 'u', 'p', '2', 'n', 'v', 'j', 'J', 'O'];

/// Tách chuỗi tham số thêm theo khoảng trắng, xét dấu nháy đơn và kép, rồi kiểm danh sách chặn.
pub fn parse_extra_args(s: &str) -> Result<Vec<String>, String> {
    let args = split_quoted(s)?;
    for a in &args {
        // Chữ trơn trước `--` bị yt-dlp coi là link và tải cùng mọi mục.
        if !a.starts_with('-') && a.contains("://") {
            return Err(format!(
                "\"{a}\" sẽ bị tải cùng mọi mục. Link dán vào hàng đợi; giá trị của tùy chọn dùng dạng --tùy-chọn=giá-trị."
            ));
        }
        if let Some(long) = a.strip_prefix("--") {
            let name = long.split('=').next().unwrap_or_default();
            let given = format!("--{name}");
            // yt-dlp nhận tên viết tắt (--exe = --exec), nên chặn mọi tiền tố của tên bị cấm.
            if let Some(b) = BLOCKED_LONG.iter().find(|b| b.starts_with(&given)) {
                return Err(format!(
                    "Không cho phép {given} ({b}): app tự quản lý tùy chọn này hoặc nó chạy lệnh ngoài."
                ));
            }
        } else if let Some(short) = a.strip_prefix('-')
            && !short.is_empty()
            && let Some(c) = short.chars().find(|c| BLOCKED_SHORT.contains(c))
        {
            // Cụm cờ ngắn (-xo, -4o): quét mọi ký tự, chặn thừa một chút cũng được.
            return Err(format!(
                "Không cho phép -{c}: app tự quản lý thư mục, mẫu tên, cập nhật; không lưu thông tin đăng nhập."
            ));
        }
    }
    Ok(args)
}

fn split_quoted(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_token = false;
    let mut quote: Option<char> = None;
    for c in s.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => cur.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                in_token = true;
            }
            None if c.is_whitespace() => {
                if in_token {
                    out.push(std::mem::take(&mut cur));
                    in_token = false;
                }
            }
            None => {
                cur.push(c);
                in_token = true;
            }
        }
    }
    if quote.is_some() {
        return Err("Thiếu dấu nháy đóng trong tham số thêm.".into());
    }
    if in_token {
        out.push(cur);
    }
    Ok(out)
}

/// Phần tham số đầu ra chung cho mọi lần chạy: thư mục, mẫu tên, tham số thêm.
/// Hàng đợi (F-04) ghép thêm tham số định dạng, tham số cố định và `-- URL`.
pub fn output_args(out_dir: &Path, template: &str, extra: &[String]) -> Vec<String> {
    let mut v = vec![
        "-P".to_string(),
        out_dir.to_string_lossy().into_owned(),
        "-o".to_string(),
        template.trim().to_string(),
    ];
    v.extend(extra.iter().cloned());
    v
}

/// Giá trị mẫu để xem trước tên file.
pub fn sample_field(name: &str) -> Option<&'static str> {
    Some(match name {
        "title" | "fulltitle" => "Tiêu đề video mẫu",
        "uploader" | "channel" => "Kênh ví dụ",
        "id" => "abc123XYZ",
        "upload_date" => "20261222",
        "extractor_key" => "Youtube",
        "extractor" => "youtube",
        "height" => "720",
        "playlist_index" => "1",
        "ext" => "mp4",
        _ => return None,
    })
}

/// Thay token `%(name)…s|d` theo cách yt-dlp làm với các dạng hay dùng:
/// `.N` cắt N ký tự, `.NB` cắt N byte (không cắt giữa ký tự UTF-8), trường thiếu thành `NA`.
pub fn render_template(t: &str, field: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some(pos) = rest.find('%') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        if let Some(stripped) = after.strip_prefix('%') {
            out.push('%');
            rest = stripped;
            continue;
        }
        let Some(inner) = after.strip_prefix('(') else {
            out.push('%');
            rest = after;
            continue;
        };
        let Some(close) = inner.find(')') else {
            out.push('%');
            rest = after;
            continue;
        };
        let name = &inner[..close];
        let spec_and_more = &inner[close + 1..];
        // Ký tự chuyển đổi là chữ cái đầu tiên sau `)`: s, d, B (cắt theo byte)…
        let Some(conv_at) = spec_and_more.find(|c: char| c.is_ascii_alphabetic()) else {
            out.push('%');
            rest = after;
            continue;
        };
        let spec = &spec_and_more[..conv_at];
        let conv = spec_and_more.as_bytes()[conv_at];
        let conv_len = 1;
        let mut value = field(name).unwrap_or_else(|| "NA".to_string());
        if let Some(n) = spec.strip_prefix('.').and_then(|n| n.parse::<usize>().ok()) {
            value = if conv == b'B' {
                truncate_bytes(&value, n).to_string()
            } else {
                value.chars().take(n).collect()
            };
        }
        out.push_str(&value);
        rest = &spec_and_more[conv_at + conv_len..];
    }
    out.push_str(rest);
    out
}

fn truncate_bytes(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Xem trước tên file với giá trị mẫu; đuôi theo kiểu đầu ra.
pub fn preview_name(t: &str, opts: &OutputOptions) -> String {
    let ext = match opts.kind {
        OutputKind::Audio => "mp3",
        _ => opts.container.ext(),
    };
    render_template(t.trim(), &|name| {
        if name == "ext" {
            Some(ext.to_string())
        } else {
            sample_field(name).map(str::to_string)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_US03_video_720_mp4_args() {
        let o = OutputOptions {
            max_height: Some(720),
            ..Default::default()
        };
        assert_eq!(
            o.format_runs(),
            vec![s(&[
                "-f",
                "bv*[height<=720]+ba/b[height<=720]",
                "--merge-output-format",
                "mp4"
            ])]
        );
    }

    #[test]
    fn test_US03_video_best_mkv_args() {
        let o = OutputOptions {
            container: Container::Mkv,
            ..Default::default()
        };
        assert_eq!(
            o.format_runs(),
            vec![s(&["-f", "bv*+ba/b", "--merge-output-format", "mkv"])]
        );
    }

    #[test]
    fn test_US03_mp3_192_args() {
        let o = OutputOptions {
            kind: OutputKind::Audio,
            ..Default::default()
        };
        assert_eq!(
            o.format_runs(),
            vec![s(&[
                "-f",
                "ba/b",
                "-x",
                "--audio-format",
                "mp3",
                "--audio-quality",
                "192K"
            ])]
        );
    }

    #[test]
    fn test_US03_both_is_two_runs_without_keep() {
        let o = OutputOptions {
            kind: OutputKind::Both,
            max_height: Some(1080),
            audio_kbps: 320,
            ..Default::default()
        };
        let runs = o.format_runs();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0][1], "bv*[height<=1080]+ba/b[height<=1080]");
        assert!(runs[1].contains(&"320K".to_string()));
        assert!(runs.iter().flatten().all(|a| a != "-k"));
    }

    #[test]
    fn test_US03_output_args_order() {
        let a = output_args(Path::new("/out"), " %(id)s.%(ext)s ", &s(&["--no-part"]));
        assert_eq!(a, s(&["-P", "/out", "-o", "%(id)s.%(ext)s", "--no-part"]));
    }

    #[test]
    fn test_US03_options_serde_roundtrip_and_defaults() {
        let o = OutputOptions {
            kind: OutputKind::Both,
            max_height: Some(480),
            container: Container::Mkv,
            audio_kbps: 128,
        };
        let back: OutputOptions =
            serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
        assert_eq!(back, o);
        let partial: OutputOptions = serde_json::from_str(r#"{"kind":"audio"}"#).unwrap();
        assert_eq!(partial.kind, OutputKind::Audio);
        assert_eq!(partial.audio_kbps, 192);
    }

    #[test]
    fn test_US04_default_template_is_byte_limited() {
        assert_eq!(
            DEFAULT_TEMPLATE,
            "%(uploader).40B - %(title).120B [%(id)s].%(ext)s"
        );
        assert!(validate_template(DEFAULT_TEMPLATE).is_ok());
        assert!(template_warning(DEFAULT_TEMPLATE).is_none());
    }

    #[test]
    fn test_US04_long_vietnamese_title_fits_255_bytes() {
        // Tiêu đề giả dài hơn 1.144 byte, có dấu và emoji (không dùng dữ liệu thật).
        let title = "Tiêu đề rất dài có dấu tiếng Việt 🎭 ".repeat(30);
        assert!(title.len() > 1144);
        let uploader = "Kênh thử nghiệm với tên dài ".repeat(5);
        let name = render_template(DEFAULT_TEMPLATE, &|f| match f {
            "title" => Some(title.clone()),
            "uploader" => Some(uploader.clone()),
            "id" => Some("1234567890123456".into()),
            "ext" => Some("mp4".into()),
            _ => None,
        });
        assert!(name.len() <= 255, "tên dài {} byte", name.len());
        assert!(name.ends_with("[1234567890123456].mp4"));
    }

    #[test]
    fn test_US04_truncate_bytes_keeps_utf8_boundary() {
        assert_eq!(truncate_bytes("đá", 1), "");
        assert_eq!(truncate_bytes("đá", 2), "đ");
        assert_eq!(truncate_bytes("abc", 10), "abc");
    }

    #[test]
    fn test_US04_reject_unsafe_templates() {
        for bad in [
            "",
            "../%(id)s.%(ext)s",
            "a/../../%(id)s.%(ext)s",
            "a\\..\\%(id)s.%(ext)s",
            "/tmp/%(id)s.%(ext)s",
            "\\server\\%(id)s.%(ext)s",
            "C:%(id)s.%(ext)s",
            "~/x/%(id)s.%(ext)s",
            "%(id)s",
            "a\n%(id)s.%(ext)s",
            "$HOME/x.%(ext)s",
            "${TMPDIR}x.%(ext)s",
            "%USERPROFILE%\\x.%(ext)s",
            "infojson:/abs/%(id)s.%(ext)s",
            "subtitle:x.%(ext)s",
            "%(uploader)s/%(title).120B.%(ext)s",
            " %(uploader)s /x.%(ext)s",
            "%(title>%Y)s.%(ext)s",
            "%(title.%(ext)s",
            "%(x|..)Ls/%(x|..)Ls/x.%(ext)s",
            "%(uploader)hs/x.%(ext)s",
            "%(uploader)ls/%(title).120B.%(ext)s",
            "a%(uploader)Ls/x.%(ext)s",
            "Kênh %(x|..)s/x.%(ext)s",
            "%(title&a)s.%(ext)s",
            "%(title)r.%(ext)s",
            "a%(x)99999999999s/b.%(ext)s",
            "%(x)5-s.%(ext)s",
            "%(x).s.%(ext)s",
            "%(x)..5s.%(ext)s",
        ] {
            assert!(validate_template(bad).is_err(), "phải chặn: {bad:?}");
        }
    }

    #[test]
    fn test_US04_accept_relative_subfolder_and_dots_in_name() {
        assert!(validate_template("Kênh %(uploader)s/%(title).100B...%(ext)s").is_ok());
        assert_eq!(
            render_template("%(t).2B|%(t).2s", &|_| Some("đá".into())),
            "đ|đá"
        );
        assert!(validate_template("[%(extractor_key)s]/%(id)s.%(ext)s").is_ok());
        assert!(validate_template("%(playlist_index)03d - %(title)-20.120B.%(ext)s").is_ok());
        assert!(validate_template("Kênh %(uploader).40B/%(title).120B 100%%.%(ext)s").is_ok());
    }

    #[test]
    fn test_US04_presets_are_valid() {
        for (_, t) in TEMPLATE_PRESETS {
            assert!(validate_template(t).is_ok(), "{t}");
        }
    }

    #[test]
    fn test_US04_warn_unbounded_title() {
        assert!(template_warning("%(title)s.%(ext)s").is_some());
    }

    #[test]
    fn test_US04_preview_name() {
        let o = OutputOptions {
            kind: OutputKind::Audio,
            ..Default::default()
        };
        assert_eq!(
            preview_name(DEFAULT_TEMPLATE, &o),
            "Kênh ví dụ - Tiêu đề video mẫu [abc123XYZ].mp3"
        );
        assert_eq!(
            preview_name("%(foo)s 100%% %(id).3s.%(ext)s", &OutputOptions::default()),
            "NA 100% abc.mp4"
        );
    }

    #[test]
    fn test_US03_extra_args_split_quotes() {
        assert_eq!(
            parse_extra_args(
                r#"--cookies-from-browser chrome --match-filter "duration > 60" -N 4 ''"#
            )
            .unwrap(),
            s(&[
                "--cookies-from-browser",
                "chrome",
                "--match-filter",
                "duration > 60",
                "-N",
                "4",
                ""
            ])
        );
        assert!(parse_extra_args("--x \"open").is_err());
    }

    #[test]
    fn test_US03_extra_args_block_dangerous() {
        for bad in [
            "--exec 'rm -rf ~'",
            "--exec=echo",
            "--netrc-cmd x",
            "--downloader /bin/sh",
            "-o x.%(ext)s",
            "-ox.%(ext)s",
            "-xo out",
            "-P /tmp",
            "--paths /tmp",
            "--ffmpeg-location /x",
            "-U",
            "--update-to nightly",
            "-a list.txt",
            "--exe x",
            "--ffmpeg-loc /x",
            "--avconv-location /x",
            "--external-downloader x",
            "--alias a,b --x",
            "--load-info x",
            "--print-to-file a b",
            "--config-location x",
            "-N 4 -- extra",
            "-4o /abs/%(id)s.%(ext)s",
            "-6P /tmp",
            "-4U",
            "--js-runtimes node:/bin/sh",
            "--remote-components ejs:github",
            "--ppa ffmpeg:-y",
            "--enable-file-urls",
            "--no-check-cert",
            "-u me -p secret",
            "--password x",
            "--add-header Authorization:x",
            "--netrc",
            "--cookies /tmp/c.txt",
            "--download-archive /etc/x",
            "--compat-options filename-sanitization",
            "--no-windows-filenames",
            "--print-traffic",
            "-v",
            "-j",
            "-J",
            "-O title",
            "--print filename",
            "--write-info-json",
            "https://extra.example.com/v",
            "--proxy http://127.0.0.1:8080",
        ] {
            assert!(parse_extra_args(bad).is_err(), "phải chặn: {bad}");
        }
        assert!(parse_extra_args("--proxy=http://127.0.0.1:8080").is_ok());
        assert!(
            parse_extra_args(
                "-N 4 --limit-rate 2M -S vcodec:h264 --no-exec --cookies-from-browser firefox"
            )
            .is_ok()
        );
    }
}
