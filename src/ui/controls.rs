use crate::config::{AppConfig, ScrollDirection};
use crate::scroller::ScrollState;
use crate::ui::{chrome_bg, toggle_chip};
use eframe::egui::{self, Color32, CornerRadius};

pub struct ControlsResult {
    pub config_changed: bool,
    pub direction_changed: bool,
    pub reset_requested: bool,
}

pub fn show_controls(
    ctx: &egui::Context,
    config: &mut AppConfig,
    scroll: &mut ScrollState,
    hotkeys_active: bool,
) -> ControlsResult {
    let mut res = ControlsResult {
        config_changed: false,
        direction_changed: false,
        reset_requested: false,
    };

    let bg = chrome_bg(config.is_transparent, config.effective_bg_alpha());
    let frame = egui::Frame::NONE
        .fill(bg)
        .inner_margin(egui::Margin::symmetric(10, 6));

    egui::TopBottomPanel::bottom("controls_panel")
        .frame(frame)
        .show_separator_line(false)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);

            // Row 1: Transport & 4-Way Direction
            ui.horizontal_wrapped(|ui| {
                let play_label = if scroll.is_playing { "⏸ Pause" } else { "▶ Play" };
                let play_fill = if scroll.is_playing {
                    Color32::from_rgb(196, 128, 32)
                } else {
                    Color32::from_rgb(38, 146, 92)
                };
                if ui
                    .add(
                        egui::Button::new(egui::RichText::new(play_label).strong().size(12.5).color(Color32::WHITE))
                            .fill(play_fill)
                            .corner_radius(CornerRadius::same(4)),
                    )
                    .on_hover_text("Mulai / Jeda scroll (Shortcut global: Ctrl+Alt+Space)")
                    .clicked()
                {
                    scroll.is_playing = !scroll.is_playing;
                }

                if ui
                    .add(
                        egui::Button::new(egui::RichText::new("↺ Reset").size(12.0).color(Color32::from_rgb(230, 230, 236)))
                            .fill(Color32::from_rgba_unmultiplied(68, 68, 76, 220))
                            .corner_radius(CornerRadius::same(4)),
                    )
                    .on_hover_text("Kembalikan posisi teks ke awal (Shortcut global: Ctrl+Alt+R)")
                    .clicked()
                {
                    res.reset_requested = true;
                }

                ui.separator();

                // 4-Way movement buttons
                for dir in ScrollDirection::all() {
                    let active = config.direction == dir;
                    if toggle_chip(ui, dir.short_label(), active, Color32::from_rgb(66, 122, 204)).clicked()
                        && !active
                    {
                        config.direction = dir;
                        res.direction_changed = true;
                        res.config_changed = true;
                    }
                }

                ui.separator();

                if toggle_chip(ui, "Loop", config.loop_scroll, Color32::from_rgb(76, 134, 118))
                    .on_hover_text("Ulangi teks otomatis setelah selesai")
                    .clicked()
                {
                    config.loop_scroll = !config.loop_scroll;
                    res.config_changed = true;
                }

                if !config.direction.is_horizontal()
                    && toggle_chip(
                        ui,
                        "Guide",
                        config.show_reading_guide,
                        Color32::from_rgb(94, 112, 152),
                    )
                    .on_hover_text("Tampilkan garis bantu baca di bagian atas-tengah")
                    .clicked()
                {
                    config.show_reading_guide = !config.show_reading_guide;
                    res.config_changed = true;
                }
            });

            // Row 2: Speed, Opacity, Font Size
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Speed").size(11.5).color(Color32::from_rgb(195, 195, 205)));
                if ui.small_button("-").clicked() {
                    config.adjust_speed(-10.0);
                    res.config_changed = true;
                }
                let speed_slider = egui::Slider::new(
                    &mut config.speed_px_per_sec,
                    AppConfig::MIN_SPEED..=AppConfig::MAX_SPEED,
                )
                .fixed_decimals(0)
                .suffix(" px/s");
                if ui.add_sized([115.0, 18.0], speed_slider).changed() {
                    res.config_changed = true;
                }
                if ui.small_button("+").clicked() {
                    config.adjust_speed(10.0);
                    res.config_changed = true;
                }

                ui.separator();

                ui.label(egui::RichText::new("Opasitas").size(11.5).color(Color32::from_rgb(195, 195, 205)));
                let mut opacity_pct = if config.is_transparent {
                    0.0
                } else {
                    config.bg_opacity * 100.0
                };
                let op_slider = egui::Slider::new(&mut opacity_pct, 0.0..=100.0)
                    .fixed_decimals(0)
                    .suffix("%");
                if ui.add_sized([92.0, 18.0], op_slider).changed() {
                    config.bg_opacity = (opacity_pct / 100.0).clamp(0.0, 1.0);
                    config.is_transparent = opacity_pct <= 0.5;
                    res.config_changed = true;
                }

                ui.separator();

                ui.label(egui::RichText::new("Font").size(11.5).color(Color32::from_rgb(195, 195, 205)));
                let font_slider = egui::Slider::new(
                    &mut config.font_size,
                    AppConfig::MIN_FONT..=AppConfig::MAX_FONT,
                )
                .fixed_decimals(0)
                .suffix("pt");
                if ui.add_sized([82.0, 18.0], font_slider).changed() {
                    res.config_changed = true;
                }

                if hotkeys_active {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("Ctrl+Alt+Space / ↑↓ / R")
                                .size(10.5)
                                .color(Color32::from_rgb(145, 148, 160)),
                        )
                        .on_hover_text(
                            "Global Hotkeys aktif (bisa dipakai meski PowerPoint sedang fokus):\n\
                             • Ctrl+Alt+Space : Play / Pause\n\
                             • Ctrl+Alt+Up    : Percepat (+10 px/s)\n\
                             • Ctrl+Alt+Down  : Perlambat (-10 px/s)\n\
                             • Ctrl+Alt+R     : Reset ke awal",
                        );
                    });
                }
            });
        });

    res
}
