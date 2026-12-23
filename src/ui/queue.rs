//! Tab Hàng đợi (F-04): dán danh sách, chạy lần lượt, tiến độ, hủy, thử lại, log.

use crate::options::OutputOptions;
use crate::queue::runner::{self, Outcome, RunEvent};
use crate::queue::{self, Queue, Status};
use crate::settings::Settings;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

const RED: egui::Color32 = egui::Color32::from_rgb(190, 40, 40);
const GREEN: egui::Color32 = egui::Color32::from_rgb(40, 140, 60);
const AMBER: egui::Color32 = egui::Color32::from_rgb(170, 110, 0);
const LOG_LINES: usize = 100;

/// Những gì hàng đợi cần từ phần còn lại của app ở mỗi frame.
pub struct RunCtx<'a> {
    pub ytdlp: Option<PathBuf>,
    pub ffmpeg: Option<PathBuf>,
    pub settings: &'a Settings,
    /// Core đang kiểm, cài hoặc chờ cài (AC-02.3).
    pub core_blocked: bool,
}

#[derive(Default)]
struct Live {
    fraction: f32,
    speed: String,
    eta: String,
    log: VecDeque<String>,
}

pub struct QueueUi {
    data_dir: PathBuf,
    queue: Queue,
    input: String,
    input_errors: Vec<String>,
    /// Người dùng đã bấm Bắt đầu.
    running: bool,
    current: Option<(u64, Arc<AtomicBool>)>,
    tx: Sender<RunEvent>,
    rx: Receiver<RunEvent>,
    live: HashMap<u64, Live>,
    show_log: Option<u64>,
    message: Option<Result<String, String>>,
}

impl QueueUi {
    pub fn new(data_dir: PathBuf) -> Self {
        let (queue, note) = Queue::load(&data_dir);
        let (tx, rx) = channel();
        Self {
            data_dir,
            queue,
            input: String::new(),
            input_errors: Vec::new(),
            running: false,
            current: None,
            tx,
            rx,
            live: HashMap::new(),
            show_log: None,
            message: note.map(Err),
        }
    }

    pub fn downloading(&self) -> bool {
        self.current.is_some()
    }

    fn save(&mut self) {
        if let Err(e) = self.queue.save(&self.data_dir) {
            self.message = Some(Err(e));
        }
    }

    /// Thêm từ tab Tải (F-03).
    pub fn add(
        &mut self,
        url: String,
        title: String,
        options: OutputOptions,
        referer: Option<String>,
    ) {
        let Ok(url) = crate::analyze::validate_url(&url) else {
            self.message = Some(Err(format!("Bỏ qua link không hợp lệ: {url}")));
            return;
        };
        let referer = referer
            .and_then(|r| crate::analyze::validate_url(&r).ok())
            .map(|u| u.to_string());
        self.queue.add(url.to_string(), title, options, referer);
        self.save();
    }

