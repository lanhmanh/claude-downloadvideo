//! Hàng đợi tải (F-04): cú pháp danh sách, `queue.json`, dựng tham số yt-dlp.
//! Chạy yt-dlp ở `runner`.

pub mod runner;

use crate::options::{self, AUDIO_BITRATES, OutputKind, OutputOptions, VIDEO_HEIGHTS};
use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const QUEUE_FILE: &str = "queue.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Waiting,
    Running,
    Done,
    Failed,
    Canceled,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Waiting => "Chờ",
            Status::Running => "Đang tải",
            Status::Done => "Xong",
            Status::Failed => "Lỗi",
            Status::Canceled => "Đã hủy",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub url: String,
    #[serde(default)]
    pub title: String,
    pub options: OutputOptions,
    /// Trang gốc của link dò được (F-03), gửi kèm `--referer`.
    #[serde(default)]
    pub referer: Option<String>,
    pub status: Status,
    #[serde(default)]
    pub error: Option<String>,
}

/// Nhãn tùy chọn của một mục, ví dụ "Video 720p mp4", "MP3 192 kbps".
pub fn options_label(o: &OutputOptions) -> String {
    let video = format!(
        "{} {}",
        options::height_label(o.max_height),
        o.container.ext()
    );
    match o.kind {
        OutputKind::Video => format!("Video {video}"),
        OutputKind::Audio => format!("MP3 {} kbps", o.audio_kbps),
        OutputKind::Both => format!("Cả hai: {video} + MP3 {} kbps", o.audio_kbps),
    }
}

/// Một dòng hợp lệ của danh sách.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub url: String,
    pub options: OutputOptions,
}

/// AC-08.1, AC-08.2: `URL` hoặc `URL | video|mp3|both [chất lượng]`; dòng trống, `#` bỏ qua.
/// Trả các dòng đúng và lỗi dạng "Dòng N: …".
pub fn parse_lines(text: &str, defaults: &OutputOptions) -> (Vec<Line>, Vec<String>) {
    let mut ok = Vec::new();
    let mut errors = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match parse_line(line, defaults) {
            Ok(l) => ok.push(l),
            Err(e) => errors.push(format!("Dòng {}: {e}", i + 1)),
        }
    }
    (ok, errors)
}

