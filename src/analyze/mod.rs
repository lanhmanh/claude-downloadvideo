//! Phân tích link (F-03): kiểm URL, chạy `yt-dlp -J`, đọc JSON thành `MediaInfo`.
//! Dò link trong HTML ở `sniff`, danh sách trang hỗ trợ ở `sites`.

pub mod sites;
pub mod sniff;

use serde_json::Value;
use std::io::Read;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

/// Thời gian tối đa cho một lần `yt-dlp -J` (playlist dài có thể chậm).
const ANALYZE_TIMEOUT: Duration = Duration::from_secs(180);
/// Trần JSON đọc về (playlist rất dài).
const MAX_JSON_BYTES: u64 = 256 * 1024 * 1024;

/// AC-05.1: chỉ nhận http/https có host. Trả về URL đã chuẩn hóa.
pub fn validate_url(s: &str) -> Result<url::Url, String> {
    let s = s.trim();
    let u = url::Url::parse(s)
        .map_err(|_| "Link không hợp lệ. Cần bắt đầu bằng http:// hoặc https://".to_string())?;
    if !matches!(u.scheme(), "http" | "https") || u.host_str().is_none_or(str::is_empty) {
        return Err("Chỉ nhận link http:// hoặc https://".into());
    }
    Ok(u)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Format {
    pub id: String,
    pub ext: String,
    pub resolution: String,
    pub vcodec: String,
    pub acodec: String,
    pub size: Option<u64>,
    pub approx: bool,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub url: String,
    pub title: String,
    pub duration: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MediaInfo {
    pub extractor: String,
    pub title: String,
    pub uploader: String,
    pub duration: Option<f64>,
    pub live: Option<String>,
    pub webpage_url: String,
    pub formats: Vec<Format>,
    /// Có khi link là playlist (AC-05.3).
    pub entries: Option<Vec<Entry>>,
}

fn text(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn codec(v: &Value, key: &str) -> String {
    match text(v, key).as_str() {
        "" | "none" => "—".into(),
        c => c.split('.').next().unwrap_or(c).to_string(),
    }
}

/// Đọc JSON của `yt-dlp -J --flat-playlist`.
pub fn parse_info(json: &str) -> Result<MediaInfo, String> {
    let v: Value =
        serde_json::from_str(json).map_err(|e| format!("JSON của yt-dlp không đọc được: {e}"))?;
    if !v.is_object() {
        return Err("JSON của yt-dlp không đúng dạng.".into());
    }
    let formats = v
        .get("formats")
        .and_then(Value::as_array)
        .map(|fs| {
            fs.iter()
                .filter(|f| text(f, "protocol") != "mhtml") // ảnh xem trước (storyboard)
                .map(|f| {
                    let exact = f.get("filesize").and_then(Value::as_u64);
                    let approx = f.get("filesize_approx").and_then(Value::as_u64);
                    let mut resolution = text(f, "resolution");
                    if resolution.is_empty() {
                        resolution = if codec(f, "vcodec") == "—" {
                            "audio only".into()
                        } else {
                            "?".into()
                        };
                    }
                    Format {
                        id: text(f, "format_id"),
                        ext: text(f, "ext"),
                        resolution,
                        vcodec: codec(f, "vcodec"),
                        acodec: codec(f, "acodec"),
                        size: exact.or(approx),
                        approx: exact.is_none() && approx.is_some(),
                        note: text(f, "format_note"),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let entries = (text(&v, "_type") == "playlist").then(|| {
        v.get("entries")
            .and_then(Value::as_array)
            .map(|es| {
                es.iter()
                    .filter_map(|e| {
                        let url = [text(e, "url"), text(e, "webpage_url")]
                            .into_iter()
                            .find(|u| validate_url(u).is_ok())?;
                        Some(Entry {
                            url,
                            title: text(e, "title"),
                            duration: e.get("duration").and_then(Value::as_f64),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    });
    let mut uploader = text(&v, "uploader");
    if uploader.is_empty() {
        uploader = text(&v, "channel");
    }
    Ok(MediaInfo {
        extractor: text(&v, "extractor_key"),
        title: text(&v, "title"),
        uploader,
        duration: v.get("duration").and_then(Value::as_f64),
        live: match text(&v, "live_status").as_str() {
            "is_live" => Some("Đang phát trực tiếp".into()),
            "is_upcoming" => Some("Sắp phát trực tiếp".into()),
            "was_live" | "post_live" => Some("Đã phát trực tiếp".into()),
            _ => None,
        },
        webpage_url: text(&v, "webpage_url"),
        formats,
        entries,
    })
}

/// `1:02:03` hoặc `4:05`.
pub fn fmt_duration(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn fmt_size(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= 1024.0 * MB {
        format!("{:.2} GB", b / 1024.0 / MB)
    } else {
        format!("{:.1} MB", b / MB)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnalyzeError {
    /// yt-dlp báo `Unsupported URL` (AC-07.1): gợi ý dò link trong trang.
    Unsupported,
    Failed(String),
}

/// Tham số cho `yt-dlp -J`. `--ignore-config` để file config riêng không chèn tùy chọn khác.
pub fn analyze_args(url: &str, extra: &[String]) -> Vec<String> {
    let mut a: Vec<String> = [
        "--ignore-config",
        "--no-colors",
        "--no-warnings",
        "-J",
        "--flat-playlist",
    ]
    .map(String::from)
    .to_vec();
    a.extend(extra.iter().cloned());
    // Đặt lại sau tham số thêm (yt-dlp lấy cờ cuối): `--no-simulate` không làm phân tích tải thật.
    a.extend(["--simulate", "--flat-playlist"].map(String::from));
    a.push("--".into());
    a.push(url.into());
    a
}

/// Lấy dòng lỗi cuối của yt-dlp (bỏ phần "ERROR: ").
pub fn classify_error(stderr: &str) -> AnalyzeError {
    if stderr.contains("Unsupported URL") {
        return AnalyzeError::Unsupported;
    }
    let line = stderr
        .lines()
        .rev()
        .find(|l| l.contains("ERROR"))
        .or_else(|| stderr.lines().rev().find(|l| !l.trim().is_empty()))
        .unwrap_or("yt-dlp dừng mà không báo lỗi.");
    AnalyzeError::Failed(
        line.trim()
            .trim_start_matches("ERROR:")
            .trim()
            .chars()
            .take(400)
            .collect(),
    )
}

/// Chạy `yt-dlp -J` (gọi ở luồng nền).
pub fn run(ytdlp: &Path, url: &str, extra: &[String]) -> Result<MediaInfo, AnalyzeError> {
    let mut child = crate::process::command(ytdlp, analyze_args(url, extra))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| AnalyzeError::Failed(format!("Không chạy được yt-dlp: {e}")))?;
    let mut out = child.stdout.take().expect("stdout piped");
    let mut err = child.stderr.take().expect("stderr piped");
    let out_t = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = out.by_ref().take(MAX_JSON_BYTES).read_to_string(&mut s);
        // Đọc hết phần thừa để yt-dlp không bị chặn khi ghi.
        let _ = std::io::copy(&mut out, &mut std::io::sink());
        s
    });
    let err_t = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = err.read_to_string(&mut s);
        s
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) if start.elapsed() > ANALYZE_TIMEOUT => {
                crate::process::kill_tree(&mut child);
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => {
                crate::process::kill_tree(&mut child);
                return Err(AnalyzeError::Failed(e.to_string()));
            }
        }
    };
    let stdout = out_t.join().unwrap_or_default();
    let stderr = err_t.join().unwrap_or_default();
    match status {
        None => Err(AnalyzeError::Failed(format!(
            "Quá {} giây chưa xong, đã dừng.",
            ANALYZE_TIMEOUT.as_secs()
        ))),
        Some(st) if st.success() => parse_info(&stdout).map_err(AnalyzeError::Failed),
        Some(_) => Err(classify_error(&stderr)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // JSON giả theo dạng yt-dlp 2026.10.26 xuất ra (không chứa dữ liệu thật).
    const VIDEO_JSON: &str = r#"{
        "_type": "video", "extractor_key": "Youtube", "title": "Video mẫu",
        "uploader": null, "channel": "Kênh mẫu", "duration": 3723.4,
        "live_status": "not_live", "webpage_url": "https://www.youtube.com/watch?v=abc123XYZ",
        "formats": [
            {"format_id": "sb0", "ext": "mhtml", "protocol": "mhtml", "vcodec": "none", "acodec": "none"},
            {"format_id": "140", "ext": "m4a", "vcodec": "none", "acodec": "mp4a.40.2", "filesize": 3145728, "format_note": "medium", "protocol": "https"},
            {"format_id": "137", "ext": "mp4", "resolution": "1920x1080", "vcodec": "avc1.640028", "acodec": "none", "filesize_approx": 104857600, "format_note": "1080p", "protocol": "https"}
        ]
    }"#;

    const PLAYLIST_JSON: &str = r#"{
        "_type": "playlist", "extractor_key": "YoutubeTab", "title": "Playlist mẫu", "uploader": "Kênh mẫu",
        "entries": [
            {"_type": "url", "url": "https://www.youtube.com/watch?v=aaa", "title": "Bài 1", "duration": 60},
            {"_type": "url", "url": "not a url", "title": "Lỗi"},
            {"_type": "url", "url": "https://www.youtube.com/watch?v=bbb", "title": "Bài 2"}
        ]
    }"#;

    #[test]
    fn test_US05_reject_non_http_links() {
        for bad in [
            "",
            "ftp://x.com/a",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "www.youtube.com/watch?v=1",
            "http://",
        ] {
            assert!(validate_url(bad).is_err(), "{bad}");
        }
        assert_eq!(
            validate_url("  https://youtu.be/abc  ").unwrap().as_str(),
            "https://youtu.be/abc"
        );
    }

    #[test]
    fn test_US05_parse_video_info() {
        let m = parse_info(VIDEO_JSON).unwrap();
        assert_eq!(m.extractor, "Youtube");
        assert_eq!(m.uploader, "Kênh mẫu");
        assert_eq!(fmt_duration(m.duration.unwrap()), "1:02:03");
        assert!(m.live.is_none());
        assert!(m.entries.is_none());
        assert_eq!(m.formats.len(), 2, "bỏ storyboard mhtml");
        assert_eq!(m.formats[0].resolution, "audio only");
        assert_eq!(m.formats[0].acodec, "mp4a");
        assert_eq!(
            (m.formats[1].vcodec.as_str(), m.formats[1].approx),
            ("avc1", true)
        );
        assert_eq!(fmt_size(m.formats[1].size.unwrap()), "100.0 MB");
    }

    #[test]
    fn test_US05_parse_playlist_skips_bad_entries() {
        let m = parse_info(PLAYLIST_JSON).unwrap();
        let e = m.entries.unwrap();
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].url, "https://www.youtube.com/watch?v=bbb");
    }

    #[test]
    fn test_US05_live_status_and_bad_json() {
        let m = parse_info(r#"{"live_status":"is_live","title":"x"}"#).unwrap();
        assert_eq!(m.live.as_deref(), Some("Đang phát trực tiếp"));
        assert!(parse_info("not json").is_err());
        assert!(parse_info("[1]").is_err());
    }

    #[test]
    fn test_US05_args_end_with_separator_and_url() {
        let a = analyze_args(
            "https://x.com/v",
            &["--cookies-from-browser".into(), "chrome".into()],
        );
        assert_eq!(a[0], "--ignore-config");
        assert_eq!(
            &a[a.len() - 6..],
            [
                "--cookies-from-browser",
                "chrome",
                "--simulate",
                "--flat-playlist",
                "--",
                "https://x.com/v"
            ]
        );
    }

    #[test]
    fn test_US05_args_force_simulate_after_extra() {
        let a = analyze_args(
            "https://x.com/v",
            &["--no-simulate".into(), "--no-flat-playlist".into()],
        );
        let pos = |f: &str| a.iter().rposition(|x| x == f).unwrap();
        assert!(pos("--simulate") > pos("--no-simulate"));
        assert!(pos("--flat-playlist") > pos("--no-flat-playlist"));
    }

    #[test]
    fn test_US07_unsupported_url_is_detected() {
        assert_eq!(
            classify_error("WARNING: x\nERROR: Unsupported URL: https://example.com/\n"),
            AnalyzeError::Unsupported
        );
        assert_eq!(
            classify_error("ERROR: [generic] x: Unable to download webpage: HTTP Error 404\n"),
            AnalyzeError::Failed("[generic] x: Unable to download webpage: HTTP Error 404".into())
        );
    }

    #[test]
    #[ignore = "cần mạng và yt-dlp trên PATH"]
    fn test_US05_live_analyze_public_video() {
        let y = crate::core_mgr::find_in(
            &crate::core_mgr::search_dirs(std::env::var_os("PATH")),
            "yt-dlp",
        )
        .expect("yt-dlp trên PATH");
        let m = run(&y, "https://www.youtube.com/watch?v=jNQXAC9IVRw", &[]).unwrap();
        assert_eq!(m.extractor, "Youtube");
        assert!(!m.formats.is_empty());
        assert_eq!(
            run(&y, "https://example.com/", &[]),
            Err(AnalyzeError::Unsupported)
        );
    }
}
