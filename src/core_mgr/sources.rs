//! Nguồn tải core chính thức và cách đọc phiên bản mới nhất (ADR-0002).

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    MacArm64,
    MacX64,
    WinX64,
    Other,
}

pub fn current_platform() -> Platform {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => Platform::MacArm64,
        ("macos", "x86_64") => Platform::MacX64,
        ("windows", "x86_64") => Platform::WinX64,
        _ => Platform::Other,
    }
}

pub const YTDLP_LATEST: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest";
const FFMPEG_WIN_BASE: &str = "https://github.com/yt-dlp/FFmpeg-Builds/releases/download/latest";
const FFMPEG_WIN_ZIP: &str = "ffmpeg-master-latest-win64-gpl.zip";
pub const FFMPEG_MAC_HOME: &str = "https://ffmpeg.martin-riedl.de/";

/// Tên file yt-dlp standalone trên trang release.
pub fn ytdlp_asset(p: Platform) -> Option<&'static str> {
    match p {
        Platform::MacArm64 | Platform::MacX64 => Some("yt-dlp_macos"),
        Platform::WinX64 => Some("yt-dlp.exe"),
        Platform::Other => None,
    }
}

pub fn ytdlp_url(tag: &str, file: &str) -> String {
    format!("https://github.com/yt-dlp/yt-dlp/releases/download/{tag}/{file}")
}

/// Chuỗi phiên bản an toàn để ghép vào URL: chỉ chữ số và dấu chấm, có chữ số, không có `..`.
pub fn is_safe_version(v: &str) -> bool {
    v.chars().all(|c| c.is_ascii_digit() || c == '.')
        && v.chars().any(|c| c.is_ascii_digit())
        && !v.contains("..")
        && !v.starts_with('.')
}

/// `Location` của `/releases/latest` có dạng `.../releases/tag/2026.12.12`.
pub fn tag_from_location(location: &str) -> Option<String> {
    let tag = location.trim_end_matches('/').rsplit_once("/tag/")?.1;
    is_safe_version(tag).then(|| tag.to_string())
}

/// Đọc file checksum dạng `<hex>  <tên>` (hoặc `<hex> *<tên>`), trả hex thường.
pub fn parse_checksums(text: &str, name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (hash, file) = line.trim().split_once(char::is_whitespace)?;
        let file = file.trim().trim_start_matches('*');
        let ok = file == name && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit());
        ok.then(|| hash.to_ascii_lowercase())
    })
}

/// Một file nén chứa binary ffmpeg/ffprobe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive {
    pub url: String,
    /// SHA256 đã biết, hoặc URL của file `.sha256` để tải lúc cài.
    pub sha256: Option<String>,
    pub sha256_url: Option<String>,
    /// Tên binary cần lấy ra (không kèm thư mục).
    pub entries: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FfmpegPackage {
    /// Định danh bản build để biết có bản mới hay không.
    pub id: String,
    pub label: String,
    pub archives: Vec<Archive>,
}

/// Trang chủ martin-riedl.de liệt kê `/download/macos/<arch>/<id>_<version>/ffmpeg.zip`.
/// Chọn bản release (version dạng số, không phải `N-…` nightly) có id lớn nhất.
pub fn parse_mac_ffmpeg_page(html: &str, arch: &str) -> Option<FfmpegPackage> {
    let prefix = format!("/download/macos/{arch}/");
    let mut best: Option<(u64, String, String)> = None;
    let mut rest = html;
    while let Some(pos) = rest.find(&prefix) {
        rest = &rest[pos + prefix.len()..];
        let Some((dir, after)) = rest.split_once('/') else {
            break;
        };
        if !after.starts_with("ffmpeg.zip") {
            continue;
        }
        let Some((id, version)) = dir.split_once('_') else {
            continue;
        };
        let release = is_safe_version(version);
        if let (Ok(n), true) = (id.parse::<u64>(), release)
            && best.as_ref().is_none_or(|b| n > b.0)
        {
            best = Some((n, dir.to_string(), version.to_string()));
        }
    }
    let (_, dir, version) = best?;
    let base = format!("https://ffmpeg.martin-riedl.de/download/macos/{arch}/{dir}");
    let archive = |name: &'static str| Archive {
        url: format!("{base}/{name}.zip"),
        sha256: None,
        sha256_url: Some(format!("{base}/{name}.zip.sha256")),
        entries: vec![name],
    };
    Some(FfmpegPackage {
        id: dir,
        label: version,
        archives: vec![archive("ffmpeg"), archive("ffprobe")],
    })
}

/// Bản Windows: release `latest` (trôi nổi) nên dùng SHA256 của file zip làm định danh.
pub fn windows_ffmpeg_package(checksums: &str) -> Option<FfmpegPackage> {
    let sha = parse_checksums(checksums, FFMPEG_WIN_ZIP)?;
    Some(FfmpegPackage {
        id: sha.clone(),
        label: format!("latest ({})", &sha[..8]),
        archives: vec![Archive {
            url: format!("{FFMPEG_WIN_BASE}/{FFMPEG_WIN_ZIP}"),
            sha256: Some(sha),
            sha256_url: None,
            entries: vec!["ffmpeg.exe", "ffprobe.exe"],
        }],
    })
}

// ---- Mạng (chỉ HTTPS) ----

pub fn client() -> reqwest::Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .https_only(true)
        .user_agent(concat!("DownloadVideo/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(600))
        .build()
}

pub fn fetch_text(client: &reqwest::blocking::Client, url: &str) -> Result<String, String> {
    client
        .get(url)
        .send()
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.text())
        .map_err(|e| format!("Không tải được {url}: {e}"))
}

