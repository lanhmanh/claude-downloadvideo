//! Các tab giao diện.

pub mod core;
pub mod download;
pub mod queue;
pub mod settings;

pub fn placeholder(ui: &mut egui::Ui, title: &str) {
    ui.heading(title);
    ui.label("Đang phát triển.");
}
