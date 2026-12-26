//! F-01 — Quản lý core yt-dlp và ffmpeg: dò, kiểm bản mới, tải và cập nhật (US-01, US-02).
//! Mọi việc chạy ở luồng nền, gửi `Event` về UI qua mpsc.

pub mod install;
pub mod sources;
pub mod version;

use crate::paths;
use crate::process;
use serde::{Deserialize, Serialize};
use sources::FfmpegPackage;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::{SystemTime, UNIX_EPOCH};

/// Kiểm bản mới tối đa mỗi 24 giờ (SPEC §6 #4).
pub const CHECK_INTERVAL_SECS: u64 = 24 * 60 * 60;
const STATE_FILE: &str = "core-state.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Do app tải và quản lý.
    Managed,
    /// Có sẵn trên máy (PATH, Homebrew, MacPorts): app không cập nhật.
    System,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolInfo {
    pub path: Option<PathBuf>,
    pub version: Option<String>,
    pub source: Source,
}

impl ToolInfo {
    fn missing() -> Self {
        Self {
            path: None,
            version: None,
            source: Source::Missing,
        }
    }
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreState {
    /// Bản ffmpeg do app cài (id của gói), để biết có bản mới.
    pub ffmpeg_id: Option<String>,
    pub last_check: Option<u64>,
    pub latest_ytdlp: Option<String>,
    pub latest_ffmpeg_id: Option<String>,
    pub latest_ffmpeg_label: Option<String>,
    #[serde(default = "yes")]
    pub auto_check: bool,
}

impl CoreState {
    pub fn load(data: &Path) -> Self {
        fs::read_to_string(data.join(STATE_FILE))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(CoreState {
                auto_check: true,
                ..Default::default()
            })
    }

    pub fn save(&self, data: &Path) -> Result<(), String> {
        fs::create_dir_all(data).map_err(|e| format!("Không tạo được {}: {e}", data.display()))?;
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = data.join(format!("{STATE_FILE}.tmp"));
        fs::write(&tmp, json)
            .and_then(|_| fs::rename(&tmp, data.join(STATE_FILE)))
            .map_err(|e| e.to_string())
    }

    pub fn check_due(&self, now: u64) -> bool {
        self.last_check
            .is_none_or(|t| now.saturating_sub(t) >= CHECK_INTERVAL_SECS)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub ytdlp: ToolInfo,
    pub ffmpeg: ToolInfo,
    pub state: CoreState,
    /// ffmpeg/ffprobe hệ thống tìm thấy nhưng không chạy được (bị bỏ qua).
    pub broken_ffmpeg: Vec<PathBuf>,
}

impl Snapshot {
    pub fn missing(&self) -> Vec<&'static str> {
        let mut m = Vec::new();
        if self.ytdlp.source == Source::Missing {
            m.push("yt-dlp");
        }
        if self.ffmpeg.source == Source::Missing {
            m.push("ffmpeg");
        }
        m
    }

    /// Bản yt-dlp mới hơn bản đang cài (chỉ với bản app quản lý).
    pub fn ytdlp_update(&self) -> Option<&str> {
        let latest = self.state.latest_ytdlp.as_deref()?;
        let current = self.ytdlp.version.as_deref()?;
        (self.ytdlp.source == Source::Managed && version::is_newer(latest, current))
            .then_some(latest)
    }

