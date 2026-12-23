//! Tab Tải: phân tích link, dò link trong trang, trang hỗ trợ (F-03).
//! Thêm vào hàng đợi có ở F-04.

use crate::analyze::{self, AnalyzeError, MediaInfo, sites, sniff};
use crate::settings::Settings;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

const RED: egui::Color32 = egui::Color32::from_rgb(190, 40, 40);
const AMBER: egui::Color32 = egui::Color32::from_rgb(170, 110, 0);

/// Yêu cầu thêm vào hàng đợi; app chuyển sang tab Hàng đợi với tùy chọn mặc định.
pub struct AddRequest {
    pub url: String,
    pub title: String,
    pub referer: Option<String>,
}

enum Msg {
    Info(String, Result<MediaInfo, AnalyzeError>),
    Sniff(Result<Vec<sniff::Found>, String>),
    Extractors(Result<Vec<String>, String>),
}

enum View {
    Empty,
    Info(MediaInfo),
    Unsupported(url::Url),
    Sniffed(url::Url, Vec<sniff::Found>),
    Error(String),
}

pub struct DownloadUi {
    url_text: String,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    busy: Option<&'static str>,
    view: View,
    extractors: Option<Result<Vec<String>, String>>,
    loading_extractors: bool,
    query: String,
    /// App lấy ra mỗi frame và thêm vào hàng đợi.
    pub outbox: Vec<AddRequest>,
}