/// Tag mới nhất của yt-dlp, đọc từ redirect của `/releases/latest` (không tốn lượt GitHub API).
pub fn fetch_ytdlp_latest_tag() -> Result<String, String> {
    let no_redirect = reqwest::blocking::Client::builder()
        .https_only(true)
        .user_agent(concat!("DownloadVideo/", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = no_redirect
        .head(YTDLP_LATEST)
        .send()
        .map_err(|e| format!("Không kiểm được bản yt-dlp mới: {e}"))?;
    resp.headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .and_then(tag_from_location)
        .ok_or_else(|| format!("GitHub trả về {} khi kiểm bản yt-dlp mới", resp.status()))
}

pub fn fetch_ffmpeg_latest(
    client: &reqwest::blocking::Client,
    p: Platform,
) -> Result<FfmpegPackage, String> {
    match p {
        Platform::MacArm64 | Platform::MacX64 => {
            let arch = if p == Platform::MacArm64 {
                "arm64"
            } else {
                "amd64"
            };
            let html = fetch_text(client, FFMPEG_MAC_HOME)?;
            parse_mac_ffmpeg_page(&html, arch)
                .ok_or_else(|| "Không tìm thấy bản ffmpeg macOS trên trang build".into())
        }
        Platform::WinX64 => {
            let sums = fetch_text(client, &format!("{FFMPEG_WIN_BASE}/checksums.sha256"))?;
            windows_ffmpeg_package(&sums)
                .ok_or_else(|| "Không đọc được checksums.sha256 của ffmpeg".into())
        }
        Platform::Other => Err("Hệ điều hành chưa được hỗ trợ tải ffmpeg tự động".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX_A: &str = "1f5896e8d8f6a29c97ce1b9831923284cbe852d086a52b9d7286065e5bbed619";
    const HEX_B: &str = "4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6";

    #[test]
    fn test_US01_parse_checksums_picks_exact_name() {
        let text =
            format!("{HEX_B}  yt-dlp.exe\n{HEX_A}  yt-dlp_macos\n{HEX_A}  yt-dlp_macos.zip\n");
        assert_eq!(
            parse_checksums(&text, "yt-dlp_macos").as_deref(),
            Some(HEX_A)
        );
        assert_eq!(parse_checksums(&text, "yt-dlp.exe").as_deref(), Some(HEX_B));
        assert_eq!(parse_checksums(&text, "yt-dlp"), None);
        let star = format!("{}  *ffmpeg.zip", HEX_A.to_uppercase());
        assert_eq!(parse_checksums(&star, "ffmpeg.zip").as_deref(), Some(HEX_A));
    }

    #[test]
    fn test_US01_parse_checksums_rejects_bad_hash() {
        assert_eq!(parse_checksums("abc  yt-dlp.exe", "yt-dlp.exe"), None);
    }

    #[test]
    fn test_US01_rejects_unsafe_versions_from_network() {
        for bad in ["", "..", "123..", "../x", "1.2/3", "abc", ".1"] {
            assert!(!is_safe_version(bad), "{bad}");
        }
        assert!(is_safe_version("2026.12.12") && is_safe_version("9.1"));
        assert_eq!(
            tag_from_location("https://github.com/x/releases/tag/.."),
            None
        );
        let html = r#"<a href="/download/macos/arm64/1999999999_../ffmpeg.zip">x</a>"#;
        assert_eq!(parse_mac_ffmpeg_page(html, "arm64"), None);
    }

    #[test]
    fn test_US02_tag_from_location() {
        let loc = "https://github.com/yt-dlp/yt-dlp/releases/tag/2026.12.12";
        assert_eq!(tag_from_location(loc).as_deref(), Some("2026.12.12"));
        assert_eq!(
            tag_from_location("https://github.com/yt-dlp/yt-dlp/releases"),
            None
        );
    }

    #[test]
    fn test_US01_mac_page_picks_newest_release_for_arch() {
        let html = r#"
          <a href="/download/macos/arm64/1767299902_N-122320-g38e89fe502/ffmpeg.zip">nightly</a>
          <a href="/download/macos/arm64/1700000000_8.0/ffmpeg.zip">old</a>
          <a href="/download/macos/arm64/1795207104_9.1/ffmpeg.zip">new</a>
          <a href="/download/macos/arm64/1795207104_9.1/ffmpeg.zip.sha256">sha</a>
          <a href="/download/macos/amd64/1799999999_9.2/ffmpeg.zip">other arch</a>
        "#;
        let pkg = parse_mac_ffmpeg_page(html, "arm64").unwrap();
        assert_eq!(pkg.id, "1795207104_9.1");
        assert_eq!(pkg.label, "9.1");
        assert_eq!(pkg.archives.len(), 2);
        assert_eq!(
            pkg.archives[1].sha256_url.as_deref(),
            Some(
                "https://ffmpeg.martin-riedl.de/download/macos/arm64/1795207104_9.1/ffprobe.zip.sha256"
            )
        );
        assert!(pkg.archives.iter().all(|a| a.url.starts_with("https://")));
        assert_eq!(parse_mac_ffmpeg_page("<html></html>", "arm64"), None);
    }

    #[test]
    fn test_US01_windows_package_uses_zip_sha_as_id() {
        let sums = format!("{HEX_B}  ffmpeg-master-latest-win64-gpl.zip\n{HEX_A}  other.zip");
        let pkg = windows_ffmpeg_package(&sums).unwrap();
        assert_eq!(pkg.id, HEX_B);
        assert_eq!(pkg.archives[0].entries, vec!["ffmpeg.exe", "ffprobe.exe"]);
        assert_eq!(pkg.archives[0].sha256.as_deref(), Some(HEX_B));
    }
}
