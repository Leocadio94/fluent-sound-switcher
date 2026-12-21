//! Shared helpers for the transparent, always-on-top auxiliary windows
//! (`overlay`, `banner`, `flyout`).
//!
//! They used to duplicate both the extended-window-style call and the
//! positioning math, and the positioning only ever looked at the primary
//! monitor — with a hardcoded 1920x1080 fallback. On a multi-monitor setup the
//! mute indicator and the switch banner landed on the wrong screen, which for
//! this app is the whole point: they exist to be visible over the fullscreen
//! game the user is actually looking at.

use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, LogicalPosition, Monitor, WebviewWindow};

/// How long an aux window stays up while its exit animation plays; the
/// frontend's is 150 ms (`durationFast`).
pub const EXIT_MS: u64 = 160;

/// Tells the window to play its exit animation, waits for it, then hides it.
///
/// `current` says whether nothing newer has been shown since: a window that was
/// shown again meanwhile must not be hidden under the user. `after_hide` runs
/// only when the window really was hidden.
pub fn hide_animated(
    window: &WebviewWindow,
    leave_event: &'static str,
    current: impl Fn() -> bool + Send + 'static,
    after_hide: impl FnOnce() + Send + 'static,
) {
    let window = window.clone();
    thread::spawn(move || {
        let _ = window.emit(leave_event, ());
        thread::sleep(Duration::from_millis(EXIT_MS));
        if current() {
            let _ = window.hide();
            after_hide();
        }
    });
}

/// Which monitor the aux windows should appear on (config `overlayMonitor`).
pub const MONITOR_CURSOR: &str = "cursor";
pub const MONITOR_PRIMARY: &str = "primary";
pub const MONITOR_FOREGROUND: &str = "foreground";

/// A monitor's work area (taskbar excluded) in physical pixels, plus the scale
/// factor needed to talk to Tauri's logical positioning.
pub struct WorkArea {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub scale: f64,
}

impl WorkArea {
    /// The same rect in logical pixels: `(left, top, right, bottom)`.
    pub fn logical(&self) -> (f64, f64, f64, f64) {
        (
            self.left / self.scale,
            self.top / self.scale,
            self.right / self.scale,
            self.bottom / self.scale,
        )
    }
}

/// Resolves the work area of the monitor to place an aux window on, following
/// the user's preference. Falls back to the primary monitor, and returns `None`
/// only when Windows reports no monitor at all — in which case the caller
/// leaves the window where it is rather than guessing coordinates.
pub fn work_area(app: &AppHandle, preference: &str) -> Option<WorkArea> {
    let monitor = resolve_monitor(app, preference).or_else(|| {
        log::debug!("monitor preference '{preference}' unresolved; using the primary monitor");
        app.primary_monitor().ok().flatten()
    })?;

    Some(area_of(&monitor))
}

/// The work area of the monitor holding a physical screen point, e.g. where a
/// tray icon was clicked. Falls back to the primary monitor.
pub fn work_area_at(app: &AppHandle, x: f64, y: f64) -> Option<WorkArea> {
    let monitor = app
        .monitor_from_point(x, y)
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten())?;
    Some(area_of(&monitor))
}

fn area_of(monitor: &Monitor) -> WorkArea {
    let area = monitor.work_area();
    WorkArea {
        left: area.position.x as f64,
        top: area.position.y as f64,
        right: area.position.x as f64 + area.size.width as f64,
        bottom: area.position.y as f64 + area.size.height as f64,
        scale: monitor.scale_factor(),
    }
}

fn resolve_monitor(app: &AppHandle, preference: &str) -> Option<Monitor> {
    match preference {
        MONITOR_PRIMARY => app.primary_monitor().ok().flatten(),
        MONITOR_FOREGROUND => {
            let (x, y) = foreground_center()?;
            app.monitor_from_point(x, y).ok().flatten()
        }
        // `cursor` is the default: the mouse is the cheapest proxy for the
        // screen the user is currently looking at.
        _ => {
            let position = app.cursor_position().ok()?;
            app.monitor_from_point(position.x, position.y)
                .ok()
                .flatten()
        }
    }
}

