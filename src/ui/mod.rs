//! Các tab giao diện.

pub mod core;

pub fn placeholder(ui: &mut egui::Ui, title: &str) {
    ui.heading(title);
    ui.label("Đang phát triển.");
}
