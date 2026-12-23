//! Tab Help (F-05): hiển thị phần hướng dẫn sử dụng của README.

use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

pub struct HelpUi {
    cache: CommonMarkCache,
    text: String,
}

impl HelpUi {
    pub fn new() -> Self {
        Self {
            cache: CommonMarkCache::default(),
            text: crate::help::help_markdown(crate::help::README),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Hướng dẫn sử dụng");
            ui.weak(concat!("DownloadVideo ", env!("CARGO_PKG_VERSION")));
        });
        ui.add_space(crate::ui::layout::SECTION_GAP);
        egui::ScrollArea::vertical().show(ui, |ui| {
            CommonMarkViewer::new().show(ui, &mut self.cache, &self.text);
        });
    }
}
