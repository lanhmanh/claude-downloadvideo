//! Tab Tải: phân tích link, dò link trong trang, trang hỗ trợ (F-03).
//! Thêm vào hàng đợi (F-04), chọn định dạng khi thêm.

use crate::analyze::{self, AnalyzeError, MediaInfo, sites, sniff};
use crate::options::{self, AUDIO_BITRATES, Container, OutputKind, OutputOptions, VIDEO_HEIGHTS};
use crate::queue::options_label;
use crate::settings::Settings;
use crate::ui::layout;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

const RED: egui::Color32 = egui::Color32::from_rgb(190, 40, 40);
const AMBER: egui::Color32 = egui::Color32::from_rgb(170, 110, 0);

/// Yêu cầu thêm vào hàng đợi; app chuyển sang tab Hàng đợi.
pub struct AddRequest {
    pub url: String,
    pub title: String,
    pub referer: Option<String>,
    /// `None`: dùng tùy chọn mặc định ở tab Cài đặt.
    pub options: Option<OutputOptions>,
}

/// Tùy chọn cho mục mới: lựa chọn ở tab Tải, không chọn thì theo Cài đặt.
pub fn resolve_options(pick: Option<OutputOptions>, default: OutputOptions) -> OutputOptions {
    pick.unwrap_or(default)
}

