//! The tray flyout: a small, focusable, always-on-top window anchored above the
//! taskbar so it stays usable in fullscreen apps, dismissed on blur.
//!
//! It shows two faces in the one window, like the overlay does: the quick-switch
//! device list (left-click, bottom-right corner) and the right-click menu, drawn
//! as a Fluent menu next to the cursor instead of the native Win32 one. A fifth
//! WebView2 for the menu was not worth it.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use serde::Serialize;
use tauri::window::{Effect, EffectsBuilder};
use tauri::{AppHandle, Emitter, Manager, Theme, WebviewWindow};

use crate::auxwin;
use crate::tray::MenuEntry;

pub const FLYOUT_LABEL: &str = "flyout";

/// The width of the Windows 11 quick settings; narrower cut long device names.
const WIDTH: f64 = 360.0;
/// Wide enough for "Mutar/desmutar microfone" beside the shortcut chip on one
/// line; at 260 it wrapped.
const MENU_WIDTH: f64 = 320.0;
const MARGIN: f64 = 12.0;
const DEFAULT_HEIGHT: f64 = 220.0;
const MIN_HEIGHT: f64 = 64.0;

/// How long an open waits for the page to report its height before showing the
/// window at the last known one. The page normally answers within a few frames.
const LAYOUT_TIMEOUT: Duration = Duration::from_millis(150);

/// Where the window sits.
#[derive(Clone, Copy)]
enum Anchor {
    /// Bottom-right corner of the work area (the device list).
    Corner,
    /// Beside the point that was clicked, physical pixels (the menu).
    Cursor(f64, f64),
}

static ANCHOR: Mutex<Anchor> = Mutex::new(Anchor::Corner);

/// Last height each face reported, for an open the page does not answer in time.
static CORNER_HEIGHT: Mutex<f64> = Mutex::new(DEFAULT_HEIGHT);
static MENU_HEIGHT: Mutex<f64> = Mutex::new(DEFAULT_HEIGHT);

/// Number of the current open. The page echoes it with every height, so a report
/// from the face the window already left is told apart and dropped.
static OPENED: AtomicU64 = AtomicU64::new(0);

/// The newest open whose height has arrived.
static LAID_OUT: Mutex<u64> = Mutex::new(0);
static LAID_OUT_CHANGED: Condvar = Condvar::new();

/// What the frontend should draw. Sent on every open: the webview is suspended
/// while hidden and cannot tell which face it was left showing.
///
/// `flush` means the window is the card: with Acrylic the system paints the
/// backdrop, the corners and the shadow, so the page drops its own margin,
/// shadow and fill. `width` is the window's width for this face: the page lays out
/// at it while the hidden window may still have the other face's.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum View<'a> {
    Devices {
        opened: u64,
        width: f64,
        flush: bool,
    },
    Menu {
        opened: u64,
        width: f64,
        items: &'a [MenuEntry],
        flush: bool,
    },
}

/// The user asked for Acrylic on the floating menus (`floatingAcrylic`).
static ACRYLIC_REQUESTED: AtomicBool = AtomicBool::new(false);

/// What the window is styled as right now, so an open only touches DWM when the
/// answer changed.
static ACRYLIC_APPLIED: AtomicBool = AtomicBool::new(false);

/// The theme pinned on the window while Acrylic is on ("system" when none).
static PINNED_THEME: Mutex<String> = Mutex::new(String::new());

/// Turns Acrylic on or off; the window restyles itself on its next open.
pub fn set_acrylic(enabled: bool) {
    ACRYLIC_REQUESTED.store(enabled, Ordering::SeqCst);
}

/// Requested, and this Windows can draw it. Below build 22621 the flyout stays
/// the solid card it has always been.
fn acrylic_active() -> bool {
    ACRYLIC_REQUESTED.load(Ordering::SeqCst) && crate::material::supports_acrylic()
}

/// Bumped by every show and every dismissal, so a dismissal still waiting out
/// its exit animation cannot hide a window that was opened again meanwhile (a
/// click on the tray icon right after the blur does exactly that).
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// A dismissal is waiting out its exit animation. The window is still visible
/// then, but it no longer counts as open: a second blur must not restart the
/// exit, and a tray click must reopen it instead of closing it again.
static DISMISSING: AtomicBool = AtomicBool::new(false);