/// Centre of the foreground window, in physical screen coordinates.
#[cfg(windows)]
fn foreground_center() -> Option<(f64, f64)> {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect};

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect).ok()?;
        Some((
            (rect.left as f64 + rect.right as f64) / 2.0,
            (rect.top as f64 + rect.bottom as f64) / 2.0,
        ))
    }
}

#[cfg(not(windows))]
fn foreground_center() -> Option<(f64, f64)> {
    None
}

/// Places a fixed-size aux window at one of the six named anchors of the target
/// monitor's work area. `pos` uses the config vocabulary shared by the mute
/// overlay and the banner (`topCenter`, `bottomRight`, …).
pub fn anchor(
    app: &AppHandle,
    window: &WebviewWindow,
    pos: &str,
    width: f64,
    height: f64,
    margin: f64,
) {
    let preference = crate::config::overlay_monitor(app);
    let Some(area) = work_area(app, &preference) else {
        log::warn!("no monitor resolved; leaving the aux window where it is");
        return;
    };
    let (x, y) = anchor_point(area.logical(), pos, width, height, margin);

    if let Err(e) = window.set_position(LogicalPosition::new(x, y)) {
        log::warn!("could not position the aux window: {e}");
    }
}

/// The anchor maths, split out so it can be tested without a window.
///
/// `area` is `(left, top, right, bottom)` in logical pixels. Note that a
/// secondary monitor can sit at negative coordinates (it is common for one to
/// be placed above the primary), which is exactly what the old primary-only
/// code got wrong: it assumed the origin was 0,0.
fn anchor_point(
    area: (f64, f64, f64, f64),
    pos: &str,
    width: f64,
    height: f64,
    margin: f64,
) -> (f64, f64) {
    let (left, top, right, bottom) = area;

    let x = if pos.contains("Left") {
        left + margin
    } else if pos.contains("Right") {
        right - width - margin
    } else {
        left + (right - left - width) / 2.0
    };
    // The work area already excludes the taskbar, so a plain margin is enough
    // at the bottom — the old code padded by 3x the margin to clear it.
    let y = if pos.starts_with("top") {
        top + margin * 2.0
    } else {
        bottom - height - margin
    };

    (x, y)
}

/// Makes a window never take focus and stay out of the taskbar/alt-tab list.
/// Combined with `always_on_top` + `set_ignore_cursor_events`, this is what
/// lets the overlay render over fullscreen games.
#[cfg(windows)]
pub fn apply_overlay_exstyle(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };
    let Ok(raw) = window.hwnd() else {
        log::warn!("no HWND for the aux window; cannot apply the overlay style");
        return;
    };
    // `hwnd()` hands back a `windows` 0.61 HWND; rebuild it as our 0.58 one.
    let hwnd = HWND(raw.0);
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let ex = ex | (WS_EX_NOACTIVATE.0 as isize) | (WS_EX_TOOLWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
    }
}

#[cfg(not(windows))]
pub fn apply_overlay_exstyle(_window: &WebviewWindow) {}

/// `(left, top, right, bottom)` in physical screen pixels.
type Edges = (i32, i32, i32, i32);