    pub fn ffmpeg_update(&self) -> Option<&str> {
        let latest = self.state.latest_ffmpeg_id.as_deref()?;
        let changed = self.state.ffmpeg_id.as_deref() != Some(latest);
        (self.ffmpeg.source == Source::Managed && changed)
            .then(|| self.state.latest_ffmpeg_label.as_deref().unwrap_or(latest))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Snapshot lớn hơn các biến thể khác, nhưng chỉ gửi vài lần mỗi lần kiểm core.
#[allow(clippy::large_enum_variant)]
pub enum Event {
    Snapshot(Snapshot),
    Progress {
        label: String,
        done: u64,
        total: Option<u64>,
    },
    Error(String),
    Done(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    /// Dò core; kiểm bản mới nếu đến hạn (hoặc `force`).
    Check { force: bool },
    /// Tải core còn thiếu và cập nhật core cũ.
    Install,
}

fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Thời gian tối đa cho `--version` / `-version`. yt-dlp bản đóng gói có thể mất ~20 s
/// lần đầu trên máy Intel; ffmpeg thường dưới 1 s.
const VERSION_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

/// Chạy `bin arg`, trả stdout nếu thoát thành công trong `VERSION_TIMEOUT`;
/// treo quá hạn thì dừng cả cây tiến trình và coi như không chạy được.
fn run_version(bin: &Path, arg: &str) -> Option<String> {
    run_with_timeout(bin, arg, VERSION_TIMEOUT)
}

fn run_with_timeout(bin: &Path, arg: &str, timeout: std::time::Duration) -> Option<String> {
    use std::io::Read;
    use std::process::Stdio;
    let mut child = process::command(bin, [arg])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    // Đọc ở luồng riêng để output lớn không làm đầy pipe và chặn tiến trình con.
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        buf
    });
    let start = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if start.elapsed() < timeout => {
                std::thread::sleep(std::time::Duration::from_millis(50))
            }
            _ => {
                process::kill_tree(&mut child);
                break None;
            }
        }
    };
    let out = reader.join().unwrap_or_default();
    status?
        .success()
        .then(|| String::from_utf8_lossy(&out).into_owned())
}

/// Bỏ thư mục PATH không an toàn để chạy thử: đường dẫn tương đối (tính theo thư mục
/// hiện tại) và thư mục ai cũng ghi được mà không có sticky bit.
fn safe_search_dir(d: &Path) -> bool {
    if !d.is_absolute() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(m) = fs::metadata(d) {
            let mode = m.permissions().mode();
            if mode & 0o002 != 0 && mode & 0o1000 == 0 {
                return false;
            }
        }
    }
    true
}

/// Thư mục tìm ffmpeg hệ thống: PATH, cộng các thư mục MacPorts/Homebrew
/// (app mở từ Finder không thừa hưởng PATH của shell). MacPorts xếp trước.
pub fn search_dirs(path_var: Option<std::ffi::OsString>) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = path_var
        .map(|p| {
            std::env::split_paths(&p)
                .filter(|d| safe_search_dir(d))
                .collect()
        })
        .unwrap_or_default();
    if cfg!(target_os = "macos") {
        for extra in ["/opt/local/bin", "/opt/homebrew/bin", "/usr/local/bin"] {
            let extra = PathBuf::from(extra);
            if !dirs.contains(&extra) {
                dirs.push(extra);
            }
        }
    }
    dirs
}

/// Thư mục đầu tiên có cả ffmpeg và ffprobe **chạy được** (`works`); trả kèm các file
/// tìm thấy mà không chạy được (ví dụ thiếu thư viện động sau khi brew cleanup).
pub fn find_system_ffmpeg(
    dirs: &[PathBuf],
    works: impl Fn(&Path) -> bool,
) -> (Option<PathBuf>, Vec<PathBuf>) {
    let mut broken = Vec::new();
    for d in dirs {
        let ffmpeg = d.join(exe("ffmpeg"));
        let ffprobe = d.join(exe("ffprobe"));
        if !ffmpeg.is_file() || !ffprobe.is_file() {
            continue;
        }
        let mut ok = true;
        for p in [&ffmpeg, &ffprobe] {
            if !works(p) {
                ok = false;
                if !broken.contains(p) {
                    broken.push(p.clone());
                }
            }
        }
        if ok {
            return (Some(ffmpeg), broken);
        }
    }
    (None, broken)
}

#[cfg(test)]
pub fn find_in(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    dirs.iter().map(|d| d.join(name)).find(|p| p.is_file())
}

