//! Cài đặt mặc định của người dùng (F-02), lưu ở `<data>/settings.json` (AC-03.5).

use crate::options::{self, OutputOptions};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const SETTINGS_FILE: &str = "settings.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub output_dir: PathBuf,
    pub filename_template: String,
    pub output: OutputOptions,
    pub extra_args: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            output_dir: crate::paths::default_output_dir(),
            filename_template: options::DEFAULT_TEMPLATE.to_string(),
            output: OutputOptions::default(),
            extra_args: String::new(),
        }
    }
}

impl Settings {
    /// Đọc cài đặt; thiếu file hoặc lỗi định dạng thì dùng mặc định và trả kèm thông báo.
    pub fn load(data: &Path) -> (Self, Option<String>) {
        let path = data.join(SETTINGS_FILE);
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Self::default(), None),
            Err(e) => {
                return (
                    Self::default(),
                    Some(format!("Không đọc được cài đặt: {e}")),
                );
            }
        };
        match serde_json::from_str::<Self>(&text) {
            Ok(mut s) => {
                // File bị sửa tay thành giá trị không hợp lệ: trở về mặc định cho phần đó.
                if !s.output_dir.is_absolute() {
                    s.output_dir = crate::paths::default_output_dir();
                }
                let mut note = None;
                if let Err(e) = s.validate() {
                    note = Some(format!(
                        "Cài đặt đã lưu không hợp lệ ({e}); dùng giá trị mặc định cho mục đó."
                    ));
                    if options::validate_template(&s.filename_template).is_err() {
                        s.filename_template = options::DEFAULT_TEMPLATE.to_string();
                    }
                    if options::parse_extra_args(&s.extra_args).is_err() {
                        s.extra_args.clear();
                    }
                    if !options::AUDIO_BITRATES.contains(&s.output.audio_kbps)
                        || !options::VIDEO_HEIGHTS.contains(&s.output.max_height)
                    {
                        s.output = OutputOptions::default();
                    }
                }
                (s, note)
            }
            Err(e) => (
                Self::default(),
                Some(format!("File cài đặt hỏng, dùng mặc định: {e}")),
            ),
        }
    }

    /// Kiểm toàn bộ trước khi lưu (AC-04.3: mẫu sai thì không cho lưu).
    pub fn validate(&self) -> Result<(), String> {
        if !self.output_dir.is_absolute() {
            return Err("Thư mục đầu ra phải là đường dẫn đầy đủ.".into());
        }
        options::validate_template(&self.filename_template)?;
        options::parse_extra_args(&self.extra_args)?;
        if !options::AUDIO_BITRATES.contains(&self.output.audio_kbps) {
            return Err(format!(
                "Bitrate {} kbps không hỗ trợ.",
                self.output.audio_kbps
            ));
        }
        if !options::VIDEO_HEIGHTS.contains(&self.output.max_height) {
            return Err("Chất lượng video không hỗ trợ.".into());
        }
        Ok(())
    }

    /// Ghi ra file tạm rồi đổi tên, để file cũ không bị hỏng khi ghi lỗi giữa chừng.
    pub fn save(&self, data: &Path) -> Result<(), String> {
        self.validate()?;
        std::fs::create_dir_all(data)
            .map_err(|e| format!("Không tạo được thư mục dữ liệu: {e}"))?;
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = data.join(format!("{SETTINGS_FILE}.tmp"));
        std::fs::write(&tmp, json).map_err(|e| format!("Không ghi được cài đặt: {e}"))?;
        std::fs::rename(&tmp, data.join(SETTINGS_FILE)).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("Không ghi được cài đặt: {e}")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::{Container, OutputKind};

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dv-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn test_US03_settings_roundtrip() {
        let d = tmp("roundtrip");
        let s = Settings {
            output_dir: std::env::temp_dir().join("dv-out"),
            filename_template: "%(id)s.%(ext)s".into(),
            output: OutputOptions {
                kind: OutputKind::Both,
                max_height: Some(720),
                container: Container::Mkv,
                audio_kbps: 320,
            },
            extra_args: "-N 4".into(),
        };
        s.save(&d).unwrap();
        let (back, note) = Settings::load(&d);
        assert_eq!(back, s);
        assert!(note.is_none());
        assert!(!d.join("settings.json.tmp").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn test_US03_missing_file_gives_defaults() {
        let (s, note) = Settings::load(&tmp("missing"));
        assert_eq!(s.filename_template, options::DEFAULT_TEMPLATE);
        assert_eq!(s.output, OutputOptions::default());
        assert!(note.is_none());
    }

    #[test]
    fn test_US03_corrupt_file_gives_defaults_with_note() {
        let d = tmp("corrupt");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(SETTINGS_FILE), "{not json").unwrap();
        let (s, note) = Settings::load(&d);
        assert_eq!(s.filename_template, options::DEFAULT_TEMPLATE);
        assert!(note.is_some());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn test_US04_save_rejects_invalid_template() {
        let d = tmp("invalid");
        let s = Settings {
            filename_template: "/abs/%(id)s.%(ext)s".into(),
            ..Settings::default()
        };
        assert!(s.save(&d).is_err());
        assert!(!d.join(SETTINGS_FILE).exists());
    }

    #[test]
    fn test_US04_hand_edited_unsafe_values_are_reset_on_load() {
        let d = tmp("handedit");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join(SETTINGS_FILE),
            r#"{"filename_template":"../x.%(ext)s","extra_args":"--exec evil","output_dir":"relative/dir","output":{"audio_kbps":7}}"#,
        )
        .unwrap();
        let (s, note) = Settings::load(&d);
        assert_eq!(s.filename_template, options::DEFAULT_TEMPLATE);
        assert!(s.extra_args.is_empty());
        assert_eq!(s.output.audio_kbps, 192);
        assert!(s.validate().is_ok());
        assert!(s.output_dir.is_absolute());
        assert!(note.is_some());
        let _ = std::fs::remove_dir_all(&d);
    }
}