impl DownloadUi {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            url_text: String::new(),
            tx,
            rx,
            busy: None,
            view: View::Empty,
            extractors: None,
            loading_extractors: false,
            query: String::new(),
            outbox: Vec::new(),
        }
    }

    fn poll(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Info(url, r) => {
                    self.busy = None;
                    self.view = match r {
                        Ok(mut info) => {
                            if analyze::validate_url(&info.webpage_url).is_err() {
                                info.webpage_url = url;
                            }
                            View::Info(info)
                        }
                        Err(AnalyzeError::Unsupported) => match url::Url::parse(&url) {
                            Ok(u) => View::Unsupported(u),
                            Err(e) => View::Error(e.to_string()),
                        },
                        Err(AnalyzeError::Failed(e)) => View::Error(e),
                    };
                }
                Msg::Sniff(r) => {
                    self.busy = None;
                    let page = match &self.view {
                        View::Unsupported(u) | View::Sniffed(u, _) => u.clone(),
                        _ => continue,
                    };
                    self.view = match r {
                        Ok(found) => View::Sniffed(page, found),
                        Err(e) => View::Error(e),
                    };
                }
                Msg::Extractors(r) => {
                    self.loading_extractors = false;
                    self.extractors = Some(r);
                }
            }
        }
    }

    fn spawn(&self, ctx: &egui::Context, job: impl FnOnce() -> Msg + Send + 'static) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job());
            ctx.request_repaint();
        });
    }

    fn analyze(&mut self, ctx: &egui::Context, ytdlp: PathBuf, settings: &Settings) {
        let url = match analyze::validate_url(&self.url_text) {
            Ok(u) => u.to_string(),
            Err(e) => {
                self.view = View::Error(e);
                return;
            }
        };
        let extra = crate::options::parse_extra_args(&settings.extra_args).unwrap_or_default();
        self.busy = Some("Đang phân tích…");
        self.spawn(ctx, move || {
            let r = analyze::run(&ytdlp, &url, &extra);
            Msg::Info(url, r)
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, ytdlp: Option<PathBuf>, settings: &Settings) {
        self.poll();
        let ctx = ui.ctx().clone();
        ui.heading("Phân tích link");
        ui.horizontal(|ui| {
            let edit = ui.add(
                egui::TextEdit::singleline(&mut self.url_text)
                    .hint_text("Dán link video, playlist hoặc trang có video (http/https)")
                    .desired_width(560.0),
            );
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let can = self.busy.is_none() && ytdlp.is_some();
            let clicked = ui
                .add_enabled(can, egui::Button::new("Phân tích"))
                .on_disabled_hover_text("Cần tải core yt-dlp ở tab Core.")
                .clicked();
            if (clicked || (enter && can))
                && let Some(y) = ytdlp.clone()
            {
                self.analyze(&ctx, y, settings);
            }
        });
        if ytdlp.is_none() {
            ui.colored_label(AMBER, "Chưa có yt-dlp: vào tab Core, bấm Tải core.");
        }
        if let Some(b) = self.busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(b);
            });
        }
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| {
            self.result(ui, &ctx);
            ui.add_space(12.0);
            self.sites(ui, &ctx, ytdlp);
        });
    }

    fn result(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut sniff_page = None;
        match &self.view {
            View::Empty => {
                ui.weak("Kết quả phân tích hiện ở đây.");
            }
            View::Error(e) => {
                ui.colored_label(RED, e);
                ui.weak("Thử: cập nhật core ở tab Core; video riêng tư thì thêm --cookies-from-browser chrome ở tab Cài đặt.");
            }
            View::Info(info) => info_card(ui, info, &mut self.outbox),
            View::Unsupported(page) => {
                ui.colored_label(AMBER, "yt-dlp chưa hỗ trợ trang này.");
                ui.label("App có thể đọc HTML của trang để tìm link video thật (m3u8, mpd, mp4, og:video, thẻ video).");
                if ui
                    .add_enabled(
                        self.busy.is_none(),
                        egui::Button::new("Dò link trong trang"),
                    )
                    .clicked()
                {
                    sniff_page = Some(page.clone());
                }
            }
            View::Sniffed(page, found) => sniffed(ui, page, found, &mut self.outbox),
        }
        if let Some(page) = sniff_page {
            self.busy = Some("Đang dò link trong trang…");
            self.spawn(ctx, move || {
                Msg::Sniff(sniff::fetch_html(&page).map(|html| sniff::find_media(&html, &page)))
            });
        }
    }

    fn sites(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, ytdlp: Option<PathBuf>) {
        egui::CollapsingHeader::new("Trang hỗ trợ").show(ui, |ui| {
            egui::Grid::new("popular_sites")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    for (site, note) in sites::POPULAR {
                        ui.strong(site);
                        ui.label(note);
                        ui.end_row();
                    }
                });
            ui.add_space(6.0);
            match (&self.extractors, ytdlp) {
                (None, Some(y)) => {
                    if ui
                        .add_enabled(
                            !self.loading_extractors,
                            egui::Button::new("Xem danh sách đầy đủ của yt-dlp"),
                        )
                        .clicked()
                    {
                        self.loading_extractors = true;
                        self.spawn(ctx, move || Msg::Extractors(sites::list_extractors(&y)));
                    }
                }
                (None, None) => {
                    ui.weak("Tải core để xem danh sách đầy đủ.");
                }
                (Some(Err(e)), _) => {
                    ui.colored_label(RED, e);
                }
                (Some(Ok(all)), _) => {
                    ui.horizontal(|ui| {
                        ui.label("Tìm:");
                        ui.text_edit_singleline(&mut self.query);
                    });
                    let hits = sites::filter(all, &self.query);
                    ui.weak(format!("{} / {} trang", hits.len(), all.len()));
                    egui::ScrollArea::vertical()
                        .id_salt("extractors")
                        .max_height(200.0)
                        .show(ui, |ui| {
                            for h in hits.iter().take(500) {
                                ui.monospace(*h);
                            }
                        });
                }
            }
        });
    }
}