    /// Gọi mỗi frame, kể cả khi đang ở tab khác: nhận sự kiện, bắt đầu mục kế.
    pub fn poll(&mut self, ctx: &egui::Context, rc: &RunCtx) {
        let mut changed = false;
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                RunEvent::Progress {
                    id,
                    fraction,
                    speed,
                    eta,
                } => {
                    let l = self.live.entry(id).or_default();
                    (l.fraction, l.speed, l.eta) = (fraction, speed, eta);
                }
                RunEvent::Log { id, line } => {
                    let l = self.live.entry(id).or_default();
                    l.log.push_back(line);
                    while l.log.len() > LOG_LINES {
                        l.log.pop_front();
                    }
                }
                RunEvent::Finished { id, outcome } => {
                    if self.current.as_ref().is_some_and(|(c, _)| *c == id) {
                        self.current = None;
                    }
                    if let Some(item) = self.queue.get_mut(id) {
                        (item.status, item.error) = match outcome {
                            Outcome::Done => (Status::Done, None),
                            Outcome::Failed(e) => (Status::Failed, Some(e)),
                            Outcome::Canceled => (Status::Canceled, None),
                        };
                    }
                    changed = true;
                }
            }
        }
        if self.running && self.current.is_none() && !rc.core_blocked {
            match self.queue.next_waiting() {
                Some(id) => {
                    self.start(ctx, id, rc);
                    changed = true;
                }
                None => {
                    self.running = false;
                    self.message = Some(Ok("Đã chạy hết hàng đợi.".into()));
                }
            }
        }
        if changed {
            self.save();
        }
    }

    fn start(&mut self, ctx: &egui::Context, id: u64, rc: &RunCtx) {
        let (Some(ytdlp), Some(ffmpeg)) = (rc.ytdlp.clone(), rc.ffmpeg.as_ref()) else {
            self.running = false;
            self.message = Some(Err("Thiếu core: vào tab Core, bấm Tải core.".into()));
            return;
        };
        let Some(item) = self.queue.get_mut(id) else {
            return;
        };
        match queue::build_runs(item, rc.settings, queue::ffmpeg_dir(ffmpeg).as_deref()) {
            Err(e) => {
                item.status = Status::Failed;
                item.error = Some(e);
            }
            Ok(runs) => {
                item.status = Status::Running;
                item.error = None;
                self.live.insert(id, Live::default());
                let cancel = Arc::new(AtomicBool::new(false));
                self.current = Some((id, cancel.clone()));
                let job = runner::Job {
                    id,
                    ytdlp,
                    out_dir: rc.settings.output_dir.clone(),
                    runs,
                };
                let ctx = ctx.clone();
                runner::spawn(job, self.tx.clone(), cancel, move || ctx.request_repaint());
            }
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, rc: &RunCtx) {
        use crate::ui::layout;
        layout::title(ui, "Hàng đợi");
        layout::section(ui, "Thêm link", |ui| self.input_box(ui, rc.settings));
        layout::section(ui, "", |ui| self.controls(ui, rc));
        egui::ScrollArea::vertical().show(ui, |ui| self.items(ui));
    }

    fn input_box(&mut self, ui: &mut egui::Ui, settings: &Settings) {
        ui.weak("Dán danh sách, mỗi dòng một link. Thêm tùy chọn riêng sau dấu |, ví dụ: URL | video 720, URL | mp3 192, URL | both 1080. Dòng bắt đầu bằng # được bỏ qua.");
        ui.add(
            egui::TextEdit::multiline(&mut self.input)
                .font(egui::TextStyle::Monospace)
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .hint_text(
                    "https://www.youtube.com/watch?v=…\nhttps://www.facebook.com/reel/… | mp3 320",
                ),
        );
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !self.input.trim().is_empty(),
                    egui::Button::new("Thêm vào hàng đợi"),
                )
                .clicked()
            {
                let (lines, errors) = queue::parse_lines(&self.input, &settings.output);
                let n = lines.len();
                for l in lines {
                    self.queue.add(l.url, String::new(), l.options, None);
                }
                if n > 0 {
                    self.save();
                }
                self.message = Some(Ok(format!("Đã thêm {n} mục.")));
                if errors.is_empty() {
                    self.input.clear();
                }
                self.input_errors = errors;
            }
            ui.weak(format!(
                "Mặc định: {}",
                queue::options_label(&settings.output)
            ));
        });
        for e in &self.input_errors {
            ui.colored_label(RED, e);
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui, rc: &RunCtx) {
        ui.horizontal(|ui| {
            let waiting = self
                .queue
                .items
                .iter()
                .filter(|i| i.status == Status::Waiting)
                .count();
            if self.running {
                if ui.button("Dừng sau mục này").clicked() {
                    self.running = false;
                }
            } else if ui
                .add_enabled(
                    waiting > 0,
                    egui::Button::new(format!("Bắt đầu ({waiting} mục chờ)")),
                )
                .clicked()
            {
                self.running = true;
                self.message = None;
            }
            if ui.button("Xóa mục đã xong").clicked() {
                self.queue.clear_done();
                self.save();
            }
            if ui.button("Mở thư mục tải").clicked() {
                crate::process::open_path(&rc.settings.output_dir);
            }
        });
        if self.running && rc.core_blocked && self.current.is_none() {
            ui.colored_label(AMBER, "Đang kiểm hoặc cập nhật core, sẽ tải tiếp khi xong.");
        }
        match &self.message {
            Some(Ok(m)) => {
                ui.colored_label(GREEN, m);
            }
            Some(Err(e)) => {
                ui.colored_label(RED, e);
            }
            None => {}
        }
    }

    fn items(&mut self, ui: &mut egui::Ui) {
        if self.queue.items.is_empty() {
            ui.weak("Hàng đợi trống.");
            return;
        }
        let mut retry = None;
        let mut remove = None;
        let mut toggle_log = None;
        for item in &self.queue.items {
            egui::Frame::group(ui.style())
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let color = match item.status {
                            Status::Done => GREEN,
                            Status::Failed => RED,
                            Status::Running => AMBER,
                            _ => ui.visuals().text_color(),
                        };
                        ui.add_sized(
                            [72.0, 20.0],
                            egui::Label::new(
                                egui::RichText::new(item.status.label())
                                    .color(color)
                                    .strong(),
                            ),
                        );
                        ui.label(if item.title.is_empty() {
                            &item.url
                        } else {
                            &item.title
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.weak(queue::options_label(&item.options));
                        if let Some(r) = &item.referer {
                            ui.weak(format!(
                                "referer: {}",
                                url::Url::parse(r)
                                    .ok()
                                    .and_then(|u| u.host_str().map(String::from))
                                    .unwrap_or_default()
                            ));
                        }
                        if !item.title.is_empty() {
                            ui.weak(&item.url);
                        }
                    });
                    if item.status == Status::Running
                        && let Some(l) = self.live.get(&item.id)
                    {
                        ui.add(egui::ProgressBar::new(l.fraction).show_percentage());
                        ui.weak(format!("Tốc độ {} · Còn {}", l.speed, l.eta));
                    }
                    if let Some(e) = &item.error {
                        ui.colored_label(RED, e);
                    }
                    ui.horizontal(|ui| {
                        if item.status == Status::Running {
                            if ui.button("Hủy").clicked()
                                && let Some((_, c)) = &self.current
                            {
                                c.store(true, Ordering::Relaxed);
                            }
                        } else {
                            if matches!(item.status, Status::Failed | Status::Canceled)
                                && ui.button("Thử lại").clicked()
                            {
                                retry = Some(item.id);
                            }
                            if ui.button("Xóa").clicked() {
                                remove = Some(item.id);
                            }
                        }
                        if self.live.get(&item.id).is_some_and(|l| !l.log.is_empty())
                            && ui.button("Log").clicked()
                        {
                            toggle_log = Some(item.id);
                        }
                    });
                    if self.show_log == Some(item.id)
                        && let Some(l) = self.live.get(&item.id)
                    {
                        egui::ScrollArea::vertical()
                            .id_salt(("log", item.id))
                            .max_height(160.0)
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                for line in &l.log {
                                    ui.monospace(line);
                                }
                            });
                    }
                });
            ui.add_space(4.0);
        }
        if let Some(id) = retry {
            self.queue.retry(id);
            self.save();
        }
        if let Some(id) = remove {
            self.queue.remove(id);
            self.live.remove(&id);
            self.save();
        }
        if let Some(id) = toggle_log {
            self.show_log = if self.show_log == Some(id) {
                None
            } else {
                Some(id)
            };
        }
    }
}
