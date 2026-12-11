use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Four supported scrolling directions for the teleprompter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScrollDirection {
    /// Classic teleprompter: text scrolls upward (bottom -> top).
    BottomToTop,
    /// Reverse vertical: text scrolls downward (top -> bottom).
    TopToBottom,
    /// Classic news ticker: text scrolls leftward (right -> left).
    RightToLeft,
    /// Reverse horizontal: text scrolls rightward (left -> right).
    LeftToRight,
}

impl ScrollDirection {
    pub fn is_horizontal(self) -> bool {
        matches!(self, Self::RightToLeft | Self::LeftToRight)
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::BottomToTop => "↑ Naik",
            Self::TopToBottom => "↓ Turun",
            Self::RightToLeft => "← Kiri",
            Self::LeftToRight => "→ Kanan",
        }
    }

    pub fn all() -> [Self; 4] {
        [
            Self::BottomToTop,
            Self::TopToBottom,
            Self::RightToLeft,
            Self::LeftToRight,
        ]
    }
}

/// Persistent user configuration saved as JSON alongside the executable or in AppData.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppConfig {
    pub script_text: String,
    pub speed_px_per_sec: f32,
    pub font_size: f32,
    pub direction: ScrollDirection,
    /// Background opacity in range 0.0 (fully transparent) to 1.0 (solid grey).
    pub bg_opacity: f32,
    /// Quick toggle for full transparency (overrides opacity to 0.0 when true).
    pub is_transparent: bool,
    pub always_on_top: bool,
    pub stealth_enabled: bool,
    pub loop_scroll: bool,
    pub show_reading_guide: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            script_text: String::from(
                "Selamat datang di Stealth Teleprompter!\n\n\
                 Tekan tombol Play atau shortcut Ctrl+Alt+Space untuk mulai scrolling.\n\
                 Atur kecepatan pakai slider atau Ctrl+Alt+Up / Ctrl+Alt+Down.\n\n\
                 Jendela ini tidak akan terekam di OBS saat mode Stealth aktif (ON).\n\
                 Klik 'Edit' di atas untuk memasukkan naskah presentasi PowerPoint kamu.",
            ),
            speed_px_per_sec: 55.0,
            font_size: 28.0,
            direction: ScrollDirection::BottomToTop,
            bg_opacity: 0.88,
            is_transparent: false,
            always_on_top: true,
            stealth_enabled: true,
            loop_scroll: true,
            show_reading_guide: true,
        }
    }
}

impl AppConfig {
    pub const MIN_SPEED: f32 = 5.0;
    pub const MAX_SPEED: f32 = 400.0;
    pub const MIN_FONT: f32 = 14.0;
    pub const MAX_FONT: f32 = 72.0;

    /// Returns the effective background alpha (0..=255) for the grey base background.
    pub fn effective_bg_alpha(&self) -> u8 {
        if self.is_transparent {
            0
        } else {
            (self.bg_opacity.clamp(0.0, 1.0) * 255.0).round() as u8
        }
    }

    pub fn adjust_speed(&mut self, delta: f32) {
        self.speed_px_per_sec = (self.speed_px_per_sec + delta).clamp(Self::MIN_SPEED, Self::MAX_SPEED);
    }

    pub fn config_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let dir = PathBuf::from(appdata).join("StealthTeleprompter");
            return dir.join("config.json");
        }
        PathBuf::from("teleprompter_config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        match fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_stealth_and_pinned() {
        let cfg = AppConfig::default();
        assert!(cfg.always_on_top);
        assert!(cfg.stealth_enabled);
        assert!(!cfg.is_transparent);
        assert!(cfg.effective_bg_alpha() > 200);
    }

    #[test]
    fn transparent_toggle_overrides_alpha() {
        let mut cfg = AppConfig {
            bg_opacity: 0.9,
            is_transparent: false,
            ..Default::default()
        };
        assert_eq!(cfg.effective_bg_alpha(), 230);

        cfg.is_transparent = true;
        assert_eq!(cfg.effective_bg_alpha(), 0);
    }

    #[test]
    fn speed_clamping_works() {
        let mut cfg = AppConfig::default();
        cfg.adjust_speed(10_000.0);
        assert_eq!(cfg.speed_px_per_sec, AppConfig::MAX_SPEED);
        cfg.adjust_speed(-10_000.0);
        assert_eq!(cfg.speed_px_per_sec, AppConfig::MIN_SPEED);
    }

    #[test]
    fn json_roundtrip_and_fallback() {
        let cfg = AppConfig {
            direction: ScrollDirection::RightToLeft,
            speed_px_per_sec: 120.0,
            is_transparent: true,
            ..Default::default()
        };

        let json = serde_json::to_string(&cfg).expect("serialize");
        let parsed: AppConfig = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(cfg, parsed);

        let fallback: AppConfig = serde_json::from_str("{invalid json").unwrap_or_default();
        assert_eq!(fallback, AppConfig::default());
    }
}
