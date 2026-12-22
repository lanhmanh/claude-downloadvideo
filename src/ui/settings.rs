//! Tab Cài đặt: tùy chọn đầu ra mặc định (F-02).

use crate::options::{self, AUDIO_BITRATES, Container, OutputKind, VIDEO_HEIGHTS};
use crate::settings::Settings;
use std::path::PathBuf;

const RED: egui::Color32 = egui::Color32::from_rgb(190, 40, 40);
const GREEN: egui::Color32 = egui::Color32::from_rgb(40, 140, 60);
const AMBER: egui::Color32 = egui::Color32::from_rgb(170, 110, 0);

pub struct SettingsUi {
    data_dir: PathBuf,
    saved: Settings,
    draft: Settings,
    dir_text: String,
    message: Option<Result<String, String>>,
}

impl SettingsUi {
    pub fn new(data_dir: PathBuf) -> Self {
        let (saved, note) = Settings::load(&data_dir);
        Self {
            data_dir,
            dir_text: saved.output_dir.to_string_lossy().into_owned(),
            draft: saved.clone(),
            saved,
            message: note.map(Err),
        }
    }

    /// Cài đặt đã lưu, dùng làm mặc định khi tải (F-03, F-04).
    #[allow(dead_code)] // dùng từ F-03
    pub fn saved(&self) -> &Settings {
        &self.saved
    }

