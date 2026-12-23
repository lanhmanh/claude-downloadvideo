//! Dò link media trong HTML khi yt-dlp không hỗ trợ trang (US-07).
//! Chỉ đọc HTML tĩnh: link do JavaScript tạo ra sau khi tải trang thì không thấy (xem Help, DevTools).

use regex::Regex;
use std::io::Read;
use std::sync::LazyLock;
use std::time::Duration;
use url::Url;

/// Trần dung lượng HTML đọc về.
const MAX_HTML_BYTES: u64 = 5 * 1024 * 1024;
/// Trần số link trả về (trang lạ có thể chứa rất nhiều link).
pub const MAX_FOUND: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub url: String,
    /// Cách tìm thấy, hiển thị cho người dùng.
    pub how: &'static str,
}

const MEDIA_EXTS: [(&str, &str); 8] = [
    ("m3u8", "HLS (.m3u8)"),
    ("mpd", "DASH (.mpd)"),
    ("mp4", "File video (.mp4)"),
    ("webm", "File video (.webm)"),
    ("m4v", "File video (.m4v)"),
    ("mov", "File video (.mov)"),
    ("mp3", "File âm thanh (.mp3)"),
    ("m4a", "File âm thanh (.m4a)"),
];

static RE_ABS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)https?://[^\s"'<>\\()\[\]{}]+"#).unwrap());
static RE_OG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<meta\b[^>]*?(?:property|name)\s*=\s*["'](?:og:video(?::url|:secure_url)?|twitter:player:stream)["'][^>]*>"#).unwrap()
});
static RE_CONTENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)\bcontent\s*=\s*["']([^"']+)["']"#).unwrap());
static RE_TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<(video|source)\b[^>]*?\bsrc\s*=\s*["']([^"']+)["']"#).unwrap()
});

/// Bỏ escape hay gặp trong JSON nhúng: `\/`, `\u002F`, `&amp;`.
fn unescape(html: &str) -> String {
    html.replace("\\/", "/")
        .replace("\\u002F", "/")
        .replace("\\u002f", "/")
        .replace("\\u0026", "&")
        .replace("&amp;", "&")
}

/// Kiểu media theo đuôi đường dẫn (bỏ query).
fn media_kind(u: &Url) -> Option<&'static str> {
    let path = u.path().to_ascii_lowercase();
    let ext = path.rsplit_once('.')?.1;
    MEDIA_EXTS.iter().find(|(e, _)| *e == ext).map(|(_, k)| *k)
}

/// Ghép link tương đối với trang gốc; chỉ giữ http/https.
fn resolve(base: &Url, raw: &str) -> Option<Url> {
    let u = base.join(raw.trim()).ok()?;
    matches!(u.scheme(), "http" | "https").then_some(u)
}

/// AC-07.2: liệt kê link media tuyệt đối, bỏ trùng, ghi cách tìm thấy.
pub fn find_media(html: &str, base: &Url) -> Vec<Found> {
    let html = unescape(html);
    let mut out: Vec<Found> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push = |u: Url, how: &'static str| {
        let s = u.to_string();
        if out.len() < MAX_FOUND && seen.insert(s.clone()) {
            out.push(Found { url: s, how });
        }
    };
    for m in RE_OG.find_iter(&html) {
        if let Some(c) = RE_CONTENT.captures(m.as_str())
            && let Some(u) = resolve(base, &c[1])
        {
            push(u, "Thẻ og:video");
        }
    }
    for c in RE_TAG.captures_iter(&html) {
        if let Some(u) = resolve(base, &c[2]) {
            push(
                u,
                if c[1].eq_ignore_ascii_case("video") {
                    "Thẻ <video>"
                } else {
                    "Thẻ <source>"
                },
            );
        }
    }
    for m in RE_ABS.find_iter(&html) {
        let raw = m.as_str().trim_end_matches([',', ';', '.']);
        if let Ok(u) = Url::parse(raw)
            && let Some(kind) = media_kind(&u)
        {
            push(u, kind);
        }
    }
    out
}