fn parse_line(line: &str, defaults: &OutputOptions) -> Result<Line, String> {
    let (url, spec) = match line.split_once('|') {
        Some((u, s)) => (u.trim(), Some(s.trim())),
        None => (line, None),
    };
    let url = crate::analyze::validate_url(url)?.to_string();
    let mut o = *defaults;
    if let Some(spec) = spec {
        let mut words = spec.split_whitespace().map(str::to_lowercase);
        let kind = words
            .next()
            .ok_or("thiếu kiểu sau dấu |, ví dụ video 720")?;
        let quality = words.next();
        if let Some(extra) = words.next() {
            return Err(format!("thừa \"{extra}\""));
        }
        o.kind = match kind.as_str() {
            "video" => OutputKind::Video,
            "mp3" => OutputKind::Audio,
            "both" => OutputKind::Both,
            k => {
                return Err(format!(
                    "kiểu \"{k}\" không hợp lệ, dùng video, mp3 hoặc both"
                ));
            }
        };
        if let Some(q) = quality {
            if o.kind == OutputKind::Audio {
                let b: u32 = q
                    .trim_end_matches('k')
                    .parse()
                    .map_err(|_| format!("bitrate \"{q}\" không hợp lệ"))?;
                if !AUDIO_BITRATES.contains(&b) {
                    return Err(format!("bitrate {b} không hỗ trợ, dùng 320, 192 hoặc 128"));
                }
                o.audio_kbps = b;
            } else {
                let h = if q == "best" {
                    None
                } else {
                    Some(
                        q.trim_end_matches('p')
                            .parse::<u32>()
                            .map_err(|_| format!("chất lượng \"{q}\" không hợp lệ"))?,
                    )
                };
                if !VIDEO_HEIGHTS.contains(&h) {
                    return Err(format!(
                        "chất lượng {q} không hỗ trợ, dùng best, 2160, 1440, 1080, 720, 480 hoặc 360"
                    ));
                }
                o.max_height = h;
            }
        }
    }
    Ok(Line { url, options: o })
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Queue {
    pub items: Vec<Item>,
    #[serde(default)]
    next_id: u64,
}

impl Queue {
    /// AC-10.1: đọc `queue.json`; mục đang chạy dở trở về Chờ. File hỏng → hàng đợi trống kèm thông báo.
    pub fn load(data: &Path) -> (Self, Option<String>) {
        let text = match std::fs::read_to_string(data.join(QUEUE_FILE)) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Self::default(), None),
            Err(e) => {
                return (
                    Self::default(),
                    Some(format!("Không đọc được hàng đợi: {e}")),
                );
            }
        };
        match serde_json::from_str::<Self>(&text) {
            Ok(mut q) => {
                // Giữ bản chuẩn hóa của URL và referer (bỏ TAB/CR/LF lọt qua khi sửa tay).
                q.items
                    .retain_mut(|i| match crate::analyze::validate_url(&i.url) {
                        Ok(u) => {
                            i.url = u.to_string();
                            true
                        }
                        Err(_) => false,
                    });
                for i in &mut q.items {
                    i.referer = i
                        .referer
                        .as_deref()
                        .and_then(|r| crate::analyze::validate_url(r).ok())
                        .map(|u| u.to_string());
                    if i.status == Status::Running {
                        i.status = Status::Waiting;
                    }
                }
                q.next_id = q
                    .next_id
                    .max(q.items.iter().map(|i| i.id + 1).max().unwrap_or(0));
                (q, None)
            }
            Err(e) => (
                Self::default(),
                Some(format!("File hàng đợi hỏng, bắt đầu hàng đợi trống: {e}")),
            ),
        }
    }

    pub fn save(&self, data: &Path) -> Result<(), String> {
        std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = data.join(format!("{QUEUE_FILE}.tmp"));
        std::fs::write(&tmp, json).map_err(|e| format!("Không ghi được hàng đợi: {e}"))?;
        std::fs::rename(&tmp, data.join(QUEUE_FILE)).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("Không ghi được hàng đợi: {e}")
        })
    }

    pub fn add(
        &mut self,
        url: String,
        title: String,
        options: OutputOptions,
        referer: Option<String>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(Item {
            id,
            url,
            title,
            options,
            referer,
            status: Status::Waiting,
            error: None,
        });
        id
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    /// AC-08.3: mục Chờ đầu tiên.
    pub fn next_waiting(&self) -> Option<u64> {
        self.items
            .iter()
            .find(|i| i.status == Status::Waiting)
            .map(|i| i.id)
    }

    pub fn retry(&mut self, id: u64) {
        if let Some(i) = self.get_mut(id)
            && matches!(i.status, Status::Failed | Status::Canceled)
        {
            i.status = Status::Waiting;
            i.error = None;
        }
    }

    /// Xóa mục (không xóa mục đang chạy).
    pub fn remove(&mut self, id: u64) {
        self.items
            .retain(|i| i.id != id || i.status == Status::Running);
    }

    pub fn clear_done(&mut self) {
        self.items.retain(|i| i.status != Status::Done);
    }
}

/// Tham số cố định cho mọi lần tải: bỏ config riêng, tiến độ dạng dòng `DV|%|tốc độ|ETA`.
pub const PROGRESS_PREFIX: &str = "DV|";
fn fixed_args() -> Vec<String> {
    [
        "--ignore-config",
        "--newline",
        "--no-colors",
        "--encoding",
        "utf-8",
        "--progress-template",
        "download:DV|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s",
        "--retries",
        "10",
        "--fragment-retries",
        "10",
        "--no-mtime",
    ]
    .map(String::from)
    .to_vec()
}

/// Các lần chạy yt-dlp cho một mục ("Cả hai" là hai lần). URL luôn đứng sau `--`.
pub fn build_runs(
    item: &Item,
    settings: &Settings,
    ffmpeg_dir: Option<&Path>,
) -> Result<Vec<Vec<String>>, String> {
    settings.validate()?;
    crate::analyze::validate_url(&item.url)?;
    let extra = options::parse_extra_args(&settings.extra_args)?;
    let base = options::output_args(&settings.output_dir, &settings.filename_template, &extra);
    Ok(item
        .options
        .format_runs()
        .into_iter()
        .map(|run| {
            let mut a = fixed_args();
            if let Some(dir) = ffmpeg_dir {
                a.push("--ffmpeg-location".into());
                a.push(dir.to_string_lossy().into_owned());
            }
            a.extend(run);
            a.extend(base.iter().cloned());
            if let Some(r) = &item.referer {
                a.push(format!("--referer={r}"));
            }
            a.push("--".into());
            a.push(item.url.clone());
            a
        })
        .collect())
}

