//! Thư mục dữ liệu của app và thư mục đầu ra mặc định.

use std::path::{Path, PathBuf};

/// Biến môi trường ghi đè thư mục dữ liệu (test, bản portable).
#[allow(dead_code)] // dùng từ F-01
pub const ENV_DATA_DIR: &str = "DV_DATA_DIR";

/// Thư mục dữ liệu: `DV_DATA_DIR` nếu có, không thì thư mục chuẩn của hệ điều hành.
#[allow(dead_code)] // dùng từ F-01
pub fn data_dir() -> PathBuf {
    data_dir_from(std::env::var_os(ENV_DATA_DIR).map(PathBuf::from))
}

#[allow(dead_code)]
fn data_dir_from(override_dir: Option<PathBuf>) -> PathBuf {
    if let Some(dir) = override_dir.filter(|d| !d.as_os_str().is_empty()) {
        return dir;
    }
    directories::ProjectDirs::from("", "", "DownloadVideo")
        .map(|p| p.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from(".downloadvideo"))
}

/// Thư mục chứa binary core (yt-dlp, ffmpeg).
#[allow(dead_code)] // dùng từ F-01
pub fn bin_dir(data: &Path) -> PathBuf {
    data.join("bin")
}

/// Thư mục đầu ra mặc định: `~/Downloads`; không có thì thư mục home (SPEC §6 #1).
#[allow(dead_code)] // dùng từ F-02
pub fn default_output_dir() -> PathBuf {
    let user = directories::UserDirs::new();
    let downloads = user
        .as_ref()
        .and_then(|u| u.download_dir().map(Path::to_path_buf));
    let home = user.as_ref().map(|u| u.home_dir().to_path_buf());
    pick_output_dir(downloads, home)
}

fn pick_output_dir(downloads: Option<PathBuf>, home: Option<PathBuf>) -> PathBuf {
    downloads
        .filter(|d| d.is_dir())
        .or(home)
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scaffold_data_dir_override_wins() {
        let d = data_dir_from(Some(PathBuf::from("/tmp/dv-test")));
        assert_eq!(d, PathBuf::from("/tmp/dv-test"));
    }

    #[test]
    fn test_scaffold_empty_override_ignored() {
        let d = data_dir_from(Some(PathBuf::new()));
        assert_ne!(d, PathBuf::new());
    }

    #[test]
    fn test_US03_default_output_falls_back_to_home() {
        let missing = PathBuf::from("/definitely/not/here/Downloads");
        let home = PathBuf::from("/home-x");
        assert_eq!(pick_output_dir(Some(missing), Some(home.clone())), home);
    }

    #[test]
    fn test_US03_default_output_prefers_downloads() {
        let tmp = std::env::temp_dir();
        assert_eq!(
            pick_output_dir(Some(tmp.clone()), Some(PathBuf::from("/h"))),
            tmp
        );
    }
}
