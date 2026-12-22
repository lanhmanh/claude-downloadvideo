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

#[derive(Default)]
pub struct DvApp {
    pub tab: Tab,
}

impl DvApp {
    pub fn new() -> Self {
        Self::default()
    }
}

impl eframe::App for DvApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("tabs").show(ui, |ui| {
            ui.horizontal(|ui| {
                for tab in Tab::ALL {
                    ui.selectable_value(&mut self.tab, tab, tab.label());
                }
            });
        });
        egui::CentralPanel::default().show(ui, |ui| match self.tab {
            Tab::Download => ui::placeholder(ui, "Phân tích link và tải (F-03)"),
            Tab::Queue => ui::placeholder(ui, "Hàng đợi tải (F-04)"),
            Tab::Core => ui::placeholder(ui, "Quản lý yt-dlp và ffmpeg (F-01)"),
            Tab::Settings => ui::placeholder(ui, "Tùy chọn đầu ra (F-02)"),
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
