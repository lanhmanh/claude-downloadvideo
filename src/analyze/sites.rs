//! Trang hỗ trợ (US-06): bảng gợi ý trang phổ biến và danh sách đầy đủ từ yt-dlp.

use std::path::Path;

/// AC-06.1: (trang, ghi chú). Ghi chú theo kinh nghiệm dùng yt-dlp, không phải cam kết.
pub const POPULAR: [(&str, &str); 10] = [
    (
        "YouTube",
        "Video, Shorts, playlist, kênh, live (tải từ đầu buổi live: --live-from-start)",
    ),
    (
        "Facebook",
        "Video, reel, live công khai; nhóm kín, riêng tư cần --cookies-from-browser",
    ),
    ("Dailymotion", "Video, playlist"),
    ("TikTok", "Video; một số video cần cookie"),
    (
        "Vimeo",
        "Video công khai; video có mật khẩu chưa hỗ trợ trong app",
    ),
    (
        "X (Twitter)",
        "Video trong bài đăng; bài giới hạn cần cookie",
    ),
    (
        "Instagram",
        "Reel, bài đăng; thường cần --cookies-from-browser",
    ),
    ("Twitch", "VOD, clip, live"),
    ("Bilibili", "Video; chất lượng cao cần đăng nhập (cookie)"),
    ("SoundCloud", "Âm thanh: chọn kiểu MP3"),
];

/// Danh sách extractor từ `yt-dlp --list-extractors` (gọi ở luồng nền).
pub fn list_extractors(ytdlp: &Path) -> Result<Vec<String>, String> {
    let out = crate::process::command(ytdlp, ["--ignore-config", "--list-extractors"])
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("Không chạy được yt-dlp: {e}"))?;
    if !out.status.success() {
        return Err("yt-dlp --list-extractors lỗi.".into());
    }
    Ok(parse_extractors(&String::from_utf8_lossy(&out.stdout)))
}

pub fn parse_extractors(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

/// AC-06.2: lọc theo từ khóa, không phân biệt hoa thường.
pub fn filter<'a>(all: &'a [String], query: &str) -> Vec<&'a str> {
    let q = query.trim().to_lowercase();
    all.iter()
        .map(String::as_str)
        .filter(|e| q.is_empty() || e.to_lowercase().contains(&q))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_US06_popular_sites_listed() {
        let names: Vec<_> = POPULAR.iter().map(|(n, _)| *n).collect();
        for need in [
            "YouTube",
            "Facebook",
            "Dailymotion",
            "TikTok",
            "Vimeo",
            "Instagram",
            "Twitch",
            "Bilibili",
            "SoundCloud",
        ] {
            assert!(names.contains(&need), "{need}");
        }
        assert!(POPULAR.iter().all(|(_, note)| !note.is_empty()));
    }

    #[test]
    fn test_US06_parse_and_filter_extractors() {
        let all = parse_extractors("youtube\nyoutube:tab\n\n  Dailymotion  \nfacebook:reel\n");
        assert_eq!(all.len(), 4);
        assert_eq!(filter(&all, "YOUTUBE"), ["youtube", "youtube:tab"]);
        assert_eq!(filter(&all, " reel"), ["facebook:reel"]);
        assert_eq!(filter(&all, "").len(), 4);
        assert!(filter(&all, "khong-co").is_empty());
    }
}