/// Moves and sizes a window in one step so that its *client area* lands on
/// `target`.
///
/// `set_size` followed by `set_position` is two visible steps, and an undecorated
/// window with a system shadow carries a hidden frame that shifts both.
/// @see docs/janela-material.md
#[cfg(windows)]
pub fn set_client_rect(window: &WebviewWindow, target: Edges) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};

    let Ok(raw) = window.hwnd() else {
        log::warn!("no HWND for the aux window; cannot place it");
        return;
    };
    let hwnd = HWND(raw.0);
    // Twice: landing on a monitor with another DPI makes Windows rescale the
    // window, and only the second call sticks.
    for _ in 0..2 {
        let Some((outer, client)) = window_edges(hwnd) else {
            log::warn!("could not read the aux window's rectangle");
            return;
        };
        if client == target {
            return;
        }
        let (left, top, right, bottom) = outer_edges(target, outer, client);
        // SAFETY: plain call on a window that lives as long as the process.
        let placed = unsafe {
            SetWindowPos(
                hwnd,
                None,
                left,
                top,
                right - left,
                bottom - top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
        if let Err(e) = placed {
            log::warn!("could not place the aux window: {e}");
            return;
        }
    }
}

#[cfg(not(windows))]
pub fn set_client_rect(_window: &WebviewWindow, _target: Edges) {}

/// The window's outer and client rectangles, both in screen pixels.
#[cfg(windows)]
fn window_edges(hwnd: windows::Win32::Foundation::HWND) -> Option<(Edges, Edges)> {
    use windows::Win32::Foundation::{POINT, RECT};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetWindowRect};

    let (mut outer, mut client, mut origin) = (RECT::default(), RECT::default(), POINT::default());
    // SAFETY: the out-pointers are live locals of the right types.
    unsafe {
        GetWindowRect(hwnd, &mut outer).ok()?;
        GetClientRect(hwnd, &mut client).ok()?;
        ClientToScreen(hwnd, &mut origin).ok().ok()?;
    }
    Some((
        (outer.left, outer.top, outer.right, outer.bottom),
        (
            origin.x,
            origin.y,
            origin.x + client.right,
            origin.y + client.bottom,
        ),
    ))
}

/// The outer rectangle that puts the client area on `target`, given the frame
/// the window has right now.
fn outer_edges(target: Edges, outer: Edges, client: Edges) -> Edges {
    (
        target.0 - (client.0 - outer.0),
        target.1 - (client.1 - outer.1),
        target.2 + (outer.2 - client.2),
        target.3 + (outer.3 - client.3),
    )
}

/// Asks DWM for the Windows 11 rounded corners on an undecorated window. An
/// Acrylic backdrop fills the whole window rectangle and ignores the page's
/// `border-radius`, so the corners have to come from the system.
#[cfg(windows)]
pub fn round_corners(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
        DWM_WINDOW_CORNER_PREFERENCE,
    };
    let Ok(raw) = window.hwnd() else {
        log::warn!("no HWND for the aux window; cannot round its corners");
        return;
    };
    let preference = DWMWCP_ROUND;
    // SAFETY: the pointer and size describe a live DWM_WINDOW_CORNER_PREFERENCE.
    let result = unsafe {
        DwmSetWindowAttribute(
            HWND(raw.0),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            std::ptr::from_ref(&preference).cast(),
            std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        )
    };
    if let Err(e) = result {
        log::warn!("could not round the window corners: {e}");
    }
}

#[cfg(not(windows))]
pub fn round_corners(_window: &WebviewWindow) {}

/// Re-inserts a window into the topmost band by calling `SetWindowPos(HWND_TOPMOST)`
/// on its real HWND.
///
/// Do **not** use `WebviewWindow::set_always_on_top(true)` to recover the topmost
/// state after a session unlock: tao only calls `SetWindowPos` when its internal
/// `ALWAYS_ON_TOP` flag *flips* (see `tao`'s `WindowFlags::apply_diff`), so with
/// the flag already true — every aux window sets it at startup — a second call
/// is a silent no-op. When the OS pulls the window out of the topmost band on
/// resume it leaves the flag untouched, and the flag-based call "succeeds" while
/// the window is still below everything. This writes the band directly and is
/// idempotent, so it always re-asserts.
#[cfg(windows)]
pub fn reassert_topmost(window: &WebviewWindow) {
    let Ok(raw) = window.hwnd() else {
        log::warn!("no HWND for the aux window; cannot re-assert topmost");
        return;
    };
    // `hwnd()` hands back a `windows` 0.61 HWND; rebuild it as our 0.58 one.
    reassert_topmost_hwnd(windows::Win32::Foundation::HWND(raw.0));
}

