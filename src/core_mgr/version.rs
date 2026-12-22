//! Phân tích và so sánh phiên bản core.

/// yt-dlp dùng phiên bản dạng ngày: `2026.12.12` hoặc `2026.12.12.1`.
pub fn parse_dated(v: &str) -> Option<Vec<u64>> {
    let parts: Option<Vec<u64>> = v.trim().split('.').map(|p| p.parse().ok()).collect();
    parts.filter(|p| p.len() >= 3)
}

/// `latest` mới hơn `current`? Không phân tích được thì coi khác nhau là có bản mới.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_dated(latest), parse_dated(current)) {
        (Some(a), Some(b)) => a > b,
        _ => latest.trim() != current.trim(),
    }
}

/// Dòng đầu của `ffmpeg -version`: `ffmpeg version 9.1 Copyright ...` → `9.1`.
pub fn parse_ffmpeg_version(output: &str) -> Option<String> {
    output
        .lines()
        .next()?
        .strip_prefix("ffmpeg version ")?
        .split_whitespace()
        .next()
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_US02_dated_version_order() {
        assert!(is_newer("2026.12.12", "2026.10.26"));
        assert!(is_newer("2026.12.12.1", "2026.12.12"));
        assert!(!is_newer("2026.10.26", "2026.12.12"));
        assert!(!is_newer("2026.12.12", "2026.12.12"));
        assert!(is_newer("2027.01.02", "2026.12.31"));
    }

    #[test]
    fn test_US02_unparseable_version_compares_by_text() {
        assert!(is_newer("abc", "def"));
        assert!(!is_newer("abc", "abc"));
    }

    #[test]
    fn test_US01_parse_ffmpeg_version_line() {
        let out =
            "ffmpeg version 9.1 Copyright (c) 2000-2026 the FFmpeg developers\nbuilt with clang";
        assert_eq!(parse_ffmpeg_version(out).as_deref(), Some("9.1"));
        let nightly = "ffmpeg version N-122320-g38e89fe502-20261201 Copyright";
        assert_eq!(
            parse_ffmpeg_version(nightly).as_deref(),
            Some("N-122320-g38e89fe502-20261201")
        );
        assert_eq!(parse_ffmpeg_version("garbage"), None);
    }
}
