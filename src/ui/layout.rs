//! Bố cục chung cho mọi tab: khoảng cách, khung từng phần, cột nhãn thẳng hàng.

/// Bề rộng cột nhãn trong các form, giữ nhãn thẳng hàng giữa các khung.
pub const LABEL_W: f32 = 140.0;
/// Khoảng cách giữa hai khung liền nhau.
pub const SECTION_GAP: f32 = 10.0;

/// Đặt style chung một lần lúc khởi động.
pub fn apply_style(ctx: &egui::Context) {
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(10.0, 4.0);
        s.spacing.interact_size.y = 26.0;
        s.spacing.combo_width = 180.0;
    });
}

/// Một khung có tiêu đề, giãn hết bề ngang, lề trong đều nhau.
pub fn section<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let r = egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !title.is_empty() {
                ui.strong(title);
                ui.add_space(2.0);
            }
            add(ui)
        })
        .inner;
    ui.add_space(SECTION_GAP);
    r
}

/// Grid hai cột nhãn | nội dung, cột nhãn rộng cố định.
pub fn form(id: &str) -> egui::Grid {
    egui::Grid::new(id)
        .num_columns(2)
        .spacing([16.0, 10.0])
        .min_col_width(LABEL_W)
}

/// Bề rộng cho ô nhập khi cùng hàng còn `reserve` px dành cho nút bên phải.
pub fn fill_width(ui: &egui::Ui, reserve: f32) -> f32 {
    (ui.available_width() - reserve).max(160.0)
}

/// Tiêu đề tab và khoảng cách dưới nó.
pub fn title(ui: &mut egui::Ui, text: &str) {
    ui.heading(text);
    ui.add_space(4.0);
}