/// The same band re-assertion for a caller that already holds a raw HWND — the
/// show-desktop guard (`shell.rs`) reaches the overlay through a WinEvent
/// callback, which only carries the handle.
#[cfg(windows)]
pub fn reassert_topmost_hwnd(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

#[cfg(not(windows))]
pub fn reassert_topmost(_window: &WebviewWindow) {}

#[cfg(test)]
mod tests {
    use super::{anchor_point, outer_edges};

    /// The primary monitor of a real dual-screen setup: 2560x1440 with a 66px
    /// taskbar.
    const PRIMARY: (f64, f64, f64, f64) = (0.0, 0.0, 2560.0, 1374.0);

    /// The secondary monitor of that same setup: 1920x1080 sitting *above* the
    /// primary and offset horizontally, so both coordinates are unlike the
    /// primary's and the top is negative.
    const SECONDARY: (f64, f64, f64, f64) = (313.0, -1080.0, 2233.0, 0.0);

    const WIDTH: f64 = 240.0;
    const HEIGHT: f64 = 72.0;
    const MARGIN: f64 = 24.0;

    #[test]
    fn centers_horizontally_on_the_primary_monitor() {
        let (x, _) = anchor_point(PRIMARY, "bottomCenter", WIDTH, HEIGHT, MARGIN);
        assert_eq!(x, (2560.0 - 240.0) / 2.0);
    }

    #[test]
    fn keeps_clear_of_the_taskbar_at_the_bottom() {
        let (_, y) = anchor_point(PRIMARY, "bottomCenter", WIDTH, HEIGHT, MARGIN);
        // Inside the work area, which already excludes the taskbar.
        assert_eq!(y, 1374.0 - 72.0 - 24.0);
        assert!(y + HEIGHT <= PRIMARY.3);
    }

    #[test]
    fn follows_a_secondary_monitor_at_negative_coordinates() {
        // Every anchor has to land inside the secondary monitor's bounds; the
        // old code produced primary-relative coordinates here.
        for pos in [
            "topLeft",
            "topCenter",
            "topRight",
            "bottomLeft",
            "bottomCenter",
            "bottomRight",
        ] {
            let (x, y) = anchor_point(SECONDARY, pos, WIDTH, HEIGHT, MARGIN);
            assert!(
                x >= SECONDARY.0 && x + WIDTH <= SECONDARY.2,
                "{pos}: x={x} outside [{}, {}]",
                SECONDARY.0,
                SECONDARY.2
            );
            assert!(
                y >= SECONDARY.1 && y + HEIGHT <= SECONDARY.3,
                "{pos}: y={y} outside [{}, {}]",
                SECONDARY.1,
                SECONDARY.3
            );
        }
    }

    #[test]
    fn the_hidden_frame_is_added_around_the_client_area() {
        // The frame measured on an undecorated window with a system shadow.
        let outer = (100, 100, 436, 341);
        let client = (108, 101, 428, 333);
        assert_eq!(
            outer_edges((500, 600, 820, 832), outer, client),
            (492, 599, 828, 840)
        );
    }

    #[test]
    fn a_frameless_window_is_placed_as_is() {
        let rect = (0, 0, 300, 220);
        assert_eq!(outer_edges(SECONDARY_RECT, rect, rect), SECONDARY_RECT);
    }

    /// Negative coordinates, as on a monitor above the primary.
    const SECONDARY_RECT: (i32, i32, i32, i32) = (313, -1080, 613, -860);

    #[test]
    fn left_and_right_anchors_hug_their_edges() {
        let (left_x, _) = anchor_point(SECONDARY, "topLeft", WIDTH, HEIGHT, MARGIN);
        let (right_x, _) = anchor_point(SECONDARY, "topRight", WIDTH, HEIGHT, MARGIN);
        assert_eq!(left_x, 313.0 + MARGIN);
        assert_eq!(right_x, 2233.0 - WIDTH - MARGIN);
    }
}
