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
        // Yêu cầu từ tab Tải: thêm với tùy chọn mặc định đã lưu.
        let added = self.download.outbox.len();
        for r in self.download.outbox.drain(..) {
            self.queue
                .add(r.url, r.title, rc.settings.output, r.referer);
        }
        if added > 0 {
            self.tab = Tab::Queue;
        }
        self.queue.poll(&ctx, &rc);
        // Mục mới có thể vừa bắt đầu: báo lại cho Core trước khi vẽ nút Cập nhật (AC-02.3).
        self.core.set_downloading(self.queue.downloading());
        egui::Panel::top("tabs").show(ui, |ui| {
            ui.horizontal(|ui| {
                for tab in Tab::ALL {
                    ui.selectable_value(&mut self.tab, tab, tab.label());
                }
            });
            self.core.banner(ui);
        });
        egui::CentralPanel::default().show(ui, |ui| match self.tab {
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