/// Lựa chọn mới khi người dùng đổi kiểu: giữ chất lượng đang có (hoặc của Cài đặt).
pub fn pick_kind(
    pick: Option<OutputOptions>,
    kind: Option<OutputKind>,
    default: OutputOptions,
) -> Option<OutputOptions> {
    kind.map(|k| OutputOptions {
        kind: k,
        ..pick.unwrap_or(default)
    })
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
    /// Định dạng chọn cho lần thêm; `None` là theo Cài đặt. Đặt lại mỗi lần phân tích.
    pick: Option<OutputOptions>,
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
            pick: None,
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
        self.pick = None;
        self.spawn(ctx, move || {
            let r = analyze::run(&ytdlp, &url, &extra);
            Msg::Info(url, r)
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, ytdlp: Option<PathBuf>, settings: &Settings) {
        self.poll();
        let ctx = ui.ctx().clone();
        layout::title(ui, "Phân tích link");
        ui.horizontal(|ui| {
            let w = layout::fill_width(ui, 110.0);
            let edit = ui.add(
                egui::TextEdit::singleline(&mut self.url_text)
                    .hint_text("Dán link video, playlist hoặc trang có video (http/https)")
                    .desired_width(w),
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
        ui.add_space(layout::SECTION_GAP);
        let default = settings.output;
        egui::ScrollArea::vertical().show(ui, |ui| {
            layout::section(ui, "Kết quả", |ui| self.result(ui, &ctx, default));
            layout::section(ui, "", |ui| self.sites(ui, &ctx, ytdlp));
        });
    }

    fn result(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, default: OutputOptions) {
        let mut sniff_page = None;
        match &self.view {
            View::Empty => {
                ui.weak("Kết quả phân tích hiện ở đây.");
            }
            View::Error(e) => {
                ui.colored_label(RED, e);
                ui.weak("Thử: cập nhật core ở tab Core; video riêng tư thì thêm --cookies-from-browser chrome ở tab Cài đặt.");
            }
            View::Info(info) => info_card(ui, info, &mut self.pick, default, &mut self.outbox),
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
            View::Sniffed(page, found) => {
                sniffed(ui, page, found, &mut self.pick, default, &mut self.outbox)
            }
        }
        if let Some(page) = sniff_page {
            self.busy = Some("Đang dò link trong trang…");
            self.spawn(ctx, move || {
                Msg::Sniff(sniff::fetch_html(&page).map(|html| sniff::find_media(&html, &page)))
            });
        }
    }

    fn sites(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, ytdlp: Option<PathBuf>) {
        egui::CollapsingHeader::new(egui::RichText::new("Trang hỗ trợ").strong()).show(ui, |ui| {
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

/// Hàng chọn định dạng khi thêm: kiểu (hoặc "Theo Cài đặt") và chất lượng.
fn pick_row(ui: &mut egui::Ui, pick: &mut Option<OutputOptions>, default: OutputOptions) {
    let kind_text = |k: Option<OutputKind>| match k {
        None => format!("Theo Cài đặt ({})", options_label(&default)),
        Some(k) => k.label().to_string(),
    };
    ui.horizontal(|ui| {
        ui.add_sized(
            [layout::LABEL_W, 20.0],
            egui::Label::new("Định dạng khi thêm"),
        );
        let current = pick.map(|p| p.kind);
        let mut chosen = current;
        egui::ComboBox::from_id_salt("add_kind")
            .width(260.0)
            .selected_text(kind_text(current))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut chosen, None, kind_text(None));
                for k in OutputKind::ALL {
                    ui.selectable_value(&mut chosen, Some(k), k.label());
                }
            });
        if chosen != current {
            *pick = pick_kind(*pick, chosen, default);
        }
        let Some(o) = pick.as_mut() else {
            return;
        };
        if o.kind != OutputKind::Audio {
            egui::ComboBox::from_id_salt("add_height")
                .width(110.0)
                .selected_text(options::height_label(o.max_height))
                .show_ui(ui, |ui| {
                    for h in VIDEO_HEIGHTS {
                        ui.selectable_value(&mut o.max_height, h, options::height_label(h));
                    }
                });
            egui::ComboBox::from_id_salt("add_container")
                .width(70.0)
                .selected_text(o.container.ext())
                .show_ui(ui, |ui| {
                    for c in Container::ALL {
                        ui.selectable_value(&mut o.container, c, c.ext());
                    }
                });
        }
        if o.kind != OutputKind::Video {
            egui::ComboBox::from_id_salt("add_kbps")
                .width(100.0)
                .selected_text(format!("MP3 {} kbps", o.audio_kbps))
                .show_ui(ui, |ui| {
                    for b in AUDIO_BITRATES {
                        ui.selectable_value(&mut o.audio_kbps, b, format!("MP3 {b} kbps"));
                    }
                });
        }
    });
}

fn info_card(
    ui: &mut egui::Ui,
    info: &MediaInfo,
    pick: &mut Option<OutputOptions>,
    default: OutputOptions,
    outbox: &mut Vec<AddRequest>,
) {
    layout::form("info").spacing([16.0, 6.0]).show(ui, |ui| {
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
    ui.separator();
    pick_row(ui, pick, default);
    let chosen = *pick;
    if let Some(entries) = &info.entries {
        ui.horizontal(|ui| {
            ui.add_sized(
                [layout::LABEL_W, 20.0],
                egui::Label::new(
                    egui::RichText::new(format!("Playlist: {} video", entries.len())).strong(),
                ),
            );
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
                    options: chosen,
                }));
            }
        });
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
    ui.horizontal(|ui| {
        ui.add_space(layout::LABEL_W + ui.spacing().item_spacing.x);
        if ui.button("Thêm vào hàng đợi").clicked() {
            outbox.push(AddRequest {
                url: info.webpage_url.clone(),
                title: info.title.clone(),
                referer: None,
                options: chosen,
            });
        }
    });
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
    pick: &mut Option<OutputOptions>,
    default: OutputOptions,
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
    pick_row(ui, pick, default);
    let chosen = *pick;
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
                            options: chosen,
                        });
                    }
                });
                ui.end_row();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_default() -> OutputOptions {
        OutputOptions {
            kind: OutputKind::Video,
            max_height: Some(1080),
            container: Container::Mkv,
            audio_kbps: 128,
        }
    }

    #[test]
    fn test_US08_add_without_pick_uses_settings() {
        assert_eq!(
            resolve_options(None, settings_default()),
            settings_default()
        );
    }

    #[test]
    fn test_US08_add_with_pick_overrides_settings() {
        let p = pick_kind(None, Some(OutputKind::Audio), settings_default());
        let o = resolve_options(p, settings_default());
        assert_eq!(o.kind, OutputKind::Audio);
        // Chất lượng khởi đầu lấy từ Cài đặt.
        assert_eq!(o.audio_kbps, 128);
        assert_eq!(o.container, Container::Mkv);
    }

    #[test]
    fn test_US08_pick_kind_keeps_quality_and_back_to_settings() {
        let mut p = pick_kind(None, Some(OutputKind::Video), settings_default());
        p.as_mut().unwrap().max_height = Some(720);
        let p2 = pick_kind(p, Some(OutputKind::Both), settings_default()).unwrap();
        assert_eq!(p2.kind, OutputKind::Both);
        assert_eq!(p2.max_height, Some(720));
        assert_eq!(pick_kind(Some(p2), None, settings_default()), None);
    }
}