/// Hides the window after its exit animation.
fn dismiss(window: &WebviewWindow) {
    if !window.is_visible().unwrap_or(false) || DISMISSING.swap(true, Ordering::SeqCst) {
        return;
    }
    // The system backdrop cannot fade with the content, so an exit animation
    // would leave an empty pane of glass behind: close at once instead.
    if ACRYLIC_APPLIED.load(Ordering::SeqCst) {
        GENERATION.fetch_add(1, Ordering::SeqCst);
        let _ = window.hide();
        DISMISSING.store(false, Ordering::SeqCst);
        return;
    }
    let mine = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    auxwin::hide_animated(
        window,
        "flyout-leave",
        move || GENERATION.load(Ordering::SeqCst) == mine,
        || DISMISSING.store(false, Ordering::SeqCst),
    );
}

fn anchor() -> Anchor {
    ANCHOR.lock().map_or(Anchor::Corner, |a| *a)
}

fn set_anchor(value: Anchor) {
    if let Ok(mut a) = ANCHOR.lock() {
        *a = value;
    }
}

fn width_for(anchor: Anchor) -> f64 {
    match anchor {
        Anchor::Corner => WIDTH,
        Anchor::Cursor(..) => MENU_WIDTH,
    }
}

/// One-time setup: keep it above everything, out of the taskbar/alt-tab, and
/// dismiss it when it loses focus.
pub fn configure(app: &AppHandle) {
    set_acrylic(crate::config::floating_acrylic(app));
    if let Some(window) = app.get_webview_window(FLYOUT_LABEL) {
        auxwin::reassert_topmost(&window);
        let _ = window.set_skip_taskbar(true);
        auxwin::apply_overlay_exstyle(&window);
        // Ahead of the first open, which would otherwise pay for the restyling.
        style_window(app, &window, acrylic_active());

        let blurred = window.clone();
        window.on_window_event(move |event| {
            if let tauri::WindowEvent::Focused(false) = event {
                dismiss(&blurred);
            }
        });
    }
}

/// Toggles the device list. When shown it is repositioned above the taskbar and
/// given focus so the blur handler can later dismiss it.
pub fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window(FLYOUT_LABEL) else {
        return;
    };
    if window.is_visible().unwrap_or(false) && !DISMISSING.load(Ordering::SeqCst) {
        dismiss(&window);
    } else {
        let flush = acrylic_active();
        let opened = begin_open(Anchor::Corner);
        let view = View::Devices {
            opened,
            width: WIDTH,
            flush,
        };
        if !open(app, &window, opened, &view, flush) {
            return;
        }
        // The webview is suspended while hidden and may have missed live
        // events, so re-push the current device + mute state on open.
        let _ = window.emit("device-changed", ());
        let _ = window.emit("mic-mute-changed", crate::mute::current(app));
        // Favorites and the flyout's own settings are edited in the main
        // window, which the suspended flyout cannot see; it re-reads them on
        // this.
        let _ = window.emit("flyout-opened", ());
    }
}

/// Opens the right-click menu beside `cursor` (physical pixels, as the tray
/// click event reports it). Always shows: a click on the icon while it is open
/// has already dismissed it through the blur handler.
pub fn show_menu(app: &AppHandle, cursor: (f64, f64)) {
    let Some(window) = app.get_webview_window(FLYOUT_LABEL) else {
        return;
    };
    let items = crate::tray::menu_entries(app);
    let flush = acrylic_active();
    let opened = begin_open(Anchor::Cursor(cursor.0, cursor.1));
    let view = View::Menu {
        opened,
        width: MENU_WIDTH,
        items: &items,
        flush,
    };
    open(app, &window, opened, &view, flush);
}

/// Starts a new open at `anchor` and returns its number.
fn begin_open(anchor: Anchor) -> u64 {
    set_anchor(anchor);
    OPENED.fetch_add(1, Ordering::SeqCst) + 1
}

/// Draws `view` while the window is still hidden and reveals it at its final
/// size. Windows animates the reveal, and resizing in the middle of that is what
/// made the first open stutter.
///
/// Blocks for up to `LAYOUT_TIMEOUT`, so never call it on the main thread, which
/// is the one that delivers the height. Returns false when a newer open took over.
/// @see docs/janela-material.md
fn open(app: &AppHandle, window: &WebviewWindow, opened: u64, view: &View, flush: bool) -> bool {
    let _ = window.emit("flyout-view", view);
    if !wait_for_layout(opened) {
        log::debug!("flyout: no height from the page in time; using the last one");
    }
    if OPENED.load(Ordering::SeqCst) != opened {
        return false;
    }
    present(app, window, flush);
    // Again, because a webview that was suspended may only take it once visible.
    let _ = window.emit("flyout-view", view);
    true
}

