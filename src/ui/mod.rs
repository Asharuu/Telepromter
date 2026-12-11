pub mod controls;
pub mod editor;
pub mod top_bar;
pub mod viewport;

use eframe::egui::{self, Color32, CornerRadius, CursorIcon, Pos2, Rect, ResizeDirection, Sense, Stroke, ViewportCommand};

/// Base grey RGB used for the teleprompter background (#2D2D30).
pub const BASE_GREY_RGB: (u8, u8, u8) = (45, 45, 48);

/// Returns the grey background color with the requested alpha (0..=255).
pub fn grey_bg(alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(BASE_GREY_RGB.0, BASE_GREY_RGB.1, BASE_GREY_RGB.2, alpha)
}

/// Returns a slightly darker grey for chrome/bars so controls stay readable even when transparent.
pub fn chrome_bg(is_transparent: bool, bg_alpha: u8) -> Color32 {
    let alpha = if is_transparent {
        175
    } else {
        bg_alpha.max(210)
    };
    Color32::from_rgba_unmultiplied(32, 32, 36, alpha)
}

/// Adds 8-direction invisible edge & corner resize handles for a frameless window,
/// plus a subtle bottom-right resize grip indicator.
pub fn handle_window_resize(ctx: &egui::Context, outer_rect: Rect, show_grip: bool) {
    let edge = 6.0;
    let corner = 12.0;

    let zones: [(Rect, ResizeDirection, CursorIcon); 8] = [
        // Corners (checked first so they take priority over edges)
        (
            Rect::from_min_max(outer_rect.left_top(), Pos2::new(outer_rect.left() + corner, outer_rect.top() + corner)),
            ResizeDirection::NorthWest,
            CursorIcon::ResizeNwSe,
        ),
        (
            Rect::from_min_max(Pos2::new(outer_rect.right() - corner, outer_rect.top()), Pos2::new(outer_rect.right(), outer_rect.top() + corner)),
            ResizeDirection::NorthEast,
            CursorIcon::ResizeNeSw,
        ),
        (
            Rect::from_min_max(Pos2::new(outer_rect.left(), outer_rect.bottom() - corner), Pos2::new(outer_rect.left() + corner, outer_rect.bottom())),
            ResizeDirection::SouthWest,
            CursorIcon::ResizeNeSw,
        ),
        (
            Rect::from_min_max(Pos2::new(outer_rect.right() - corner, outer_rect.bottom() - corner), outer_rect.right_bottom()),
            ResizeDirection::SouthEast,
            CursorIcon::ResizeNwSe,
        ),
        // Edges
        (
            Rect::from_min_max(Pos2::new(outer_rect.left() + corner, outer_rect.top()), Pos2::new(outer_rect.right() - corner, outer_rect.top() + edge)),
            ResizeDirection::North,
            CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(Pos2::new(outer_rect.left() + corner, outer_rect.bottom() - edge), Pos2::new(outer_rect.right() - corner, outer_rect.bottom())),
            ResizeDirection::South,
            CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(Pos2::new(outer_rect.left(), outer_rect.top() + corner), Pos2::new(outer_rect.left() + edge, outer_rect.bottom() - corner)),
            ResizeDirection::West,
            CursorIcon::ResizeHorizontal,
        ),
        (
            Rect::from_min_max(Pos2::new(outer_rect.right() - edge, outer_rect.top() + corner), Pos2::new(outer_rect.right(), outer_rect.bottom() - corner)),
            ResizeDirection::East,
            CursorIcon::ResizeHorizontal,
        ),
    ];

    egui::Area::new(egui::Id::new("window_resize_handles"))
        .fixed_pos(outer_rect.min)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            for (idx, (rect, dir, cursor)) in zones.into_iter().enumerate() {
                let id = ui.make_persistent_id(("resize_zone", idx));
                let resp = ui.interact(rect, id, Sense::click_and_drag());
                if resp.hovered() {
                    ctx.set_cursor_icon(cursor);
                }
                if resp.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
                }
            }

            if show_grip {
                let painter = ui.painter();
                let br = outer_rect.right_bottom();
                let stroke = Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(200, 200, 210, 140));
                for offset in [4.0, 8.0, 12.0] {
                    painter.line_segment(
                        [Pos2::new(br.x - offset, br.y - 2.0), Pos2::new(br.x - 2.0, br.y - offset)],
                        stroke,
                    );
                }
            }
        });
}

/// Helper for pill-style toggle buttons.
pub fn toggle_chip(ui: &mut egui::Ui, label: &str, active: bool, active_fill: Color32) -> egui::Response {
    let fill = if active {
        active_fill
    } else {
        Color32::from_rgba_unmultiplied(64, 64, 70, 220)
    };
    let text_color = if active {
        Color32::WHITE
    } else {
        Color32::from_rgb(205, 205, 212)
    };
    let btn = egui::Button::new(egui::RichText::new(label).size(12.0).color(text_color))
        .fill(fill)
        .corner_radius(CornerRadius::same(4));
    ui.add(btn)
}