pub fn detect(data: &Path) -> Snapshot {
    let bin = paths::bin_dir(data);
    let state = CoreState::load(data);

    let ytdlp_path = bin.join(exe("yt-dlp"));
    let ytdlp = if ytdlp_path.is_file() {
        let version = run_version(&ytdlp_path, "--version").map(|v| v.trim().to_string());
        ToolInfo {
            path: Some(ytdlp_path),
            version,
            source: Source::Managed,
        }
    } else {
        ToolInfo::missing()
    };

    let managed = bin.join(exe("ffmpeg"));
    let mut broken_ffmpeg = Vec::new();
    let (ffmpeg_path, source) = if managed.is_file() && bin.join(exe("ffprobe")).is_file() {
        (Some(managed), Source::Managed)
    } else {
        let dirs = search_dirs(std::env::var_os("PATH"));
        let (found, broken) = find_system_ffmpeg(&dirs, |p| run_version(p, "-version").is_some());
        broken_ffmpeg = broken;
        match found {
            Some(p) => (Some(p), Source::System),
            None => (None, Source::Missing),
        }
    };
    let ffmpeg = match ffmpeg_path {
        Some(p) => {
            let version =
                run_version(&p, "-version").and_then(|o| version::parse_ffmpeg_version(&o));
            ToolInfo {
                path: Some(p),
                version,
                source,
            }
        }
        None => ToolInfo::missing(),
    };
    Snapshot {
        ytdlp,
        ffmpeg,
        state,
        broken_ffmpeg,
    }
}

/// Chạy job ở luồng nền. `notify` được gọi sau mỗi sự kiện để UI vẽ lại.
pub fn spawn(job: Job, data: PathBuf, tx: Sender<Event>, notify: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        let send = |e: Event| {
            let _ = tx.send(e);
            notify();
        };
        let result = match job {
            Job::Check { force } => check(&data, force),
            Job::Install => install_all(&data, &send),
        };
        match result {
            Ok(Some(msg)) => send(Event::Done(msg)),
            Ok(None) => {}
            Err(e) => send(Event::Error(e)),
        }
        send(Event::Snapshot(detect(&data)));
    });
}

fn check(data: &Path, force: bool) -> Result<Option<String>, String> {
    let mut state = CoreState::load(data);
    if !force && (!state.auto_check || !state.check_due(now())) {
        return Ok(None);
    }
    let client = sources::client().map_err(|e| e.to_string())?;
    state.latest_ytdlp = Some(sources::fetch_ytdlp_latest_tag()?);
    let pkg = sources::fetch_ffmpeg_latest(&client, sources::current_platform())?;
    state.latest_ffmpeg_id = Some(pkg.id);
    state.latest_ffmpeg_label = Some(pkg.label);
    state.last_check = Some(now());
    state.save(data)?;
    Ok(force.then(|| "Đã kiểm tra bản mới".to_string()))
}

fn install_all(data: &Path, send: &dyn Fn(Event)) -> Result<Option<String>, String> {
    let platform = sources::current_platform();
    let bin = paths::bin_dir(data);
    fs::create_dir_all(&bin).map_err(|e| format!("Không tạo được {}: {e}", bin.display()))?;
    let client = sources::client().map_err(|e| e.to_string())?;
    let before = detect(data);
    let mut state = before.state.clone();
    let mut done = Vec::new();

    let ytdlp_needed = before.ytdlp.source == Source::Missing || before.ytdlp_update().is_some();
    if ytdlp_needed {
        let asset = sources::ytdlp_asset(platform).ok_or("Hệ điều hành chưa được hỗ trợ")?;
        let tag = sources::fetch_ytdlp_latest_tag()?;
        let sums = sources::fetch_text(&client, &sources::ytdlp_url(&tag, "SHA2-256SUMS"))?;
        let expected = sources::parse_checksums(&sums, asset)
            .ok_or("SHA2-256SUMS không có checksum cho yt-dlp")?;
        let tmp = bin.join(".yt-dlp.download");
        download(
            &client,
            &sources::ytdlp_url(&tag, asset),
            &tmp,
            &expected,
            "yt-dlp",
            send,
        )?;
        install::place_executable(&tmp, &bin.join(exe("yt-dlp"))).map_err(|e| e.to_string())?;
        state.latest_ytdlp = Some(tag.clone());
        done.push(format!("yt-dlp {tag}"));
    }

    let ffmpeg_needed = before.ffmpeg.source == Source::Missing || before.ffmpeg_update().is_some();
    if ffmpeg_needed {
        let pkg = install_ffmpeg(&client, platform, &bin, send)?;
        state.ffmpeg_id = Some(pkg.id.clone());
        state.latest_ffmpeg_id = Some(pkg.id);
        state.latest_ffmpeg_label = Some(pkg.label.clone());
        done.push(format!("ffmpeg {}", pkg.label));
    }

    state.save(data)?;
    Ok(Some(if done.is_empty() {
        "Core đã là bản mới nhất".into()
    } else {
        format!("Đã cài {}", done.join(", "))
    }))
}