    fn set_draft(&mut self, s: Settings) {
        self.dir_text = s.output_dir.to_string_lossy().into_owned();
        self.draft = s;
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Tùy chọn đầu ra mặc định");
            ui.label("Áp dụng cho các lần tải mới. Mỗi mục trong hàng đợi có thể đổi riêng.");
            ui.add_space(8.0);
            self.folder_row(ui);
            ui.add_space(8.0);
            self.output_rows(ui);
            ui.add_space(8.0);
            self.template_rows(ui);
            ui.add_space(8.0);
            self.extra_args_row(ui);
            ui.add_space(12.0);
            self.actions(ui);
        });
    }

    fn folder_row(&mut self, ui: &mut egui::Ui) {
        ui.strong("Thư mục lưu");
        ui.horizontal(|ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut self.dir_text).desired_width(420.0));
            if r.changed() {
                self.draft.output_dir = PathBuf::from(self.dir_text.trim());
            }
            if ui.button("Chọn…").clicked()
                && let Some(dir) = rfd::FileDialog::new()
                    .set_directory(&self.draft.output_dir)
                    .pick_folder()
            {
                self.dir_text = dir.to_string_lossy().into_owned();
                self.draft.output_dir = dir;
            }
            let exists = self.draft.output_dir.is_dir();
            if ui.add_enabled(exists, egui::Button::new("Mở")).clicked() {
                crate::process::open_path(&self.draft.output_dir);
            }
            if ui.button("Mặc định").clicked() {
                let d = crate::paths::default_output_dir();
                self.dir_text = d.to_string_lossy().into_owned();
                self.draft.output_dir = d;
            }
        });
        if self.draft.output_dir.is_absolute() && !self.draft.output_dir.is_dir() {
            ui.colored_label(AMBER, "Thư mục chưa có; yt-dlp sẽ tạo khi tải.");
        }
    }

    fn output_rows(&mut self, ui: &mut egui::Ui) {
        let o = &mut self.draft.output;
        egui::Grid::new("output_grid")
            .num_columns(2)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                ui.strong("Kiểu đầu ra");
                ui.horizontal(|ui| {
                    for k in OutputKind::ALL {
                        ui.radio_value(&mut o.kind, k, k.label());
                    }
                });
                ui.end_row();

                let video = o.kind != OutputKind::Audio;
                ui.add_enabled(video, egui::Label::new("Chất lượng video"));
                ui.add_enabled_ui(video, |ui| {
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("video_height")
                            .selected_text(options::height_label(o.max_height))
                            .show_ui(ui, |ui| {
                                for h in VIDEO_HEIGHTS {
                                    ui.selectable_value(
                                        &mut o.max_height,
                                        h,
                                        options::height_label(h),
                                    );
                                }
                            });
                        for c in Container::ALL {
                            ui.radio_value(&mut o.container, c, c.ext());
                        }
                    });
                });
                ui.end_row();

                let audio = o.kind != OutputKind::Video;
                ui.add_enabled(audio, egui::Label::new("Bitrate MP3"));
                ui.add_enabled_ui(audio, |ui| {
                    egui::ComboBox::from_id_salt("audio_kbps")
                        .selected_text(format!("{} kbps", o.audio_kbps))
                        .show_ui(ui, |ui| {
                            for b in AUDIO_BITRATES {
                                ui.selectable_value(&mut o.audio_kbps, b, format!("{b} kbps"));
                            }
                        });
                });
                ui.end_row();
            });
        if o.kind == OutputKind::Both {
            ui.weak("Cả hai: tải video trước, rồi tải riêng phần tiếng để ra file mp3 cùng tên.");
        }
    }

    fn template_rows(&mut self, ui: &mut egui::Ui) {
        ui.strong("Mẫu tên file");
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.draft.filename_template)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(420.0),
            );
            egui::ComboBox::from_id_salt("template_preset")
                .selected_text("Mẫu có sẵn")
                .show_ui(ui, |ui| {
                    for (label, t) in options::TEMPLATE_PRESETS {
                        if ui
                            .selectable_label(self.draft.filename_template == t, label)
                            .clicked()
                        {
                            self.draft.filename_template = t.to_string();
                        }
                    }
                });
        });
        match options::validate_template(&self.draft.filename_template) {
            Err(e) => {
                ui.colored_label(RED, e);
            }
            Ok(()) => {
                if let Some(w) = options::template_warning(&self.draft.filename_template) {
                    ui.colored_label(AMBER, w);
                }
                let preview =
                    options::preview_name(&self.draft.filename_template, &self.draft.output);
                ui.horizontal_wrapped(|ui| {
                    ui.label("Xem trước:");
                    ui.monospace(preview);
                });
            }
        }
        ui.collapsing("Token hay dùng", |ui| {
            egui::Grid::new("tokens").num_columns(2).striped(true).show(ui, |ui| {
                for (token, meaning) in options::TEMPLATE_TOKENS {
                    ui.monospace(token);
                    ui.label(meaning);
                    ui.end_row();
                }
            });
            ui.weak(".120B cắt theo byte, giữ tên file dưới giới hạn 255 byte của hệ điều hành. Dùng / để tạo thư mục con.");
        });
    }

    fn extra_args_row(&mut self, ui: &mut egui::Ui) {
        ui.strong("Tham số yt-dlp thêm (nâng cao)");
        ui.add(
            egui::TextEdit::singleline(&mut self.draft.extra_args)
                .font(egui::TextStyle::Monospace)
                .hint_text("ví dụ: --cookies-from-browser chrome")
                .desired_width(560.0),
        );
        let extra = match options::parse_extra_args(&self.draft.extra_args) {
            Ok(v) => v,
            Err(e) => {
                ui.colored_label(RED, e);
                return;
            }
        };
        if options::validate_template(&self.draft.filename_template).is_err() {
            return;
        }
        ui.collapsing("Tham số yt-dlp sẽ dùng", |ui| {
            let base = options::output_args(
                &self.draft.output_dir,
                &self.draft.filename_template,
                &extra,
            );
            for (i, run) in self.draft.output.format_runs().iter().enumerate() {
                let line = command_preview(&base, run);
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Lần {}:", i + 1));
                    ui.monospace(line);
                });
            }
            ui.weak("Khi tải, app thêm đường dẫn ffmpeg, tham số hiện tiến độ và -- URL.");
        });
    }

    fn actions(&mut self, ui: &mut egui::Ui) {
        let dirty = self.draft != self.saved;
        let valid = self.draft.validate();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(dirty && valid.is_ok(), egui::Button::new("Lưu"))
                .clicked()
            {
                self.message = Some(match self.draft.save(&self.data_dir) {
                    Ok(()) => {
                        self.saved = self.draft.clone();
                        Ok("Đã lưu cài đặt.".into())
                    }
                    Err(e) => Err(e),
                });
            }
            if ui
                .add_enabled(dirty, egui::Button::new("Hoàn tác"))
                .clicked()
            {
                self.set_draft(self.saved.clone());
                self.message = None;
            }
            if ui.button("Khôi phục mặc định").clicked() {
                self.set_draft(Settings::default());
                self.message = Some(Ok("Đã điền giá trị mặc định, bấm Lưu để áp dụng.".into()));
            }
            if dirty {
                ui.colored_label(AMBER, "Có thay đổi chưa lưu");
            }
        });
        if dirty && let Err(e) = valid {
            ui.colored_label(RED, format!("Chưa lưu được: {e}"));
        }
        match &self.message {
            Some(Ok(m)) => {
                ui.colored_label(GREEN, m);
            }
            Some(Err(e)) => {
                ui.colored_label(RED, e);
            }
            None => {}
        }
    }
}

/// Dòng lệnh để hiển thị: tham số có khoảng trắng hoặc ký tự đặc biệt được đặt trong nháy.
fn command_preview(base: &[String], run: &[String]) -> String {
    std::iter::once("yt-dlp".to_string())
        .chain(run.iter().chain(base).map(|a| {
            if a.is_empty()
                || a.contains(|c: char| c.is_whitespace() || "*[]<>\"'%()|&;$".contains(c))
            {
                format!("\"{}\"", a.replace('"', "\\\""))
            } else {
                a.clone()
            }
        }))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_US03_command_preview_quotes_special_args() {
        let base = vec!["-P".to_string(), "/a b".to_string()];
        let run = vec!["-f".to_string(), "bv*+ba/b".to_string()];
        assert_eq!(
            command_preview(&base, &run),
            r#"yt-dlp -f "bv*+ba/b" -P "/a b""#
        );
    }
}
