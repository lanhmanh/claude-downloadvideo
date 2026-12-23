//! Trạng thái app và khung tab. Mỗi tab nằm trong `src/ui/`.

use crate::ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Download,
    Queue,
    Core,
    Settings,
    Help,
}

impl Tab {
    pub const ALL: [Tab; 5] = [
        Tab::Download,
        Tab::Queue,
        Tab::Core,
        Tab::Settings,
        Tab::Help,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Download => "Tải",
            Tab::Queue => "Hàng đợi",
            Tab::Core => "Core",
            Tab::Settings => "Cài đặt",
            Tab::Help => "Help",
        }
    }
}

pub struct DvApp {
    pub tab: Tab,
    core: ui::core::CoreUi,
    settings: ui::settings::SettingsUi,
    download: ui::download::DownloadUi,
    queue: ui::queue::QueueUi,
    help: ui::help::HelpUi,
}

impl DvApp {
    pub fn new() -> Self {
        let data = crate::paths::data_dir();
        Self {
            tab: Tab::default(),
            core: ui::core::CoreUi::new(data.clone()),
            settings: ui::settings::SettingsUi::new(data.clone()),
            download: ui::download::DownloadUi::new(),
            queue: ui::queue::QueueUi::new(data),
            help: ui::help::HelpUi::new(),
        }
    }

    fn ytdlp(&self) -> Option<std::path::PathBuf> {
        self.core
            .snapshot
            .as_ref()
            .and_then(|s| s.ytdlp.path.clone())
    }
}

impl eframe::App for DvApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.core.poll(&ctx, self.queue.downloading());
        let settings = self.settings.saved().clone();
        let rc = ui::queue::RunCtx {
            ytdlp: self.ytdlp(),
            ffmpeg: self
                .core
                .snapshot
                .as_ref()
                .and_then(|s| s.ffmpeg.path.clone()),
            settings: &settings,
            core_blocked: self.core.blocks_downloads(),
        };
        // Yêu cầu từ tab Tải: định dạng đã chọn, không chọn thì theo Cài đặt.
        let added = self.download.outbox.len();
        for r in self.download.outbox.drain(..) {
            let opts = ui::download::resolve_options(r.options, rc.settings.output);
            self.queue.add(r.url, r.title, opts, r.referer);
        }
        if added > 0 {
            self.tab = Tab::Queue;
        }
        self.queue.poll(&ctx, &rc);
        // Mục mới có thể vừa bắt đầu: báo lại cho Core trước khi vẽ nút Cập nhật (AC-02.3).
        self.core.set_downloading(self.queue.downloading());
        egui::Panel::top("tabs").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().button_padding = egui::vec2(14.0, 6.0);
                for tab in Tab::ALL {
                    ui.selectable_value(
                        &mut self.tab,
                        tab,
                        egui::RichText::new(tab.label()).size(15.0),
                    );
                }
            });
            self.core.banner(ui);
            ui.add_space(4.0);
        });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.global_style())
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ui, |ui| match self.tab {
                Tab::Download => self.download.show(ui, rc.ytdlp.clone(), rc.settings),
                Tab::Queue => self.queue.show(ui, &rc),
                Tab::Core => self.core.show(ui),
                Tab::Settings => self.settings.show(ui),
                Tab::Help => self.help.show(ui),
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scaffold_tabs_have_unique_labels() {
        let mut labels: Vec<_> = Tab::ALL.iter().map(|t| t.label()).collect();
        labels.sort();
        labels.dedup();
        assert_eq!(labels.len(), Tab::ALL.len());
    }
}