/// Tải gói ffmpeg mới nhất cho nền tảng, kiểm SHA256 từng file, giải nén ffmpeg + ffprobe vào `bin`.
fn install_ffmpeg(
    client: &reqwest::blocking::Client,
    platform: sources::Platform,
    bin: &Path,
    send: &dyn Fn(Event),
) -> Result<FfmpegPackage, String> {
    let pkg = sources::fetch_ffmpeg_latest(client, platform)?;
    for (i, archive) in pkg.archives.iter().enumerate() {
        let expected = match (&archive.sha256, &archive.sha256_url) {
            (Some(sha), _) => sha.clone(),
            (None, Some(url)) => {
                let text = sources::fetch_text(client, url)?;
                let name = archive.url.rsplit('/').next().unwrap_or_default();
                sources::parse_checksums(&text, name).ok_or("Không đọc được checksum của ffmpeg")?
            }
            (None, None) => return Err("Thiếu checksum của ffmpeg, không cài".into()),
        };
        let tmp = bin.join(format!(".ffmpeg-{i}.zip"));
        download(
            client,
            &archive.url,
            &tmp,
            &expected,
            archive.entries[0],
            send,
        )?;
        let result = install::extract_binaries(&tmp, &archive.entries, bin);
        let _ = fs::remove_file(&tmp);
        result?;
    }
    Ok(pkg)
}

