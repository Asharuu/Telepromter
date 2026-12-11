use crate::config::AppConfig;
use crate::ui::grey_bg;
use eframe::egui::{self, Color32, CornerRadius};

pub struct EditorResult {
    pub text_changed: bool,
    pub finish_editing: bool,
}

pub fn show_editor(ctx: &egui::Context, config: &mut AppConfig) -> EditorResult {
    let mut res = EditorResult {
        text_changed: false,
        finish_editing: false,
    };

    // Keep editor background legible even if the user had transparent mode enabled.
    let frame = egui::Frame::NONE
        .fill(grey_bg(238))
        .inner_margin(egui::Margin::same(12));

    egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Naskah Teleprompter")
                    .strong()
                    .size(14.0)
                    .color(Color32::from_rgb(240, 240, 245)),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new("Selesai & Buka Prompter")
                                .strong()
                                .size(12.0)
                                .color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgb(38, 146, 92))
                        .corner_radius(CornerRadius::same(4)),
                    )
                    .clicked()
                {
                    res.finish_editing = true;
                }

                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new("Muat .txt")
                                .size(12.0)
                                .color(Color32::from_rgb(235, 235, 240)),
                        )
                        .fill(Color32::from_rgb(64, 96, 152))
                        .corner_radius(CornerRadius::same(4)),
                    )
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Text files", &["txt", "md"])
                        .pick_file()
                    {
                        if let Ok(content) = std::fs::read_to_string(path) {
                            config.script_text = content;
                            res.text_changed = true;
                        }
                    }
                }

                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new("Bersihkan")
                                .size(12.0)
                                .color(Color32::from_rgb(235, 200, 200)),
                        )
                        .fill(Color32::from_rgb(120, 52, 56))
                        .corner_radius(CornerRadius::same(4)),
                    )
                    .clicked()
                {
                    config.script_text.clear();
                    res.text_changed = true;
                }
            });
        });

        ui.add_space(6.0);

        let available = ui.available_size();
        egui::ScrollArea::vertical()
            .max_height(available.y)
            .show(ui, |ui| {
                let edit = egui::TextEdit::multiline(&mut config.script_text)
                    .desired_width(f32::INFINITY)
                    .desired_rows(8)
                    .font(egui::FontId::proportional(15.0))
                    .hint_text("Ketik atau paste naskah presentasi PowerPoint di sini...");
                if ui.add_sized([available.x, available.y.max(100.0)], edit).changed() {
                    res.text_changed = true;
                }
            });
    });

    res
}
