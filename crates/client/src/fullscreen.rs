//! Fullscreen (Settings > Video > Fullscreen), and Fullscreen windowed (a
//! normal, movable window as big as the screen's work area; owner,
//! 2026-11-29).
//!
//! On Windows the game fills the screen with a borderless window that is
//! one pixel taller than the monitor (owner, 2026-11-29: NVIDIA's recorder
//! captured only a black screen). A borderless window exactly the size of
//! the monitor is taken over by the graphics driver as "exclusive"
//! fullscreen, which screen recorders can't see; one extra pixel (off the
//! bottom of the screen, never seen) keeps it an ordinary window that
//! recorders, overlays and Alt+Tab handle normally. Elsewhere the windowing
//! library's own fullscreen is used.

#[cfg(windows)]
mod imp {
    use std::cell::Cell;
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumThreadWindows, GetWindowLongPtrW, GetWindowRect, IsWindowVisible, SetWindowLongPtrW,
        SetWindowPos, GWL_STYLE, HWND_TOP, SWP_FRAMECHANGED, WS_POPUP, WS_VISIBLE,
    };

    thread_local! {
        /// The window's style and place before going fullscreen.
        static SAVED: Cell<Option<(isize, RECT)>> = const { Cell::new(None) };
        /// The window's place before "Fullscreen windowed".
        static SAVED_FILL: Cell<Option<RECT>> = const { Cell::new(None) };
    }

    /// Fullscreen windowed: the window (frame and title bar included)
    /// fills the monitor's work area (the screen above the taskbar) and
    /// stays an ordinary window that can be moved. Off: back to where it
    /// was.
    pub fn fill(on: bool) {
        let Some(hwnd) = window() else { return };
        unsafe {
            if on {
                if SAVED_FILL.with(|s| s.get()).is_none() {
                    let mut rect: RECT = std::mem::zeroed();
                    GetWindowRect(hwnd, &mut rect);
                    SAVED_FILL.with(|s| s.set(Some(rect)));
                }
                let mut info: MONITORINFO = std::mem::zeroed();
                info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                if GetMonitorInfoW(monitor, &mut info) == 0 {
                    return;
                }
                let w = info.rcWork;
                SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    w.left,
                    w.top,
                    w.right - w.left,
                    w.bottom - w.top,
                    SWP_FRAMECHANGED,
                );
            } else if let Some(r) = SAVED_FILL.with(|s| s.take()) {
                SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_FRAMECHANGED,
                );
            }
        }
    }

    unsafe extern "system" fn first_visible(hwnd: HWND, found: LPARAM) -> BOOL {
        if IsWindowVisible(hwnd) != 0 {
            *(found as *mut HWND) = hwnd;
            return 0; // stop
        }
        1
    }

    /// The game's window (it belongs to this thread).
    fn window() -> Option<HWND> {
        let mut found: HWND = std::ptr::null_mut();
        unsafe {
            EnumThreadWindows(
                GetCurrentThreadId(),
                Some(first_visible),
                &mut found as *mut HWND as LPARAM,
            );
        }
        (!found.is_null()).then_some(found)
    }

    pub fn set(on: bool) {
        let Some(hwnd) = window() else {
            macroquad::window::set_fullscreen(on);
            return;
        };
        unsafe {
            if on {
                if SAVED.with(|s| s.get()).is_none() {
                    let mut rect: RECT = std::mem::zeroed();
                    GetWindowRect(hwnd, &mut rect);
                    let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
                    SAVED.with(|s| s.set(Some((style, rect))));
                }
                let mut info: MONITORINFO = std::mem::zeroed();
                info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                if GetMonitorInfoW(monitor, &mut info) == 0 {
                    macroquad::window::set_fullscreen(true);
                    return;
                }
                let m = info.rcMonitor;
                SetWindowLongPtrW(hwnd, GWL_STYLE, (WS_POPUP | WS_VISIBLE) as isize);
                SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    m.left,
                    m.top,
                    m.right - m.left,
                    m.bottom - m.top + 1,
                    SWP_FRAMECHANGED,
                );
            } else if let Some((style, r)) = SAVED.with(|s| s.take()) {
                SetWindowLongPtrW(hwnd, GWL_STYLE, style);
                SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_FRAMECHANGED,
                );
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn set(on: bool) {
        macroquad::window::set_fullscreen(on);
    }

    /// Fullscreen windowed is a Windows feature for now; elsewhere the
    /// window manager's own maximise does the same job.
    pub fn fill(_on: bool) {}
}

/// Switch fullscreen on or off.
pub fn set(on: bool) {
    imp::set(on);
}

/// Switch "Fullscreen windowed" on or off.
pub fn fill(on: bool) {
    imp::fill(on);
}
