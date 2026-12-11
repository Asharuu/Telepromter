use crate::config::AppConfig;
use crate::hotkeys::{HotkeyAction, HotkeyController};
use crate::scroller::ScrollState;
use crate::ui;
use crate::win_stealth;
use eframe::egui::{self, ViewportCommand, WindowLevel};
use raw_window_handle::HasWindowHandle;
use std::time::{Duration, Instant};

pub struct TeleprompterApp {
    config: AppConfig,
    scroll: ScrollState,
    is_editing: bool,
    hwnd: Option<isize>,
    stealth_applied: bool,
    stealth_error: Option<String>,
    hotkeys: Option<HotkeyController>,
    last_frame: Instant,
    config_dirty: bool,
    last_save: Instant,
}

impl TeleprompterApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load();

        // Dark visual base so widgets look crisp on the grey background.
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = ui::grey_bg(config.effective_bg_alpha());
        visuals.panel_fill = egui::Color32::TRANSPARENT;
        cc.egui_ctx.set_visuals(visuals);

        let hwnd = cc
            .window_handle()
            .ok()
            .and_then(|wh| win_stealth::extract_hwnd(wh.as_raw()));

        // Sync initial Always-on-Top level with saved config.
        cc.egui_ctx.send_viewport_cmd(ViewportCommand::WindowLevel(
            if config.always_on_top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            },
        ));

        let hotkeys = HotkeyController::try_new().ok();

        Self {
            config,
            scroll: ScrollState::default(),
            is_editing: false,
            hwnd,
            stealth_applied: false,
            stealth_error: None,
            hotkeys,
            last_frame: Instant::now(),
            config_dirty: false,
            last_save: Instant::now(),
        }
    }

    fn apply_stealth(&mut self) {
        if let Some(h) = self.hwnd {
            match win_stealth::set_capture_excluded(h, self.config.stealth_enabled) {
                Ok(()) => {
                    self.stealth_error = None;
                    self.stealth_applied = true;
                }
                Err(err) => {
                    self.stealth_error = Some(err);
                    self.stealth_applied = false;
                }
            }
        }
    }

    fn apply_pin(&self, ctx: &egui::Context) {
        let level = if self.config.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        };
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
    }

    fn process_global_hotkeys(&mut self) {
        let Some(ref controller) = self.hotkeys else {
            return;
        };
        for action in controller.poll() {
            match action {
                HotkeyAction::TogglePlay => {
                    if !self.is_editing {
                        self.scroll.is_playing = !self.scroll.is_playing;
                    }
                }
                HotkeyAction::SpeedUp => {
                    self.config.adjust_speed(10.0);
                    self.config_dirty = true;
                }
                HotkeyAction::SpeedDown => {
                    self.config.adjust_speed(-10.0);
                    self.config_dirty = true;
                }
                HotkeyAction::Reset => {
                    self.scroll.mark_reset();
                }
            }
        }
    }

    fn process_local_shortcuts(&mut self, ctx: &egui::Context) {
        if self.is_editing {
            return;
        }
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Space) {
                self.scroll.is_playing = !self.scroll.is_playing;
            }
            if i.key_pressed(egui::Key::ArrowUp) {
                self.config.adjust_speed(10.0);
                self.config_dirty = true;
            }
            if i.key_pressed(egui::Key::ArrowDown) {
                self.config.adjust_speed(-10.0);
                self.config_dirty = true;
            }
            if i.key_pressed(egui::Key::R) {
                self.scroll.mark_reset();
            }
        });
    }
}

impl eframe::App for TeleprompterApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.hwnd.is_none() {
            self.hwnd = frame
                .window_handle()
                .ok()
                .and_then(|wh| win_stealth::extract_hwnd(wh.as_raw()));
        }
        if !self.stealth_applied && self.hwnd.is_some() {
            self.apply_stealth();
        }

        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;

        self.process_global_hotkeys();
        self.process_local_shortcuts(ctx);

        // Top bar (draggable, Pin, Stealth, Transparent toggle, Edit/Prompter, Min/Close)
        let top_actions = ui::top_bar::show_top_bar(
            ctx,
            &mut self.config,
            self.is_editing,
            self.stealth_error.as_deref(),
        );
        if top_actions.stealth_toggled {
            self.apply_stealth();
        }
        if top_actions.pin_toggled {
            self.apply_pin(ctx);
        }
        if top_actions.mode_toggled {
            self.is_editing = !self.is_editing;
            if self.is_editing {
                self.scroll.is_playing = false;
            } else {
                self.scroll.mark_reset();
            }
        }
        if top_actions.config_changed {
            self.config_dirty = true;
        }

        // Bottom controls (only in prompter mode)
        if !self.is_editing {
            let ctrl = ui::controls::show_controls(
                ctx,
                &mut self.config,
                &mut self.scroll,
                self.hotkeys.is_some(),
            );
            if ctrl.direction_changed || ctrl.reset_requested {
                self.scroll.mark_reset();
            }
            if ctrl.config_changed {
                self.config_dirty = true;
            }
        }

        // Center area: either Editor or 4-way Scrolling Viewport
        if self.is_editing {
            let ed = ui::editor::show_editor(ctx, &mut self.config);
            if ed.text_changed {
                self.config_dirty = true;
            }
            if ed.finish_editing {
                self.is_editing = false;
                self.scroll.mark_reset();
            }
        } else {
            ui::viewport::show_viewport(ctx, &self.config, &mut self.scroll, dt);
        }

        // Frameless 8-way resize handles
        let show_grip = !self.scroll.is_playing || ctx.input(|i| i.pointer.hover_pos().is_some());
        ui::handle_window_resize(ctx, ctx.screen_rect(), show_grip);

        // Debounced config auto-save
        if self.config_dirty && now.duration_since(self.last_save) >= Duration::from_millis(600) {
            self.config.save();
            self.config_dirty = false;
            self.last_save = now;
        }

        // Keep 60 FPS animation while playing, or lightweight 10 Hz poll for global hotkeys when paused.
        if self.scroll.is_playing && !self.is_editing {
            ctx.request_repaint();
        } else if self.hotkeys.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.config_dirty {
            self.config.save();
        }
    }
}
