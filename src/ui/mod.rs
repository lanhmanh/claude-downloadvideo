//! Các tab giao diện.

pub mod core;
pub mod settings;

pub fn placeholder(ui: &mut egui::Ui, title: &str) {
    ui.heading(title);
    ui.label("Đang phát triển.");
}
