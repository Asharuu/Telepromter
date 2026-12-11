use raw_window_handle::RawWindowHandle;

/// Extracts a raw Win32 HWND value as `isize` from a `RawWindowHandle`.
pub fn extract_hwnd(handle: RawWindowHandle) -> Option<isize> {
    match handle {
        RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
        _ => None,
    }
}

/// Applies or removes Windows capture exclusion (`WDA_EXCLUDEFROMCAPTURE`) on the given HWND.
///
/// On Windows 10 (2004+) and Windows 11, `WDA_EXCLUDEFROMCAPTURE` hides the window from
/// OBS Studio (Display Capture / Window Capture), Zoom, Teams, Discord, and Snipping Tool
/// while remaining 100% visible on the user's physical display.
#[cfg(windows)]
pub fn set_capture_excluded(hwnd: isize, excluded: bool) -> Result<(), String> {
    use windows_sys::Win32::Foundation::{GetLastError, HWND};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowDisplayAffinity, SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
    };

    if hwnd == 0 {
        return Err("Invalid null HWND".to_string());
    }

    let target = if excluded {
        WDA_EXCLUDEFROMCAPTURE
    } else {
        WDA_NONE
    };

    // SAFETY: `hwnd` is a valid top-level Win32 window handle owned by this process,
    // and `target` is a documented Win32 WINDOW_DISPLAY_AFFINITY constant.
    let ok = unsafe { SetWindowDisplayAffinity(hwnd as HWND, target) };
    if ok == 0 {
        // SAFETY: Reading thread-local Win32 error code immediately after failed API call.
        let err = unsafe { GetLastError() };
        return Err(format!(
            "SetWindowDisplayAffinity(excluded={excluded}) gagal (Win32 error {err})"
        ));
    }

    // Verify the affinity actually took effect.
    let mut actual: u32 = 0;
    // SAFETY: `hwnd` is valid and `actual` is a valid mutable u32 pointer.
    let check_ok = unsafe { GetWindowDisplayAffinity(hwnd as HWND, &mut actual) };
    if check_ok != 0 && actual == target {
        Ok(())
    } else {
        Err(format!(
            "Window display affinity tidak sesuai (expected 0x{target:X}, actual 0x{actual:X})"
        ))
    }
}

#[cfg(not(windows))]
pub fn set_capture_excluded(_hwnd: isize, _excluded: bool) -> Result<(), String> {
    Err("Stealth mode (WDA_EXCLUDEFROMCAPTURE) hanya didukung di Windows".to_string())
}