/// Tải HTML của trang (gọi ở luồng nền). Cho phép http vì trang người dùng dán có thể là http.
pub fn fetch_html(page: &Url) -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(concat!(
            "Mozilla/5.0 (compatible; DownloadVideo/",
            env!("CARGO_PKG_VERSION"),
            ")"
        ))
        .redirect(reqwest::redirect::Policy::limited(5))
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(page.clone())
        .send()
        .map_err(|e| format!("Không tải được trang: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Trang trả mã lỗi HTTP {}", resp.status().as_u16()));
    }
    let mut bytes = Vec::new();
    resp.take(MAX_HTML_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Lỗi khi đọc trang: {e}"))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Url {
        Url::parse("https://video.example.com/watch/123?x=1").unwrap()
    }

    #[test]
    fn test_US07_finds_meta_video_and_source_tags() {
        let html = r#"<html><head>
            <meta content="https://cdn.example.com/og.mp4" property="og:video:secure_url">
            <meta property='og:video' content='/rel/og2.mp4'>
            </head><body>
            <video controls src="clip.webm"></video>
            <VIDEO><SOURCE type="application/x-mpegURL" SRC="//cdn.example.com/live/index.m3u8?token=abc"></VIDEO>
            <source src="blob:https://video.example.com/xyz">
            <source src="data:video/mp4;base64,AAAA">
            </body></html>"#;
        let f = find_media(html, &base());
        let urls: Vec<_> = f.iter().map(|x| x.url.as_str()).collect();
        assert_eq!(
            urls,
            [
                "https://cdn.example.com/og.mp4",
                "https://video.example.com/rel/og2.mp4",
                "https://video.example.com/watch/clip.webm",
                "https://cdn.example.com/live/index.m3u8?token=abc",
            ]
        );
        assert_eq!(f[0].how, "Thẻ og:video");
        assert_eq!(f[2].how, "Thẻ <video>");
        assert_eq!(f[3].how, "Thẻ <source>");
    }

    #[test]
    fn test_US07_finds_escaped_links_in_json_and_dedupes() {
        let html = r#"<script>var cfg = {"hls":"https:\/\/cdn.example.com\/v\/master.m3u8?sig=1\u0026e=2",
            "dash":"https:\u002F\u002Fcdn.example.com\u002Fv\u002Fmanifest.mpd",
            "poster":"https:\/\/cdn.example.com\/v\/poster.jpg",
            "again":"https://cdn.example.com/v/master.m3u8?sig=1&e=2"};</script>
            <a href="https://other.example.com/file.MP4">tải</a>, <a href="https://x.example.com/page.html">x</a>"#;
        let f = find_media(html, &base());
        let urls: Vec<_> = f.iter().map(|x| (x.url.as_str(), x.how)).collect();
        assert_eq!(
            urls,
            [
                (
                    "https://cdn.example.com/v/master.m3u8?sig=1&e=2",
                    "HLS (.m3u8)"
                ),
                ("https://cdn.example.com/v/manifest.mpd", "DASH (.mpd)"),
                ("https://other.example.com/file.MP4", "File video (.mp4)"),
            ]
        );
    }

    #[test]
    fn test_US07_caps_number_of_links() {
        let html: String = (0..2000)
            .map(|i| format!("https://cdn.example.com/{i}.mp4 "))
            .collect();
        assert_eq!(find_media(&html, &base()).len(), MAX_FOUND);
    }

    #[test]
    fn test_US07_ignores_non_http_and_empty() {
        assert!(find_media("", &base()).is_empty());
        let f = find_media(
            r#"<video src="ftp://x.example.com/a.mp4"></video><video src="javascript:x"></video>"#,
            &base(),
        );
        assert!(f.is_empty());
    }

    #[test]
    #[ignore = "cần mạng"]
    fn test_US07_live_sniff_public_page() {
        let page = Url::parse("https://www.w3schools.com/html/html5_video.asp").unwrap();
        let found = find_media(&fetch_html(&page).unwrap(), &page);
        assert!(found.iter().any(|f| f.url.ends_with(".mp4")), "{found:?}");
    }
}
