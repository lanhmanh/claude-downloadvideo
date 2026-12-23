//! DownloadVideo — app desktop tải video/audio, dùng yt-dlp và ffmpeg làm core.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Tên test giữ dạng test_US0x_* để truy vết user story (L2).
#![cfg_attr(test, allow(non_snake_case))]

mod analyze;
mod app;
mod core_mgr;
mod fonts;
mod help;
mod options;
mod paths;
mod process;
mod queue;
mod settings;
mod ui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("DownloadVideo")
            .with_inner_size([960.0, 680.0])
            .with_min_inner_size([720.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "DownloadVideo",
        options,
        Box::new(|cc| {
            fonts::install_fallback_fonts(&cc.egui_ctx);
            ui::layout::apply_style(&cc.egui_ctx);
            Ok(Box::new(app::DvApp::new()))
        }),
    )
}

#[cfg(test)]
mod tests {
    /// eframe tắt default-features: thiếu `clipboard` thì không dán được link (lỗi 2026-12-23),
    /// thiếu `links` thì không mở được link.
    #[test]
    fn test_scaffold_eframe_keeps_clipboard_and_links() {
        let manifest = include_str!("../Cargo.toml");
        let line = manifest
            .lines()
            .find(|l| l.starts_with("eframe"))
            .expect("eframe trong Cargo.toml");
        for f in ["\"clipboard\"", "\"links\""] {
            assert!(line.contains(f), "eframe thiếu feature {f}");
        }
    }
}
