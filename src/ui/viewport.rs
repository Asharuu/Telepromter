use crate::config::AppConfig;
use crate::scroller::{ScrollState, to_horizontal_text};
use crate::ui::grey_bg;
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};

pub fn show_viewport(
    ctx: &egui::Context,
    config: &AppConfig,
    scroll: &mut ScrollState,
    dt: f32,
) {
    let bg_alpha = config.effective_bg_alpha();
    let frame = egui::Frame::NONE.fill(grey_bg(bg_alpha));

    egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
        let rect = ui.max_rect();
        let response = ui.interact(rect, ui.id().with("prompter_canvas"), Sense::click());

        // Double-click anywhere on the script area to Play/Pause.
        if response.double_clicked() {
            scroll.is_playing = !scroll.is_playing;
        }

        let font_id = FontId::proportional(config.font_size);
        let text_color = Color32::from_rgb(248, 248, 250);
        let shadow_color = Color32::from_rgba_unmultiplied(0, 0, 0, 215);
        let draw_shadow = bg_alpha < 140;

        let painter = ui.painter_at(rect);

        if config.direction.is_horizontal() {
            let single_line = to_horizontal_text(&config.script_text);
            let display_text = if single_line.is_empty() {
                String::from("(Kosong — klik 'Edit Teks' untuk menulis naskah)")
            } else {
                single_line
            };

            let galley = painter.layout_no_wrap(display_text, font_id.clone(), text_color);
            let content_width = galley.size().x;
            let viewport_width = rect.width();

            scroll.ensure_initialized(config.direction, viewport_width);

            // Manual nudge via mouse wheel when hovering viewport.
            if response.hovered() {
                let wheel = ui.input(|i| i.smooth_scroll_delta.y + i.smooth_scroll_delta.x);
                if wheel.abs() > 0.1 {
                    scroll.nudge(wheel, content_width, viewport_width);
                }
            }

            scroll.step(
                dt,
                config.speed_px_per_sec,
                config.direction,
                content_width,
                viewport_width,
                config.loop_scroll,
            );

            let y = rect.center().y - galley.size().y * 0.5;
            let draw_pos = Pos2::new(rect.left() + scroll.position, y);

            if draw_shadow {
                let shadow_galley = painter.layout_no_wrap(
                    galley.text().to_owned(),
                    font_id,
                    shadow_color,
                );
                for offset in [Vec2::new(1.5, 1.5), Vec2::new(-1.0, 1.0), Vec2::new(1.0, -1.0)] {
                    painter.galley(draw_pos + offset, shadow_galley.clone(), shadow_color);
                }
            }
            painter.galley(draw_pos, galley, text_color);
        } else {
            // Optional reading guide line in upper-middle third (close to laptop webcam).
            if config.show_reading_guide {
                let guide_y = rect.top() + rect.height() * 0.30;
                let guide_color = Color32::from_rgba_unmultiplied(110, 175, 255, 75);
                painter.line_segment(
                    [Pos2::new(rect.left() + 12.0, guide_y), Pos2::new(rect.right() - 12.0, guide_y)],
                    Stroke::new(1.5_f32, guide_color),
                );
            }

            let h_margin = 24.0;
            let wrap_width = (rect.width() - h_margin * 2.0).max(80.0);
            let display_text = if config.script_text.trim().is_empty() {
                String::from("(Kosong — klik 'Edit Teks' untuk menulis naskah)")
            } else {
                config.script_text.clone()
            };

            let galley = painter.layout(display_text, font_id.clone(), text_color, wrap_width);
            let content_height = galley.size().y;
            let viewport_height = rect.height();

            scroll.ensure_initialized(config.direction, viewport_height);

            if response.hovered() {
                let wheel = ui.input(|i| i.smooth_scroll_delta.y);
                if wheel.abs() > 0.1 {
                    scroll.nudge(wheel, content_height, viewport_height);
                }
            }

            scroll.step(
                dt,
                config.speed_px_per_sec,
                config.direction,
                content_height,
                viewport_height,
                config.loop_scroll,
            );

            let x = rect.left() + h_margin;
            let draw_pos = Pos2::new(x, rect.top() + scroll.position);

            if draw_shadow {
                let shadow_galley = painter.layout(
                    galley.text().to_owned(),
                    font_id,
                    shadow_color,
                    wrap_width,
                );
                for offset in [Vec2::new(1.5, 1.5), Vec2::new(-1.0, 1.0), Vec2::new(1.0, -1.0)] {
                    painter.galley(draw_pos + offset, shadow_galley.clone(), shadow_color);
                }
            }
            painter.galley(draw_pos, galley, text_color);
        }

        // Subtle outer border when paused or hovered so transparent window bounds remain clear.
        let pointer_in_window = ctx.input(|i| i.pointer.hover_pos().is_some());
        if !scroll.is_playing || pointer_in_window || bg_alpha > 15 {
            let border_alpha = if bg_alpha == 0 { 70 } else { 110 };
            let full_rect: Rect = ctx.screen_rect();
            ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("window_border"),
            ))
            .rect_stroke(
                full_rect.shrink(0.5),
                0.0,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(135, 138, 150, border_alpha)),
                egui::StrokeKind::Inside,
            );
        }
    });
}