fn info_card(ui: &mut egui::Ui, info: &MediaInfo, outbox: &mut Vec<AddRequest>) {
    egui::Grid::new("info")
        .num_columns(2)
        .spacing([16.0, 4.0])
        .show(ui, |ui| {
            let row = |ui: &mut egui::Ui, k: &str, v: String| {
                ui.strong(k);
                ui.label(if v.is_empty() { "—".into() } else { v });
                ui.end_row();
            };
            row(ui, "Nguồn", info.extractor.clone());
            row(ui, "Tiêu đề", info.title.clone());
            row(ui, "Kênh", info.uploader.clone());
            row(
                ui,
                "Thời lượng",
                info.duration.map(analyze::fmt_duration).unwrap_or_default(),
            );
            if let Some(l) = &info.live {
                row(ui, "Live", l.clone());
            }
        });
    ui.add_space(6.0);
    if let Some(entries) = &info.entries {
        ui.strong(format!("Playlist: {} video", entries.len()));
        if ui
            .add_enabled(
                !entries.is_empty(),
                egui::Button::new("Thêm tất cả vào hàng đợi"),
            )
            .clicked()
        {
            outbox.extend(entries.iter().map(|e| AddRequest {
                url: e.url.clone(),
                title: e.title.clone(),
                referer: None,
            }));
        }
        egui::ScrollArea::vertical()
            .id_salt("entries")
            .max_height(260.0)
            .show(ui, |ui| {
                egui::Grid::new("entries_grid")
                    .num_columns(3)
                    .striped(true)
                    .show(ui, |ui| {
                        for (i, e) in entries.iter().enumerate() {
                            ui.label(format!("{}", i + 1));
                            ui.label(&e.title);
                            ui.label(e.duration.map(analyze::fmt_duration).unwrap_or_default());
                            ui.end_row();
                        }
                    });
            });
        return;
    }
    if ui.button("Thêm vào hàng đợi").clicked() {
        outbox.push(AddRequest {
            url: info.webpage_url.clone(),
            title: info.title.clone(),
            referer: None,
        });
    }
    ui.collapsing(format!("Định dạng ({})", info.formats.len()), |ui| {
        egui::Grid::new("formats")
            .num_columns(6)
            .striped(true)
            .show(ui, |ui| {
                for h in [
                    "ID",
                    "Đuôi",
                    "Độ phân giải",
                    "Video",
                    "Âm thanh",
                    "Dung lượng",
                ] {
                    ui.strong(h);
                }
                ui.end_row();
                for f in info.formats.iter().rev() {
                    ui.monospace(&f.id);
                    ui.label(&f.ext);
                    ui.label(if f.note.is_empty() {
                        f.resolution.clone()
                    } else {
                        format!("{} ({})", f.resolution, f.note)
                    });
                    ui.label(&f.vcodec);
                    ui.label(&f.acodec);
                    ui.label(
                        f.size
                            .map(|s| {
                                format!(
                                    "{}{}",
                                    if f.approx { "~" } else { "" },
                                    analyze::fmt_size(s)
                                )
                            })
                            .unwrap_or_default(),
                    );
                    ui.end_row();
                }
            });
        ui.weak("Muốn tải đúng một định dạng: thêm -f <ID> ở tab Cài đặt → Tham số yt-dlp thêm.");
    });
}

fn sniffed(
    ui: &mut egui::Ui,
    page: &url::Url,
    found: &[sniff::Found],
    outbox: &mut Vec<AddRequest>,
) {
    if found.is_empty() {
        ui.colored_label(AMBER, "Không tìm thấy link media trong HTML của trang.");
        ui.label("Link có thể do JavaScript tạo ra sau khi trang tải. Mở trang bằng trình duyệt, F12 → tab Network, lọc m3u8 hoặc mpd, chuột phải → Copy URL, rồi dán link đó vào ô phân tích.");
        return;
    }
    ui.strong(format!(
        "Tìm thấy {} link trong {}",
        found.len(),
        page.host_str().unwrap_or_default()
    ));
    if found.len() >= sniff::MAX_FOUND {
        ui.colored_label(
            AMBER,
            format!("Chỉ hiện {} link đầu tiên.", sniff::MAX_FOUND),
        );
    }
    ui.weak("Khi tải, app gửi kèm --referer là trang gốc.");
    egui::Grid::new("sniffed")
        .num_columns(3)
        .striped(true)
        .show(ui, |ui| {
            for f in found {
                ui.label(f.how);
                ui.monospace(&f.url);
                ui.horizontal(|ui| {
                    if ui.button("Sao chép").clicked() {
                        ui.ctx().copy_text(f.url.clone());
                    }
                    if ui.button("Thêm vào hàng đợi").clicked() {
                        outbox.push(AddRequest {
                            url: f.url.clone(),
                            title: String::new(),
                            referer: Some(page.to_string()),
                        });
                    }
                });
                ui.end_row();
            }
        });
}
