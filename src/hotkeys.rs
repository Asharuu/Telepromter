use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    TogglePlay,
    SpeedUp,
    SpeedDown,
    Reset,
}

/// Registers system-wide shortcuts so the user can control the teleprompter
/// while PowerPoint (or any other presentation app) stays focused.
pub struct HotkeyController {
    _manager: GlobalHotKeyManager,
    id_toggle: u32,
    id_faster: u32,
    id_slower: u32,
    id_reset: u32,
}

impl HotkeyController {
    pub fn try_new() -> Result<Self, String> {
        let manager = GlobalHotKeyManager::new()
            .map_err(|e| format!("Gagal inisialisasi global hotkey manager: {e}"))?;

        let mods = Modifiers::CONTROL | Modifiers::ALT;
        let hk_toggle = HotKey::new(Some(mods), Code::Space);
        let hk_faster = HotKey::new(Some(mods), Code::ArrowUp);
        let hk_slower = HotKey::new(Some(mods), Code::ArrowDown);
        let hk_reset = HotKey::new(Some(mods), Code::KeyR);

        // Register each hotkey best-effort so one conflicting shortcut does not break the rest.
        let _ = manager.register(hk_toggle);
        let _ = manager.register(hk_faster);
        let _ = manager.register(hk_slower);
        let _ = manager.register(hk_reset);

        Ok(Self {
            _manager: manager,
            id_toggle: hk_toggle.id(),
            id_faster: hk_faster.id(),
            id_slower: hk_slower.id(),
            id_reset: hk_reset.id(),
        })
    }

    /// Drains all pending pressed global hotkey events.
    pub fn poll(&self) -> Vec<HotkeyAction> {
        let mut actions = Vec::new();
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.state != HotKeyState::Pressed {
                continue;
            }
            if event.id == self.id_toggle {
                actions.push(HotkeyAction::TogglePlay);
            } else if event.id == self.id_faster {
                actions.push(HotkeyAction::SpeedUp);
            } else if event.id == self.id_slower {
                actions.push(HotkeyAction::SpeedDown);
            } else if event.id == self.id_reset {
                actions.push(HotkeyAction::Reset);
            }
        }
        actions
    }
}