fn download(
    client: &reqwest::blocking::Client,
    url: &str,
    tmp: &Path,
    expected_sha: &str,
    label: &str,
    send: &dyn Fn(Event),
) -> Result<(), String> {
    let mut resp = client
        .get(url)
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("Không tải được {label}: {e}"))?;
    let total = resp.content_length();
    let mut last_sent = 0u64;
    let actual = install::copy_hashing(&mut resp, tmp, install::MAX_DOWNLOAD_BYTES, |n| {
        if n - last_sent >= 512 * 1024 || Some(n) == total {
            last_sent = n;
            send(Event::Progress {
                label: label.to_string(),
                done: n,
                total,
            });
        }
    })
    .map_err(|e| {
        let _ = fs::remove_file(tmp);
        format!("Lỗi khi tải {label}: {e}")
    })?;
    install::verify_or_discard(tmp, &actual, expected_sha)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(ytdlp_ver: &str, latest: Option<&str>, source: Source) -> Snapshot {
        Snapshot {
            ytdlp: ToolInfo {
                path: Some("/x/yt-dlp".into()),
                version: Some(ytdlp_ver.into()),
                source,
            },
            ffmpeg: ToolInfo {
                path: Some("/x/ffmpeg".into()),
                version: Some("9.1".into()),
                source: Source::System,
            },
            state: CoreState {
                latest_ytdlp: latest.map(Into::into),
                auto_check: true,
                ..Default::default()
            },
            broken_ffmpeg: Vec::new(),
        }
    }

    #[test]
    fn test_US02_update_shown_only_for_newer_managed_ytdlp() {
        assert_eq!(
            snap("2026.10.26", Some("2026.12.12"), Source::Managed).ytdlp_update(),
            Some("2026.12.12")
        );
        assert_eq!(
            snap("2026.12.12", Some("2026.12.12"), Source::Managed).ytdlp_update(),
            None
        );
        assert_eq!(
            snap("2026.10.26", None, Source::Managed).ytdlp_update(),
            None
        );
    }

    #[test]
    fn test_US01_ffmpeg_from_system_is_not_updated_by_app() {
        let mut s = snap("2026.12.12", None, Source::Managed);
        s.state.latest_ffmpeg_id = Some("1795207104_9.1".into());
        assert_eq!(s.ffmpeg_update(), None);
        s.ffmpeg.source = Source::Managed;
        s.state.ffmpeg_id = Some("1700000000_8.0".into());
        s.state.latest_ffmpeg_label = Some("9.1".into());
        assert_eq!(s.ffmpeg_update(), Some("9.1"));
    }

    #[test]
    fn test_US01_missing_lists_tools() {
        let mut s = snap("x", None, Source::Missing);
        s.ffmpeg = ToolInfo::missing();
        assert_eq!(s.missing(), vec!["yt-dlp", "ffmpeg"]);
    }

    #[test]
    fn test_US02_check_due_after_24h() {
        let s = CoreState {
            last_check: Some(1_000),
            ..Default::default()
        };
        assert!(!s.check_due(1_000 + CHECK_INTERVAL_SECS - 1));
        assert!(s.check_due(1_000 + CHECK_INTERVAL_SECS));
        assert!(CoreState::default().check_due(0));
    }

    #[test]
    fn test_US02_state_roundtrip_and_auto_check_default_on() {
        let d = std::env::temp_dir().join(format!("dv-test-state-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        assert!(CoreState::load(&d).auto_check);
        let s = CoreState {
            last_check: Some(5),
            latest_ytdlp: Some("2026.12.12".into()),
            auto_check: false,
            ..Default::default()
        };
        s.save(&d).unwrap();
        assert_eq!(CoreState::load(&d), s);
        fs::write(d.join(STATE_FILE), r#"{"last_check":7}"#).unwrap();
        assert!(CoreState::load(&d).auto_check);
    }

    #[test]
    fn test_US01_system_ffmpeg_found_in_search_dirs() {
        let d = std::env::temp_dir().join(format!("dv-test-path-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(exe("ffmpeg")), "").unwrap();
        let dirs = search_dirs(Some(d.clone().into_os_string()));
        assert_eq!(dirs[0], d);
        assert_eq!(find_in(&dirs, &exe("ffmpeg")), Some(d.join(exe("ffmpeg"))));
        assert_eq!(find_in(&[d], "nope"), None);
    }

    #[test]
    fn test_US01_system_ffmpeg_skips_broken_dir() {
        let base = std::env::temp_dir().join(format!("dv-test-broken-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let (bad, good, half) = (base.join("bad"), base.join("good"), base.join("half"));
        for d in [&bad, &good, &half] {
            fs::create_dir_all(d).unwrap();
            fs::write(d.join(exe("ffmpeg")), "").unwrap();
        }
        fs::write(bad.join(exe("ffprobe")), "").unwrap();
        fs::write(good.join(exe("ffprobe")), "").unwrap();
        // "half" thiếu ffprobe: bỏ qua, không tính là hỏng.
        let dirs = vec![half.clone(), bad.clone(), good.clone()];
        let works = |p: &Path| !p.starts_with(&bad);
        let (found, broken) = find_system_ffmpeg(&dirs, works);
        assert_eq!(found, Some(good.join(exe("ffmpeg"))));
        assert_eq!(
            broken,
            vec![bad.join(exe("ffmpeg")), bad.join(exe("ffprobe"))]
        );
        let (none, broken) = find_system_ffmpeg(&dirs[..2], works);
        assert_eq!(none, None);
        assert_eq!(broken.len(), 2);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn test_US01_search_dirs_skip_relative_and_world_writable() {
        let dirs = search_dirs(Some("::.:rel/bin".into()));
        assert!(dirs.iter().all(|d| d.is_absolute()), "{dirs:?}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let open = std::env::temp_dir().join(format!("dv-test-ww-{}", std::process::id()));
            fs::create_dir_all(&open).unwrap();
            fs::set_permissions(&open, fs::Permissions::from_mode(0o777)).unwrap();
            let dirs = search_dirs(Some(open.clone().into_os_string()));
            assert!(!dirs.contains(&open));
            fs::set_permissions(&open, fs::Permissions::from_mode(0o1777)).unwrap();
            assert!(search_dirs(Some(open.clone().into_os_string())).contains(&open));
            let _ = fs::remove_dir_all(&open);
        }
    }

    #[cfg(unix)]
    #[test]
    fn test_US01_run_with_timeout_kills_hanging_binary() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("dv-test-hang-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let hang = d.join("ffmpeg");
        fs::write(&hang, "#!/bin/sh\nif [ \"$1\" = -version ]; then echo 'ffmpeg version 9'; exit 0; fi\nsleep 30\n").unwrap();
        fs::set_permissions(&hang, fs::Permissions::from_mode(0o755)).unwrap();
        let t = std::time::Instant::now();
        assert_eq!(
            run_with_timeout(&hang, "-hang", std::time::Duration::from_millis(300)),
            None
        );
        assert!(t.elapsed() < std::time::Duration::from_secs(10));
        assert!(
            run_version(&hang, "-version")
                .unwrap()
                .starts_with("ffmpeg version 9")
        );
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    #[ignore = "đọc ffmpeg thật trên máy"]
    fn test_US01_live_detected_system_ffmpeg_runs() {
        let d = std::env::temp_dir().join(format!("dv-live-detect-{}", std::process::id()));
        let s = detect(&d);
        eprintln!(
            "ffmpeg = {:?}, bỏ qua = {:?}",
            s.ffmpeg.path, s.broken_ffmpeg
        );
        if let Some(p) = &s.ffmpeg.path {
            assert!(run_version(p, "-version").is_some(), "{p:?} không chạy");
            assert!(s.ffmpeg.version.is_some());
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn test_US01_search_dirs_prefer_macports() {
        let dirs = search_dirs(None);
        assert_eq!(dirs[0], PathBuf::from("/opt/local/bin"));
    }

    #[test]
    fn test_US01_detect_empty_data_dir_reports_missing_ytdlp() {
        let d = std::env::temp_dir().join(format!("dv-test-detect-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let s = detect(&d);
        assert_eq!(s.ytdlp.source, Source::Missing);
        assert!(s.missing().contains(&"yt-dlp"));
    }

    /// Gọi mạng thật: `cargo test -- --ignored test_US01_live`.
    #[test]
    #[ignore]
    fn test_US01_live_install_and_detect() {
        let d = std::env::temp_dir().join(format!("dv-test-live-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        check(&d, true).unwrap();
        let msg = install_all(&d, &|_| {}).unwrap().unwrap();
        assert!(msg.starts_with("Đã cài"), "{msg}");
        let s = detect(&d);
        assert_eq!(s.ytdlp.source, Source::Managed);
        assert_eq!(s.ytdlp.version, s.state.latest_ytdlp);
        assert!(s.ffmpeg.version.is_some());
        assert_eq!(s.ytdlp_update(), None);
        assert_eq!(
            install_all(&d, &|_| {}).unwrap().as_deref(),
            Some("Core đã là bản mới nhất")
        );
        let _ = fs::remove_dir_all(&d);
    }

    /// Gọi mạng thật: tải ffmpeg + ffprobe của nền tảng hiện tại, kiểm SHA256, chạy `-version`.
    #[test]
    #[ignore]
    fn test_US01_live_ffmpeg_package() {
        let d = std::env::temp_dir().join(format!("dv-test-ff-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let client = sources::client().unwrap();
        let pkg = install_ffmpeg(&client, sources::current_platform(), &d, &|_| {}).unwrap();
        for name in ["ffmpeg", "ffprobe"] {
            let out = run_version(&d.join(exe(name)), "-version").expect(name);
            assert!(out.contains("version"), "{out}");
        }
        assert!(!pkg.label.is_empty());
        let _ = fs::remove_dir_all(&d);
    }
}
