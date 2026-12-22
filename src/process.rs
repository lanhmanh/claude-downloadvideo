//! Chạy tiến trình con an toàn: không qua shell, ẩn cửa sổ console trên Windows,
//! dừng được cả cây tiến trình (yt-dlp gọi ffmpeg).

use std::ffi::OsStr;
use std::path::Path;
use std::process::{Child, Command};

/// Tạo `Command` cho một binary với tham số dạng mảng. Không bao giờ dùng `sh -c` / `cmd /C`.
pub fn command<I, S>(program: &Path, args: I) -> Command
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Dừng tiến trình và các tiến trình con của nó.
#[allow(dead_code)] // dùng từ F-04
pub fn kill_tree(child: &mut Child) {
    #[cfg(windows)]
    {
        let pid = child.id().to_string();
        let _ = command(Path::new("taskkill"), ["/T", "/F", "/PID", pid.as_str()]).status();
    }
    #[cfg(unix)]
    {
        // Dừng các tiến trình con trực tiếp (ffmpeg) trước, rồi tới yt-dlp.
        let pid = child.id().to_string();
        let _ = Command::new("pkill")
            .args(["-TERM", "-P", pid.as_str()])
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Mở thư mục hoặc file bằng ứng dụng mặc định của hệ điều hành.
pub fn open_path(path: &Path) {
    #[cfg(target_os = "macos")]
    let _ = command(Path::new("open"), [path]).spawn();
    #[cfg(windows)]
    let _ = command(Path::new("explorer"), [path]).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = command(Path::new("xdg-open"), [path]).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scaffold_command_keeps_args_separate() {
        let cmd = command(Path::new("yt-dlp"), ["--print", "a b; rm -rf /"]);
        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args, ["--print", "a b; rm -rf /"]);
    }
}
