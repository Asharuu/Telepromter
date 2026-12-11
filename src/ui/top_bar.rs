use crate::config::AppConfig;
use crate::ui::{chrome_bg, toggle_chip};
use eframe::egui::{self, Color32, CornerRadius, Sense, ViewportCommand};

pub struct TopBarActions {
    pub stealth_toggled: bool,
    pub pin_toggled: bool,
    pub mode_toggled: bool,
    pub config_changed: bool,
}

pub fn show_top_bar(
    ctx: &egui::Context,
    config: &mut AppConfig,
    is_editing: bool,
    stealth_error: Option<&str>,
) -> TopBarActions {
    let mut actions = TopBarActions {
        stealth_toggled: false,
        pin_toggled: false,
        mode_toggled: false,
        config_changed: false,
    };

    let bg = chrome_bg(config.is_transparent, config.effective_bg_alpha());
    let frame = egui::Frame::NONE
        .fill(bg)
        .inner_margin(egui::Margin::symmetric(10, 6));

    egui::TopBottomPanel::top("top_bar")
        .frame(frame)
        .show_separator_line(false)
        .show(ctx, |ui| {
            // Make background area of top bar draggable to move the frameless window.
            let bar_rect = ui.max_rect();
            let drag_resp = ui.interact(bar_rect, ui.id().with("titlebar_drag"), Sense::click_and_drag());
            if drag_resp.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                // App title + drag hint
                let title_resp = ui.add(
                    egui::Label::new(
                        egui::RichText::new("Stealth Teleprompter")
                            .strong()
                            .size(13.0)
                            .color(Color32::from_rgb(235, 235, 240)),
                    )
                    .sense(Sense::click_and_drag()),
                );
                if title_resp.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }

                // Stealth status toggle (OBS Anti-Record)
                let stealth_label = if config.stealth_enabled {
                    "OBS Hidden: ON"
                } else {
                    "OBS Hidden: OFF"
                };
                let stealth_color = if config.stealth_enabled {
                    Color32::from_rgb(34, 139, 87)
                } else {
                    Color32::from_rgb(176, 108, 28)
                };
                let stealth_resp = toggle_chip(ui, stealth_label, config.stealth_enabled, stealth_color)
                    .on_hover_text(
                        stealth_error.unwrap_or(
                            "Saat ON, jendela disembunyikan dari OBS, Zoom, Teams & screenshot (WDA_EXCLUDEFROMCAPTURE)",
                        ),
                    );
                if stealth_resp.clicked() {
                    config.stealth_enabled = !config.stealth_enabled;
                    actions.stealth_toggled = true;
                    actions.config_changed = true;
                }

                // Always-on-top toggle
                if toggle_chip(
                    ui,
                    if config.always_on_top { "Pin: ON" } else { "Pin: OFF" },
                    config.always_on_top,
                    Color32::from_rgb(56, 114, 196),
                )
                .on_hover_text("Pin jendela agar selalu tampil di atas PowerPoint / jendela lain")
                .clicked()
                {
                    config.always_on_top = !config.always_on_top;
                    actions.pin_toggled = true;
                    actions.config_changed = true;
                }

                // Quick Transparent vs Grey toggle
                let bg_label = if config.is_transparent {
                    "BG: Transparan"
                } else {
                    "BG: Abu-abu"
                };
                if toggle_chip(
                    ui,
                    bg_label,
                    config.is_transparent,
                    Color32::from_rgb(108, 86, 184),
                )
                .on_hover_text("Toggle cepat antara background transparan penuh dan abu-abu dasar")
                .clicked()
                {
                    config.is_transparent = !config.is_transparent;
                    actions.config_changed = true;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Close button
                    let close_btn = egui::Button::new(
                        egui::RichText::new("×").size(14.0).color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgba_unmultiplied(165, 48, 48, 210))
                    .corner_radius(CornerRadius::same(4));
                    if ui.add(close_btn).on_hover_text("Tutup").clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }

                    // Minimize button
                    let min_btn = egui::Button::new(
                        egui::RichText::new("—").size(12.0).color(Color32::from_rgb(225, 225, 230)),
                    )
                    .fill(Color32::from_rgba_unmultiplied(70, 70, 78, 210))
                    .corner_radius(CornerRadius::same(4));
                    if ui.add(min_btn).on_hover_text("Minimize").clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                    }

                    // Edit / Prompter mode switch
                    let mode_label = if is_editing { "Prompter" } else { "Edit Teks" };
                    if toggle_chip(ui, mode_label, is_editing, Color32::from_rgb(46, 134, 171))
                        .on_hover_text("Beralih antara tampilan Teleprompter dan Editor Naskah")
                        .clicked()
                    {
                        actions.mode_toggled = true;
                    }
                });
            });
        });

    actions
}
