//! Tab Core và banner cảnh báo core (F-01).

use crate::core_mgr::{self, Event, Job, Snapshot, Source, ToolInfo};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

pub struct CoreUi {
    data_dir: PathBuf,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    pub snapshot: Option<Snapshot>,
    busy: bool,
    progress: Option<(String, u64, Option<u64>)>,
    message: Option<Result<String, String>>,
    started: bool,
    /// Hàng đợi đang tải (app đặt mỗi frame).
    downloading: bool,
    /// AC-02.3: người dùng bấm cập nhật khi đang tải → chờ mục hiện tại xong.
    pending_install: bool,
}

impl CoreUi {
    pub fn new(data_dir: PathBuf) -> Self {
        let (tx, rx) = channel();
        Self {
            data_dir,
            tx,
            rx,
            snapshot: None,
            busy: false,
            progress: None,
            message: None,
            started: false,
            downloading: false,
            pending_install: false,
        }
    }

    fn run(&mut self, ctx: &egui::Context, job: Job) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.message = None;
        let ctx = ctx.clone();
        core_mgr::spawn(job, self.data_dir.clone(), self.tx.clone(), move || {
            ctx.request_repaint()
        });
    }

    /// Bấm Tải core / Cập nhật: đang tải video thì hoãn tới khi mục hiện tại xong (AC-02.3).
    /// Trả true nếu được cài ngay.
    fn request_install(&mut self) -> bool {
        if self.downloading {
            self.pending_install = true;
            self.message = Some(Ok(
                "Đang tải video: sẽ cập nhật core khi mục hiện tại xong.".into(),
            ));
            false
        } else {
            true
        }
    }

    pub fn set_downloading(&mut self, downloading: bool) {
        self.downloading = downloading;
    }

    /// Hàng đợi không bắt đầu mục mới khi core đang kiểm, đang cài hoặc chờ cài.
    pub fn blocks_downloads(&self) -> bool {
        self.busy || self.pending_install
    }

    /// Gọi mỗi frame: lần đầu dò core (và kiểm bản mới nếu đến hạn), rồi nhận sự kiện.
    /// `downloading`: hàng đợi đang chạy một mục.
    pub fn poll(&mut self, ctx: &egui::Context, downloading: bool) {
        self.downloading = downloading;
        if !self.started {
            self.started = true;
            self.run(ctx, Job::Check { force: false });
        }
        if self.pending_install && !downloading && !self.busy {
            self.pending_install = false;
            self.run(ctx, Job::Install);
        }
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Snapshot(s) => {
                    self.snapshot = Some(s);
                    self.busy = false;
                    self.progress = None;
                }
                Event::Progress { label, done, total } => {
                    self.progress = Some((label, done, total))
                }
                Event::Error(e) => self.message = Some(Err(e)),
                Event::Done(m) => self.message = Some(Ok(m)),
            }
        }
    }

    /// Banner đỏ khi thiếu core, vàng khi có bản mới (AC-01.1, AC-02.1).
    pub fn banner(&mut self, ui: &mut egui::Ui) {
        let Some(s) = &self.snapshot else { return };
        let missing = s.missing();
        let updates: Vec<String> = [
            s.ytdlp_update().map(|v| format!("yt-dlp {v}")),
            s.ffmpeg_update().map(|v| format!("ffmpeg {v}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        let (text, color, button) = if !missing.is_empty() {
            (
                format!(
                    "Thiếu core: {}. App chưa tải được video.",
                    missing.join(", ")
                ),
                egui::Color32::from_rgb(190, 40, 40),
                "Tải core",
            )
        } else if !updates.is_empty() {
            (
                format!("Có bản mới: {}.", updates.join(", ")),
                egui::Color32::from_rgb(180, 130, 0),
                "Cập nhật",
            )
        } else {
            return;
        };
        let mut clicked = false;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.colored_label(color, egui::RichText::new(text).strong());
            clicked = ui
                .add_enabled(
                    !self.busy && !self.pending_install,
                    egui::Button::new(button),
                )
                .clicked();
        });
        if clicked {
            let ctx = ui.ctx().clone();
            if self.request_install() {
                self.run(&ctx, Job::Install);
            }
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        use crate::ui::layout;
        layout::title(ui, "Core: yt-dlp và ffmpeg");
        ui.weak("App tự tải bản chính thức, kiểm SHA256 trước khi cài. ffmpeg có sẵn trên máy (Homebrew, MacPorts, PATH) thì dùng luôn.");
        ui.add_space(layout::SECTION_GAP);
        layout::section(ui, "Trạng thái", |ui| self.status(ui));
        layout::section(ui, "Thao tác", |ui| self.actions(ui));
    }

    fn status(&self, ui: &mut egui::Ui) {
        if let Some(s) = &self.snapshot {
            egui::Grid::new("core_grid")
                .striped(true)
                .num_columns(5)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    for h in ["Công cụ", "Phiên bản", "Nguồn", "Bản mới nhất", "Đường dẫn"]
                    {
                        ui.strong(h);
                    }
                    ui.end_row();
                    tool_row(ui, "yt-dlp", &s.ytdlp, s.state.latest_ytdlp.as_deref());
                    tool_row(
                        ui,
                        "ffmpeg",
                        &s.ffmpeg,
                        s.state.latest_ffmpeg_label.as_deref(),
                    );
                });
            ui.add_space(4.0);
            let last = s.state.last_check.map_or("chưa".to_string(), |t| {
                format!("{} giờ trước", (now_secs().saturating_sub(t)) / 3600)
            });
            ui.weak(format!("Lần kiểm bản mới gần nhất: {last}"));
            if !s.broken_ffmpeg.is_empty() {
                let list: Vec<String> = s
                    .broken_ffmpeg
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect();
                ui.colored_label(
                    egui::Color32::from_rgb(170, 110, 0),
                    format!(
                        "Bỏ qua ffmpeg hệ thống không chạy được: {}. Thường do trình quản lý gói gỡ mất thư viện; cài lại gói đó, hoặc bấm Tải core để dùng bản của app.",
                        list.join(", ")
                    ),
                );
            }
        } else {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Đang dò core…");
            });
        }
    }

    fn actions(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            let needs = self.snapshot.as_ref().is_none_or(|s| {
                !s.missing().is_empty() || s.ytdlp_update().is_some() || s.ffmpeg_update().is_some()
            });
            let label = if self
                .snapshot
                .as_ref()
                .is_some_and(|s| !s.missing().is_empty())
            {
                "Tải core"
            } else {
                "Cập nhật"
            };
            if ui
                .add_enabled(
                    !self.busy && !self.pending_install && needs,
                    egui::Button::new(label),
                )
                .clicked()
                && self.request_install()
            {
                self.run(&ctx, Job::Install);
            }
            if ui
                .add_enabled(!self.busy, egui::Button::new("Kiểm tra ngay"))
                .clicked()
            {
                self.run(&ctx, Job::Check { force: true });
            }
            if ui.button("Mở thư mục core").clicked() {
                let dir = crate::paths::bin_dir(&self.data_dir);
                let _ = std::fs::create_dir_all(&dir);
                crate::process::open_path(&dir);
            }
        });

        if let Some(s) = &mut self.snapshot {
            let mut auto = s.state.auto_check;
            if ui
                .checkbox(&mut auto, "Tự kiểm bản mới mỗi 24 giờ khi mở app")
                .changed()
            {
                let mut state = core_mgr::CoreState::load(&self.data_dir);
                state.auto_check = auto;
                match state.save(&self.data_dir) {
                    Ok(()) => s.state.auto_check = auto,
                    Err(e) => self.message = Some(Err(e)),
                }
            }
        }

        if self.busy {
            ui.add_space(6.0);
            match &self.progress {
                Some((label, done, Some(total))) if *total > 0 => {
                    ui.add(
                        egui::ProgressBar::new(*done as f32 / *total as f32).text(format!(
                            "{label}: {} / {}",
                            mb(*done),
                            mb(*total)
                        )),
                    );
                }
                Some((label, done, _)) => {
                    ui.label(format!("{label}: {}", mb(*done)));
                }
                None => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Đang xử lý…");
                    });
                }
            }
        }
        match &self.message {
            Some(Ok(m)) => {
                ui.colored_label(egui::Color32::from_rgb(40, 140, 60), m);
            }
            Some(Err(e)) => {
                ui.colored_label(egui::Color32::from_rgb(190, 40, 40), e);
            }
            None => {}
        }
    }
}

fn tool_row(ui: &mut egui::Ui, name: &str, t: &ToolInfo, latest: Option<&str>) {
    ui.label(name);
    ui.label(t.version.as_deref().unwrap_or("—"));
    ui.label(match t.source {
        Source::Managed => "App",
        Source::System => "Hệ thống (tự cập nhật bằng brew/port)",
        Source::Missing => "Chưa có",
    });
    ui.label(latest.unwrap_or("—"));
    ui.label(
        t.path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
    );
    ui.end_row();
}

fn mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_US02_update_waits_for_running_download() {
        let mut c = CoreUi::new(std::env::temp_dir().join("dv-core-ui-test"));
        c.downloading = true;
        assert!(!c.request_install(), "đang tải thì chưa cài");
        assert!(c.pending_install && c.blocks_downloads());
        c.downloading = false;
        c.pending_install = false;
        assert!(c.request_install(), "không tải thì cài ngay");
        assert!(!c.blocks_downloads());
    }
}