/// Waits for the page to report the height of `opened`; false on a timeout.
fn wait_for_layout(opened: u64) -> bool {
    let Ok(laid_out) = LAID_OUT.lock() else {
        return false;
    };
    LAID_OUT_CHANGED
        .wait_timeout_while(laid_out, LAYOUT_TIMEOUT, |latest| *latest < opened)
        .is_ok_and(|(_, wait)| !wait.timed_out())
}

/// Where the current face keeps its last height.
fn height_of(anchor: Anchor) -> &'static Mutex<f64> {
    match anchor {
        Anchor::Corner => &CORNER_HEIGHT,
        Anchor::Cursor(..) => &MENU_HEIGHT,
    }
}

/// Gives the window the look this open asks for: Acrylic with the system's own
/// corners and shadow, or the plain transparent window around a CSS card.
///
/// The backdrop reads light or dark from the window's theme, so the app's
/// preference is pinned on it while Acrylic is on and handed back to the system
/// when it goes off.
///
/// `acrylic` is decided once per open by the caller, the same value the page was
/// told: a setting flipped meanwhile must not leave the card and the window
/// disagreeing about who draws the chrome.
fn style_window(app: &AppHandle, window: &WebviewWindow, acrylic: bool) {
    if acrylic {
        let preference = crate::config::theme_preference(app);
        if let Ok(mut pinned) = PINNED_THEME.lock() {
            if *pinned != preference {
                let theme = match preference.as_str() {
                    "light" => Some(Theme::Light),
                    "dark" => Some(Theme::Dark),
                    _ => None,
                };
                // Remembered only once it took, so a failure is retried.
                if window.set_theme(theme).is_ok() {
                    *pinned = preference;
                }
            }
        }
    }
    if acrylic == ACRYLIC_APPLIED.swap(acrylic, Ordering::SeqCst) {
        return;
    }
    if acrylic {
        let _ = window.set_shadow(true);
        let _ = window.set_effects(EffectsBuilder::new().effect(Effect::Acrylic).build());
        auxwin::round_corners(window);
    } else {
        let _ = window.set_effects(None);
        let _ = window.set_shadow(false);
        let _ = window.set_theme(None);
        if let Ok(mut pinned) = PINNED_THEME.lock() {
            pinned.clear();
        }
    }
}

/// Sizes, positions and reveals the window, then takes focus.
fn present(app: &AppHandle, window: &WebviewWindow, acrylic: bool) {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    DISMISSING.store(false, Ordering::SeqCst);
    style_window(app, window, acrylic);
    place(app, window);
    let _ = window.show();
    let _ = window.set_focus();
    // Re-assert the band on every open: a session unlock can have dropped the
    // window out of it while it sat hidden, and a focused-but-not-topmost
    // window would sit below a fullscreen borderless game.
    auxwin::reassert_topmost(window);
}

/// Hides the flyout (used after a device or a menu entry is picked).
pub fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(FLYOUT_LABEL) {
        dismiss(&window);
    }
}

/// Re-asserts the flyout's window styles after the system wakes from sleep or a
/// session unlock.
///
/// It is deliberately not hidden: the user may have opened it right after the
/// resume, and a recovery pass must not dismiss it. Only the styles `configure`
/// sets once are re-applied.
pub fn recover(app: &AppHandle) {
    let Some(window) = app.get_webview_window(FLYOUT_LABEL) else {
        return;
    };
    auxwin::apply_overlay_exstyle(&window);
    auxwin::reassert_topmost(&window);
    let _ = window.set_skip_taskbar(true);
}

/// Resizes the flyout to its content height (logical px) and repositions it.
///
/// `opened` is the open the page drew that height for; an older one is a face the
/// window has already left, and must not resize it.
pub fn set_size(app: &AppHandle, height: f64, opened: u64) {
    let Some(window) = app.get_webview_window(FLYOUT_LABEL) else {
        return;
    };
    if opened != OPENED.load(Ordering::SeqCst) {
        return;
    }
    if let Ok(mut remembered) = height_of(anchor()).lock() {
        *remembered = height;
    }
    if let Ok(mut latest) = LAID_OUT.lock() {
        if *latest < opened {
            *latest = opened;
            LAID_OUT_CHANGED.notify_all();
        }
    }
    place(app, &window);
}

