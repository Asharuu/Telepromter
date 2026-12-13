#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod hotkeys;
mod scroller;
mod ui;
mod win_stealth;

use app::TeleprompterApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Stealth Teleprompter")
        .with_inner_size([640.0, 280.0])
        .with_min_inner_size([320.0, 140.0])
        .with_transparent(true)
        .with_decorations(false)
        .with_always_on_top()
        .with_resizable(true);

    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Stealth Teleprompter",
        options,
        Box::new(|cc| Ok(Box::new(TeleprompterApp::new(cc)))),
    )
}
