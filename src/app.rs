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
}

impl DvApp {
    pub fn new() -> Self {
        let data = crate::paths::data_dir();
        Self {
            tab: Tab::default(),
            core: ui::core::CoreUi::new(data.clone()),
            settings: ui::settings::SettingsUi::new(data),
            download: ui::download::DownloadUi::new(),
        }
    }
}

impl eframe::App for DvApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.core.poll(ui.ctx());
        egui::Panel::top("tabs").show(ui, |ui| {
            ui.horizontal(|ui| {
                for tab in Tab::ALL {
                    ui.selectable_value(&mut self.tab, tab, tab.label());
                }
            });
            self.core.banner(ui);
        });
        egui::CentralPanel::default().show(ui, |ui| match self.tab {
            Tab::Download => {
                let ytdlp = self
                    .core
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.ytdlp.path.clone());
                self.download.show(ui, ytdlp, self.settings.saved());
            }
            Tab::Queue => ui::placeholder(ui, "Hàng đợi tải (F-04)"),
            Tab::Core => self.core.show(ui),
            Tab::Settings => self.settings.show(ui),
            Tab::Help => ui::placeholder(ui, "Hướng dẫn sử dụng (F-05)"),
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