/// Thư mục chứa ffmpeg (và ffprobe) để truyền `--ffmpeg-location`.
pub fn ffmpeg_dir(ffmpeg: &Path) -> Option<PathBuf> {
    ffmpeg.parent().map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::Container;

    fn defaults() -> OutputOptions {
        OutputOptions {
            kind: OutputKind::Video,
            max_height: None,
            container: Container::Mp4,
            audio_kbps: 192,
        }
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dv-queue-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn test_US08_parse_lines_with_options_comments_and_errors() {
        let text = "# danh sách\n\nhttps://a.example.com/v1\nhttps://a.example.com/v2 | video 720\n\
                    https://a.example.com/v3 | MP3 320k\nhttps://a.example.com/v4 | both 1080p\n\
                    ftp://x\nhttps://a.example.com/v5 | gif\nhttps://a.example.com/v6 | video 999\n\
                    https://a.example.com/v7 | mp3 64\nhttps://a.example.com/v8 | video 720 thừa\n\
                    https://a.example.com/v9 | video best";
        let (ok, err) = parse_lines(text, &defaults());
        assert_eq!(ok.len(), 5);
        assert_eq!(ok[0].options, defaults());
        assert_eq!(
            (ok[1].options.kind, ok[1].options.max_height),
            (OutputKind::Video, Some(720))
        );
        assert_eq!(
            (ok[2].options.kind, ok[2].options.audio_kbps),
            (OutputKind::Audio, 320)
        );
        assert_eq!(
            (ok[3].options.kind, ok[3].options.max_height),
            (OutputKind::Both, Some(1080))
        );
        assert_eq!(ok[4].options.max_height, None);
        assert_eq!(err.len(), 5);
        assert!(err[0].starts_with("Dòng 7:"), "{err:?}");
        assert!(err[1].starts_with("Dòng 8:"));
        assert!(err[4].starts_with("Dòng 11:"));
    }

    #[test]
    fn test_US08_next_waiting_in_order_and_retry() {
        let mut q = Queue::default();
        let a = q.add(
            "https://x.example.com/1".into(),
            String::new(),
            defaults(),
            None,
        );
        let b = q.add(
            "https://x.example.com/2".into(),
            String::new(),
            defaults(),
            None,
        );
        assert_eq!(q.next_waiting(), Some(a));
        q.get_mut(a).unwrap().status = Status::Failed;
        assert_eq!(q.next_waiting(), Some(b));
        q.retry(a);
        assert_eq!(q.next_waiting(), Some(a));
        q.get_mut(a).unwrap().status = Status::Running;
        q.remove(a);
        assert_eq!(q.items.len(), 2, "không xóa mục đang chạy");
    }

    #[test]
    fn test_US08_build_runs_order_and_url_after_separator() {
        let settings = Settings {
            output_dir: std::env::temp_dir(),
            extra_args: "-N 4".into(),
            ..Settings::default()
        };
        let mut q = Queue::default();
        let opts = OutputOptions {
            kind: OutputKind::Both,
            max_height: Some(720),
            ..defaults()
        };
        let id = q.add(
            "https://x.example.com/-v".into(),
            String::new(),
            opts,
            Some("https://page.example.com/a b".into()),
        );
        let item = q.items.iter().find(|i| i.id == id).unwrap();
        let runs = build_runs(item, &settings, Some(Path::new("/opt/ff"))).unwrap();
        assert_eq!(runs.len(), 2);
        for r in &runs {
            assert_eq!(r[0], "--ignore-config");
            assert_eq!(&r[r.len() - 2..], ["--", "https://x.example.com/-v"]);
            assert!(r.contains(&"--referer=https://page.example.com/a b".to_string()));
            let ff = r.iter().position(|x| x == "--ffmpeg-location").unwrap();
            assert_eq!(r[ff + 1], "/opt/ff");
            assert!(r.contains(&"-N".to_string()));
        }
        assert!(runs[1].contains(&"-x".to_string()));
    }

    #[test]
    fn test_US08_build_runs_rejects_invalid_settings() {
        let settings = Settings {
            filename_template: "/abs.%(ext)s".into(),
            ..Settings::default()
        };
        let mut q = Queue::default();
        q.add(
            "https://x.example.com/1".into(),
            String::new(),
            defaults(),
            None,
        );
        assert!(build_runs(&q.items[0], &settings, None).is_err());
    }

    #[test]
    fn test_US10_save_load_resets_running_and_drops_bad_entries() {
        let d = tmp("persist");
        let mut q = Queue::default();
        let a = q.add(
            "https://x.example.com/1".into(),
            "Một".into(),
            defaults(),
            None,
        );
        let b = q.add(
            "https://x.example.com/2".into(),
            String::new(),
            defaults(),
            None,
        );
        q.get_mut(a).unwrap().status = Status::Running;
        q.get_mut(b).unwrap().status = Status::Failed;
        q.get_mut(b).unwrap().error = Some("lỗi".into());
        q.save(&d).unwrap();
        let (back, note) = Queue::load(&d);
        assert!(note.is_none());
        assert_eq!(back.items[0].status, Status::Waiting);
        assert_eq!(back.items[1].status, Status::Failed);
        assert_eq!(back.items[0].title, "Một");
        let mut back = back;
        assert_eq!(
            back.add(
                "https://x.example.com/3".into(),
                String::new(),
                defaults(),
                None
            ),
            2
        );

        std::fs::write(
            d.join(QUEUE_FILE),
            r#"{"items":[{"id":5,"url":"file:///etc/passwd","options":{},"status":"waiting"},
                {"id":6,"url":"https://x.example.com/ok","options":{},"status":"done","referer":"javascript:x"}],"next_id":0}"#,
        )
        .unwrap();
        let (q2, _) = Queue::load(&d);
        assert_eq!(q2.items.len(), 1);
        assert_eq!(q2.items[0].referer, None);
        std::fs::write(d.join(QUEUE_FILE), "{bad").unwrap();
        assert!(Queue::load(&d).1.is_some());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn test_US08_add_keeps_given_options_and_referer() {
        let mut q = Queue::default();
        let o = OutputOptions {
            kind: OutputKind::Audio,
            audio_kbps: 320,
            ..defaults()
        };
        q.add(
            "https://x.example.com/v".into(),
            "T".into(),
            o,
            Some("https://x.example.com/page".into()),
        );
        let it = &q.items[0];
        assert_eq!(it.options, o);
        assert_eq!(it.referer.as_deref(), Some("https://x.example.com/page"));
        assert_eq!(it.status, Status::Waiting);
    }

    #[test]
    fn test_US08_options_label() {
        let o = OutputOptions {
            kind: OutputKind::Both,
            max_height: Some(1080),
            ..defaults()
        };
        assert_eq!(options_label(&o), "Cả hai: 1080p mp4 + MP3 192 kbps");
    }

    #[test]
    #[ignore = "cần mạng, yt-dlp và ffmpeg trên PATH"]
    fn test_US08_live_both_downloads_video_and_mp3() {
        use crate::core_mgr::{find_in, search_dirs};
        let dirs = search_dirs(std::env::var_os("PATH"));
        let ytdlp = find_in(&dirs, "yt-dlp").expect("yt-dlp");
        let ffmpeg = find_in(&dirs, "ffmpeg").expect("ffmpeg");
        let out = tmp("live-both");
        std::fs::create_dir_all(&out).unwrap();
        let settings = Settings {
            output_dir: out.clone(),
            ..Settings::default()
        };
        let mut q = Queue::default();
        let opts = OutputOptions {
            kind: OutputKind::Both,
            max_height: Some(360),
            audio_kbps: 128,
            ..defaults()
        };
        q.add(
            "https://www.youtube.com/watch?v=jNQXAC9IVRw".into(),
            String::new(),
            opts,
            None,
        );
        let runs = build_runs(&q.items[0], &settings, ffmpeg_dir(&ffmpeg).as_deref()).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let job = runner::Job {
            id: 0,
            ytdlp,
            out_dir: out.clone(),
            runs,
        };
        runner::spawn(job, tx, Default::default(), || {});
        let events: Vec<_> = rx.iter().collect();
        assert!(
            events
                .iter()
                .any(|e| matches!(e, runner::RunEvent::Progress { .. })),
            "có tiến độ"
        );
        assert_eq!(
            events.last(),
            Some(&runner::RunEvent::Finished {
                id: 0,
                outcome: runner::Outcome::Done
            }),
            "{events:?}"
        );
        let mut names: Vec<String> = std::fs::read_dir(&out)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(
            names[0].ends_with("[jNQXAC9IVRw].mp3") && names[1].ends_with("[jNQXAC9IVRw].mp4"),
            "{names:?}"
        );
        let _ = std::fs::remove_dir_all(&out);
    }
}
