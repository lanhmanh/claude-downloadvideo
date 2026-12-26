//! Chạy một mục hàng đợi ở luồng nền (US-09): tiến độ, hủy, log đã che cookie.

use super::PROGRESS_PREFIX;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

/// yt-dlp thoát mã 0 nhưng không ghép được vì ffmpeg không chạy.
pub const NOT_MERGED: &str = "ffmpeg không chạy được nên chưa ghép hình và tiếng (còn file .fNNN riêng trong thư mục lưu). Vào tab Core bấm Kiểm tra ngay hoặc Tải core, rồi bấm Thử lại.";

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Done,
    Failed(String),
    Canceled,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RunEvent {
    Progress {
        id: u64,
        fraction: f32,
        speed: String,
        eta: String,
    },
    Log {
        id: u64,
        line: String,
    },
    Finished {
        id: u64,
        outcome: Outcome,
    },
}

pub struct Job {
    pub id: u64,
    pub ytdlp: PathBuf,
    pub out_dir: PathBuf,
    pub runs: Vec<Vec<String>>,
}

/// Dòng tiến độ `DV|  45.3%|1.20MiB/s|00:12` → (0.453, tốc độ, ETA).
pub fn parse_progress(line: &str) -> Option<(f32, String, String)> {
    let rest = line.trim().strip_prefix(PROGRESS_PREFIX)?;
    let mut parts = rest.split('|').map(str::trim);
    let pct = parts
        .next()?
        .trim_end_matches('%')
        .trim()
        .parse::<f32>()
        .ok()?;
    let clean = |s: Option<&str>| match s {
        Some(v) if !v.is_empty() && v != "NA" && !v.contains("Unknown") => v.to_string(),
        _ => "—".to_string(),
    };
    Some((
        (pct / 100.0).clamp(0.0, 1.0),
        clean(parts.next()),
        clean(parts.next()),
    ))
}

/// Độ dài tối đa một dòng log giữ lại.
const MAX_LINE: usize = 4096;

/// Byte của một dòng → chuỗi (lossy), bỏ xuống dòng, cắt còn `MAX_LINE` byte.
pub fn clip_line(buf: &[u8]) -> String {
    let s = String::from_utf8_lossy(buf);
    let s = s.trim_end_matches(['\n', '\r']);
    if s.len() <= MAX_LINE {
        return s.to_string();
    }
    let mut end = MAX_LINE;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &s[..end])
}

/// Tên tham số query có thể chứa bí mật (link ký, token).
const SECRET_PARAMS: [&str; 8] = [
    "token",
    "sig",
    "signature",
    "key",
    "auth",
    "session",
    "password",
    "policy",
];

/// Che giá trị header nhạy cảm, tham số query bí mật và `user:pass@` trong URL.
pub fn redact(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    for key in ["set-cookie:", "cookie:", "authorization:"] {
        if let Some(p) = lower.find(key) {
            return format!("{}{} [đã che]", &line[..p], &line[p..p + key.len()]);
        }
    }
    redact_urls(line)
}