/// Sizes and positions the window on the monitor it is about to land on.
///
/// Both use that monitor's scale: the window's own is the one of wherever it
/// last was, which is the wrong DPI the first time it opens on another screen.
fn place(app: &AppHandle, window: &WebviewWindow) {
    let anchor = anchor();
    let height = height_of(anchor).lock().map_or(DEFAULT_HEIGHT, |h| *h);
    let area = match anchor {
        Anchor::Corner => auxwin::work_area(app, &crate::config::overlay_monitor(app)),
        // The menu belongs to the screen that holds the clicked tray icon,
        // whatever the user prefers for the floating windows, and that is the
        // click point: the cursor may have moved on by the time this runs.
        Anchor::Cursor(cx, cy) => auxwin::work_area_at(app, cx, cy),
    };
    let Some(area) = area else {
        log::warn!("no monitor resolved; leaving the flyout where it is");
        return;
    };
    let scale = area.scale;
    let bounds = (area.left, area.top, area.right, area.bottom);
    let size = (width_for(anchor) * scale, height.max(MIN_HEIGHT) * scale);
    let (x, y) = match anchor {
        Anchor::Corner => {
            let margin = MARGIN * scale;
            (
                (bounds.2 - size.0 - margin).max(bounds.0),
                (bounds.3 - size.1 - margin).max(bounds.1),
            )
        }
        Anchor::Cursor(cx, cy) => menu_origin((cx, cy), size, bounds),
    };
    let (left, top) = (x.round() as i32, y.round() as i32);
    let (width, height) = (size.0.round() as i32, size.1.round() as i32);
    auxwin::set_client_rect(window, (left, top, left + width, top + height));
}

/// Top-left corner for a menu of `size` opened at `cursor`, inside `bounds`
/// (`left, top, right, bottom`), all physical pixels.
///
/// It opens upwards from the click, stopping at the work area's edge so it lands
/// on top of the taskbar rather than behind it; with the taskbar on top there is
/// no room above, so it opens downwards instead. Near the right edge it opens
/// leftwards, which is where a tray icon usually is.
fn menu_origin(cursor: (f64, f64), size: (f64, f64), bounds: (f64, f64, f64, f64)) -> (f64, f64) {
    let (cx, cy) = cursor;
    let (w, h) = size;
    let (left, top, right, bottom) = bounds;
    let x = if cx + w > right { cx - w } else { cx };
    let above = cy.min(bottom) - h;
    let y = if above < top { cy.max(top) } else { above };
    (
        x.clamp(left, (right - w).max(left)),
        y.clamp(top, (bottom - h).max(top)),
    )
}

#[cfg(test)]
mod tests {
    use super::menu_origin;

    const AREA: (f64, f64, f64, f64) = (0.0, 0.0, 1920.0, 1040.0);
    const SIZE: (f64, f64) = (260.0, 230.0);

    #[test]
    fn opens_up_and_left_from_a_tray_icon_at_the_bottom_right() {
        // The click lands in the taskbar, below the work area.
        let (x, y) = menu_origin((1900.0, 1060.0), SIZE, AREA);
        assert_eq!((x, y), (1640.0, 810.0));
    }

    #[test]
    fn opens_to_the_right_when_there_is_room() {
        let (x, _) = menu_origin((400.0, 1060.0), SIZE, AREA);
        assert_eq!(x, 400.0);
    }

    #[test]
    fn opens_downwards_with_the_taskbar_on_top() {
        let area = (0.0, 40.0, 1920.0, 1080.0);
        let (_, y) = menu_origin((1900.0, 10.0), SIZE, area);
        assert_eq!(y, 40.0);
    }

    #[test]
    fn stays_inside_a_monitor_at_negative_coordinates() {
        let area = (-1920.0, 0.0, 0.0, 1040.0);
        let (x, y) = menu_origin((-10.0, 1060.0), SIZE, area);
        assert!(x >= area.0 && x + SIZE.0 <= area.2);
        assert!(y >= area.1 && y + SIZE.1 <= area.3);
    }

    #[test]
    fn a_menu_taller_than_the_screen_pins_to_the_top() {
        let (_, y) = menu_origin((100.0, 500.0), (260.0, 2000.0), AREA);
        assert_eq!(y, 0.0);
    }
}