fn redact_urls(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(p) = rest.find("://") {
        out.push_str(&rest[..p + 3]);
        let after = &rest[p + 3..];
        let end = after
            .find(|c: char| c.is_whitespace() || "\"'<>".contains(c))
            .unwrap_or(after.len());
        let url = &after[..end];
        let host_start = url.find('/').unwrap_or(url.len());
        let (auth_host, tail) = url.split_at(host_start);
        match auth_host.rsplit_once('@') {
            Some((_, host)) => {
                out.push_str("[đã che]@");
                out.push_str(host);
            }
            None => out.push_str(auth_host),
        }
        match tail.split_once('?') {
            Some((path, query)) => {
                out.push_str(path);
                out.push('?');
                let parts: Vec<String> = query
                    .split('&')
                    .map(|kv| match kv.split_once('=') {
                        Some((k, _))
                            if SECRET_PARAMS
                                .iter()
                                .any(|s| k.to_ascii_lowercase().contains(s)) =>
                        {
                            format!("{k}=[đã che]")
                        }
                        _ => kv.to_string(),
                    })
                    .collect();
                out.push_str(&parts.join("&"));
            }
            None => out.push_str(tail),
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

/// Đường dẫn file đích yt-dlp đang ghi, từ dòng `[download] Destination: …`.
pub fn destination(line: &str) -> Option<PathBuf> {
    line.trim()
        .strip_prefix("[download] Destination: ")
        .map(PathBuf::from)
}

/// Sau khi hủy: xóa `.part`, `.ytdl`, `.part-FragN` của các file đích, chỉ trong thư mục đầu ra.
pub fn cleanup_partials(out_dir: &Path, dests: &[PathBuf]) -> usize {
    let Ok(root) = out_dir.canonicalize() else {
        return 0;
    };
    let mut removed = 0;
    for d in dests {
        let (Some(parent), Some(name)) = (d.parent(), d.file_name().and_then(|n| n.to_str()))
        else {
            continue;
        };
        let Ok(parent) = parent.canonicalize() else {
            continue;
        };
        if !parent.starts_with(&root) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&parent) else {
            continue;
        };
        for e in entries.flatten() {
            let f = e.file_name();
            let Some(f) = f.to_str() else { continue };
            let partial = f == format!("{name}.part")
                || f == format!("{name}.ytdl")
                || f.starts_with(&format!("{name}.part-Frag"));
            if partial && e.path().is_file() && std::fs::remove_file(e.path()).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

/// Chạy job ở luồng nền. `cancel` bật lên → dừng cả cây tiến trình (AC-09.2).
pub fn spawn(
    job: Job,
    tx: Sender<RunEvent>,
    cancel: Arc<AtomicBool>,
    notify: impl Fn() + Send + 'static,
) {
    std::thread::spawn(move || {
        let id = job.id;
        let outcome = run_job(&job, &tx, &cancel, &notify);
        let _ = tx.send(RunEvent::Finished { id, outcome });
        notify();
    });
}

fn run_job(job: &Job, tx: &Sender<RunEvent>, cancel: &AtomicBool, notify: &dyn Fn()) -> Outcome {
    let n = job.runs.len().max(1) as f32;
    let mut dests = Vec::new();
    for (i, args) in job.runs.iter().enumerate() {
        let mut child = match crate::process::command(&job.ytdlp, args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => return Outcome::Failed(format!("Không chạy được yt-dlp: {e}")),
        };
        let (ltx, lrx) = mpsc::channel::<(bool, String)>();
        let readers: Vec<_> = [
            child
                .stdout
                .take()
                .map(|s| Box::new(s) as Box<dyn Read + Send>),
            child
                .stderr
                .take()
                .map(|s| Box::new(s) as Box<dyn Read + Send>),
        ]
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(k, r)| {
            let ltx = ltx.clone();
            std::thread::spawn(move || {
                // Đọc tới EOF kể cả byte không phải UTF-8; mỗi dòng cắt còn MAX_LINE byte.
                let mut reader = BufReader::new(r);
                let mut buf = Vec::new();
                loop {
                    buf.clear();
                    match reader.read_until(b'\n', &mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            let line = clip_line(&buf);
                            if ltx.send((k == 1, line)).is_err() {
                                break;
                            }
                        }
                    }
                }
            })
        })
        .collect();
        drop(ltx);

        let mut last_error: Option<String> = None;
        let mut not_merged = false;
        let mut canceled = false;
        loop {
            if !canceled && cancel.load(Ordering::Relaxed) {
                canceled = true;
                crate::process::kill_tree(&mut child);
            }
            match lrx.recv_timeout(Duration::from_millis(100)) {
                Ok((is_err, line)) => {
                    if let Some((p, speed, eta)) = parse_progress(&line) {
                        let fraction = (i as f32 + p) / n;
                        let _ = tx.send(RunEvent::Progress {
                            id: job.id,
                            fraction,
                            speed,
                            eta,
                        });
                    } else {
                        if let Some(d) = destination(&line) {
                            dests.push(d);
                        }
                        let line = redact(&line);
                        if line.contains("won't be merged")
                            || line.contains("ffmpeg is not installed")
                        {
                            not_merged = true;
                        }
                        if is_err && line.contains("ERROR") {
                            last_error = Some(
                                line.trim()
                                    .trim_start_matches("ERROR:")
                                    .trim()
                                    .chars()
                                    .take(400)
                                    .collect(),
                            );
                        }
                        let _ = tx.send(RunEvent::Log { id: job.id, line });
                    }
                    notify();
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        for r in readers {
            let _ = r.join();
        }
        let status = child.wait();
        if canceled {
            cleanup_partials(&job.out_dir, &dests);
            return Outcome::Canceled;
        }
        match status {
            Ok(s) if s.success() && not_merged => return Outcome::Failed(NOT_MERGED.into()),
            Ok(s) if s.success() => {}
            Ok(s) => {
                return Outcome::Failed(last_error.unwrap_or_else(|| {
                    format!(
                        "yt-dlp dừng với mã {}",
                        s.code().map_or("?".into(), |c| c.to_string())
                    )
                }));
            }
            Err(e) => return Outcome::Failed(e.to_string()),
        }
    }
    Outcome::Done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_US09_parse_progress_lines() {
        let (p, s, e) = parse_progress("DV|  45.3%|  1.20MiB/s|00:12").unwrap();
        assert!((p - 0.453).abs() < 1e-4);
        assert_eq!((s.as_str(), e.as_str()), ("1.20MiB/s", "00:12"));
        let (p, s, e) = parse_progress("DV|100.0%|Unknown B/s|NA").unwrap();
        assert_eq!((p, s.as_str(), e.as_str()), (1.0, "—", "—"));
        assert!(parse_progress("[download] 45.3% of 10MiB").is_none());
        assert!(parse_progress("DV|N/A%||").is_none());
    }

    #[test]
    fn test_US09_redact_sensitive_headers() {
        assert_eq!(
            redact("Request: Cookie: SID=abc; x=1"),
            "Request: Cookie: [đã che]"
        );
        assert_eq!(
            redact("authorization: Bearer xyz"),
            "authorization: [đã che]"
        );
        assert_eq!(redact("[download] 10%"), "[download] 10%");
        assert_eq!(
            redact(
                "ERROR: 403 https://cdn.example.com/v/a.m3u8?Signature=abc&x=1&access_token=t ok"
            ),
            "ERROR: 403 https://cdn.example.com/v/a.m3u8?Signature=[đã che]&x=1&access_token=[đã che] ok"
        );
        assert_eq!(
            redact("proxy http://user:pa@ss@10.0.0.1:8080/ x"),
            "proxy http://[đã che]@10.0.0.1:8080/ x"
        );
        assert_eq!(
            redact("https://a.example.com/watch?v=1"),
            "https://a.example.com/watch?v=1"
        );
    }

    #[test]
    fn test_US09_clip_line_lossy_and_capped() {
        assert_eq!(clip_line(b"ti\xffu\r\n"), "ti\u{fffd}u");
        let long = vec![b'a'; 10_000];
        assert_eq!(clip_line(&long).len(), MAX_LINE + "…".len());
    }

    #[test]
    fn test_US09_cleanup_partials_only_inside_out_dir() {
        let root = std::env::temp_dir().join(format!("dv-runner-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let out = root.join("out");
        let other = root.join("other");
        std::fs::create_dir_all(&out).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        for f in [
            "v.mp4.part",
            "v.mp4.ytdl",
            "v.mp4.part-Frag3",
            "keep.mp4",
            "v.mp4",
        ] {
            std::fs::write(out.join(f), b"x").unwrap();
        }
        std::fs::write(other.join("v.mp4.part"), b"x").unwrap();
        let line = format!("[download] Destination: {}", out.join("v.mp4").display());
        let dests = vec![destination(&line).unwrap(), other.join("v.mp4")];
        assert_eq!(cleanup_partials(&out, &dests), 3);
        assert!(out.join("keep.mp4").exists() && out.join("v.mp4").exists());
        assert!(
            other.join("v.mp4.part").exists(),
            "ngoài thư mục đầu ra thì không xóa"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Lỗi 2026-12-26: ffmpeg hỏng → yt-dlp không ghép hình và tiếng, vẫn thoát mã 0,
    /// mục bị báo Xong dù chỉ có hai file .fNNN riêng.
    #[cfg(unix)]
    #[test]
    fn test_US09_runner_fails_when_formats_not_merged() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("dv-fake-nomerge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fake = dir.join("yt-dlp");
        std::fs::write(
            &fake,
            "#!/bin/sh\necho 'WARNING: You have requested merging of multiple formats but ffmpeg is not installed. The formats won'\\''t be merged' >&2\n\
             echo 'DV|100.0%|1MiB/s|00:00'\nexit 0\n",
        )
        .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let (tx, rx) = mpsc::channel();
        let job = Job {
            id: 9,
            ytdlp: fake,
            out_dir: dir.clone(),
            runs: vec![vec!["ok".into()]],
        };
        spawn(job, tx, Arc::new(AtomicBool::new(false)), || {});
        let last = rx.iter().last();
        match last {
            Some(RunEvent::Finished {
                outcome: Outcome::Failed(msg),
                ..
            }) => assert!(msg.contains("ffmpeg"), "{msg}"),
            other => panic!("phải báo lỗi chưa ghép, được {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn test_US09_runner_reports_progress_failure_and_cancel() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("dv-fake-ytdlp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // yt-dlp giả: in tiến độ, rồi lỗi hoặc ngủ lâu tùy tham số đầu.
        let fake = dir.join("yt-dlp");
        std::fs::write(
            &fake,
            "#!/bin/sh\necho 'DV| 50.0%|1MiB/s|00:01'\nif [ \"$1\" = fail ]; then echo 'ERROR: Video unavailable' >&2; exit 1; fi\n\
             if [ \"$1\" = slow ]; then sleep 30; fi\necho 'DV|100.0%|1MiB/s|00:00'\n",
        )
        .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let run = |arg: &str, runs: usize, cancel_after: Option<Duration>| {
            let (tx, rx) = mpsc::channel();
            let cancel = Arc::new(AtomicBool::new(false));
            let job = Job {
                id: 7,
                ytdlp: fake.clone(),
                out_dir: dir.clone(),
                runs: vec![vec![arg.to_string()]; runs],
            };
            spawn(job, tx, cancel.clone(), || {});
            if let Some(d) = cancel_after {
                std::thread::sleep(d);
                cancel.store(true, Ordering::Relaxed);
            }
            let events: Vec<_> = rx.iter().collect();
            events
        };
        let ok = run("ok", 2, None);
        let fractions: Vec<f32> = ok
            .iter()
            .filter_map(|e| match e {
                RunEvent::Progress { fraction, .. } => Some(*fraction),
                _ => None,
            })
            .collect();
        assert_eq!(fractions, [0.25, 0.5, 0.75, 1.0]);
        assert_eq!(
            ok.last(),
            Some(&RunEvent::Finished {
                id: 7,
                outcome: Outcome::Done
            })
        );
        let fail = run("fail", 1, None);
        assert_eq!(
            fail.last(),
            Some(&RunEvent::Finished {
                id: 7,
                outcome: Outcome::Failed("Video unavailable".into())
            })
        );
        let start = std::time::Instant::now();
        let canceled = run("slow", 1, Some(Duration::from_millis(500)));
        assert_eq!(
            canceled.last(),
            Some(&RunEvent::Finished {
                id: 7,
                outcome: Outcome::Canceled
            })
        );
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "hủy phải dừng ngay"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
