//! Tauri commands — the bridge invoked from the frontend.

use tauri::Manager;

use crate::audio::{self, AudioDevice};
use crate::config::{HotkeyConfig, MuteIndicator};
use crate::hotkeys::{self, HotkeyFailure};

/// Whether this run should keep the main window hidden in the tray (set at
/// startup: auto-launched at login with "start minimized" enabled).
pub struct StartHidden(pub bool);

/// Called by the main window's React root once it has rendered. The window is
/// created invisible so an auto-start at login never flashes on screen; this
/// reveals it at the first painted frame, unless we should stay in the tray.
#[tauri::command]
pub fn main_window_ready(app: tauri::AppHandle, hidden: tauri::State<'_, StartHidden>) {
    if hidden.0 {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Downloads and installs a pending update, then restarts the app. Triggered by
/// the "update available" bar in the main window.
#[tauri::command]
pub fn install_update(app: tauri::AppHandle) {
    crate::updater::install(&app);
}

/// The app's own version, straight from `tauri.conf.json` (single source of
/// truth — no duplication with package.json for the UI to get stale).
#[tauri::command]
pub fn get_app_version(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Explicit "check for updates" from the settings; non-silent, so a result —
/// including "you're up to date" — is reported.
#[tauri::command]
pub fn check_updates(app: tauri::AppHandle) {
    crate::updater::check(&app, false);
}

/// Returns all active input/output devices with the current defaults marked.
#[tauri::command]
pub fn list_audio_devices() -> Result<Vec<AudioDevice>, String> {
    audio::list_devices().map_err(|e| e.to_string())
}

/// Resolves endpoint ids that may no longer be listed (see
/// [`audio::ResolvedEndpoint`]); used to reconcile favorites whose id Windows
/// has replaced.
#[tauri::command]
pub async fn resolve_audio_endpoints(
    ids: Vec<String>,
) -> Result<Vec<audio::ResolvedEndpoint>, String> {
    tauri::async_runtime::spawn_blocking(move || audio::resolve_endpoints(&ids))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

/// Reports Bluetooth state in one shot: `available` is false when the machine
/// has no radio (the UI hides the feature entirely) and `devices` lists the
/// paired audio devices with their connection state. Runs on a blocking
/// thread: walking the paired device list can take a moment.
#[tauri::command]
pub async fn list_bluetooth_devices() -> Result<audio::bluetooth::BtSnapshot, String> {
    tauri::async_runtime::spawn_blocking(audio::bluetooth::list_devices)
        .await
        .map_err(|e| e.to_string())
}

/// Connects or disconnects the audio profiles of a paired Bluetooth device
/// (identified by MAC address). Runs on a blocking thread: establishing or
/// tearing down a profile can take seconds.
#[tauri::command]
pub async fn set_bluetooth_connect(mac: String, enabled: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || audio::bluetooth::set_connect(&mac, enabled))
        .await
        .map_err(|e| e.to_string())?
}

/// Switches the system default device to `device_id` (all roles). When `notify`
/// is set (hotkey/flyout switches), fires a device-change notification.
#[tauri::command]
pub fn set_default_audio_device(
    app: tauri::AppHandle,
    device_id: String,
    notify: bool,
) -> Result<(), String> {
    audio::set_default_device(&device_id).map_err(|e| e.to_string())?;
    if notify {
        match audio::list_devices() {
            Ok(devices) => match devices.iter().find(|d| d.id == device_id) {
                Some(device) => crate::notify::device_changed(&app, &device.name, device.direction),
                None => log::warn!("switched to {device_id} but it is not enumerable"),
            },
            Err(e) => log::warn!("could not enumerate devices to notify: {e}"),
        }
    }
    Ok(())
}

/// Triggers a sample notification so the user can preview their settings.
#[tauri::command]
pub fn preview_notification(app: tauri::AppHandle) {
    crate::notify::device_changed(&app, "Headset", "output");
}

/// Whether the app is registered to start with Windows.
#[tauri::command]
pub fn get_autostart(app: tauri::AppHandle) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

/// Enables/disables starting the app with Windows.
#[tauri::command]
pub fn set_autostart(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let manager = app.autolaunch();
    if enabled {
        manager.enable()
    } else {
        manager.disable()
    }
    .map_err(|e| e.to_string())
}

/// Toggles the default microphone mute, returning the new muted state. Updates
/// the tray icon and overlay too.
#[tauri::command]
pub fn toggle_mic_mute(app: tauri::AppHandle) -> Result<bool, String> {
    crate::mute::toggle_mic(&app).map_err(|e| e.to_string())
}

/// Re-applies the overlay with the given settings (passed directly to avoid
/// racing the store's async write).
#[tauri::command]
pub fn refresh_mute_indicator(
    app: tauri::AppHandle,
    indicator: MuteIndicator,
) -> Result<(), String> {
    crate::overlay::update_with(&app, crate::mute::current(&app), &indicator);
    Ok(())
}

/// Re-reads the mute indicator config and re-applies the overlay. Called from
/// the overlay window's mount fallback, covering the race where the WebView2
/// was still loading and missed both the `window.show()` and every re-emission.
#[tauri::command]
pub fn ensure_overlay_visible(app: tauri::AppHandle) -> Result<(), String> {
    let cfg = crate::config::mute_indicator(&app);
    crate::overlay::update_with(&app, crate::mute::current(&app), &cfg);
    Ok(())
}

/// Resizes the quick-switch flyout to fit its content (logical px height).
#[tauri::command]
pub fn set_flyout_size(app: tauri::AppHandle, height: f64, opened: u64) {
    crate::flyout::set_size(&app, height, opened);
}

/// Hides the quick-switch flyout (after a device is picked).
#[tauri::command]
pub fn close_flyout(app: tauri::AppHandle) {
    crate::flyout::hide(&app);
}

/// Runs an entry of the right-click menu, which the flyout window draws.
#[tauri::command]
pub fn tray_menu_action(app: tauri::AppHandle, window: tauri::WebviewWindow, id: String) {
    // It can quit the app, so only the window that draws the menu may ask.
    if window.label() != crate::flyout::FLYOUT_LABEL {
        log::warn!("ignored a tray menu action from '{}'", window.label());
        return;
    }
    // Dismiss first: entries like "Open" hand focus to another window.
    crate::flyout::hide(&app);
    crate::tray::run_menu_action(&app, &id);
}

/// Shows/hides the output-device tray icon live (passed directly to avoid racing
/// the store's async write).
#[tauri::command]
pub fn set_device_icon(app: tauri::AppHandle, enabled: bool) {
    crate::tray::set_device_visible(&app, enabled);
}

/// Reads a device's volume as a 0.0-1.0 scalar. `device_id` omitted means the
/// current default endpoint of `direction`.
#[tauri::command]
pub fn get_device_volume(device_id: Option<String>, direction: String) -> Result<f32, String> {
    audio::get_volume(device_id.as_deref(), &direction).map_err(|e| e.to_string())
}

/// Sets a device's volume from a 0.0-1.0 scalar.
#[tauri::command]
pub fn set_device_volume(
    device_id: Option<String>,
    direction: String,
    level: f32,
) -> Result<(), String> {
    audio::set_volume(device_id.as_deref(), &direction, level).map_err(|e| e.to_string())
}

/// Toggles a device's mute, returning the new state.
#[tauri::command]
pub fn toggle_device_mute(
    app: tauri::AppHandle,
    device_id: Option<String>,
    direction: String,
) -> Result<bool, String> {
    if direction == "input" {
        crate::mute::release_hold();
    }
    let _change = crate::mute::begin_change();
    let muted = audio::toggle_mute(device_id.as_deref(), &direction).map_err(|e| e.to_string())?;
    // Keep the central state in step when the target was a default endpoint.
    // The device rows always send an id, even for the default one.
    if device_id.is_some() && direction == "input" {
        if let Ok(muted) = audio::is_mic_muted() {
            crate::mute::observe_windows(&app, muted);
        }
    }
    if device_id.is_none() {
        if direction == "input" {
            crate::mute::apply_windows(&app, muted);
        } else {
            crate::mute::apply_output(&app, muted);
        }
    }
    if direction == "input" {
        crate::mute::enforce_hold(&app);
    }
    Ok(muted)
}

/// Reads a device's mute state.
#[tauri::command]
pub fn get_device_muted(device_id: Option<String>, direction: String) -> Result<bool, String> {
    audio::is_muted(device_id.as_deref(), &direction).map_err(|e| e.to_string())
}

/// Toggles the default output's mute, returning the new state.
#[tauri::command]
pub fn toggle_output_mute(app: tauri::AppHandle) -> Result<bool, String> {
    let muted = audio::toggle_mute(None, "output").map_err(|e| e.to_string())?;
    crate::mute::apply_output(&app, muted);
    Ok(muted)
}

/// Reads whether the default output is currently muted.
#[tauri::command]
pub fn get_output_muted() -> Result<bool, String> {
    audio::is_muted(None, "output").map_err(|e| e.to_string())
}

/// Whether the microphone shows as muted, in Windows or in a Teams meeting.
#[tauri::command]
pub fn get_mic_muted(app: tauri::AppHandle) -> bool {
    crate::mute::current(&app)
}

/// Re-registers the global shortcuts from the provided bindings. Called by the
/// frontend after the user edits a hotkey so we don't race the store's
/// async file write.
///
/// Returns the bindings that could *not* be registered (usually because another
/// app already owns the combination) so the settings UI can warn about them
/// instead of showing a dead shortcut as if it worked.
#[tauri::command]
pub fn update_hotkeys(
    app: tauri::AppHandle,
    bindings: HotkeyConfig,
) -> Result<Vec<HotkeyFailure>, String> {
    let failures = hotkeys::register_with(&app, &bindings).map_err(|e| e.to_string())?;
    for failure in &failures {
        log::warn!(
            "hotkey not registered: {} -> {} ({})",
            failure.action,
            failure.accelerator,
            failure.reason
        );
    }
    Ok(failures)
}

/// Applies the gamepad-shortcut toggle live. The enabled flag is handed over
/// directly (rather than re-read) to avoid racing the store's async write; the
/// same pattern as `update_hotkeys`.
#[tauri::command]
pub fn update_gamepad_hotkeys(app: tauri::AppHandle, gamepad: crate::config::GamepadHotkeysConfig) {
    let state = app.state::<std::sync::Arc<crate::gamepad::GamepadState>>();
    state.inner().set(gamepad.enabled);
    log::info!(
        "gamepad shortcuts {}",
        if gamepad.enabled {
            "enabled"
        } else {
            "disabled"
        }
    );
}

/// The state the mute overlay should currently be showing. Called by the
/// overlay window when it mounts, so it never has to rely on having caught the
/// events pushed at it while its renderer was frozen.
#[tauri::command]
pub fn get_overlay_state(app: tauri::AppHandle) -> crate::overlay::OverlayState {
    crate::overlay::current_state(&app)
}

/// The Windows accent colour and the shades Windows derives around it, which
/// the frontend turns into a Fluent brand ramp. `None` when Windows will not
/// report them, in which case the frontend keeps the default palette.
#[tauri::command]
pub fn get_accent_palette() -> Option<crate::accent::AccentPalette> {
    crate::accent::palette()
}

/// Switches between the app-drawn title bar and the system one. Applied live,
/// so the choice does not need a restart; the value is passed directly rather
/// than re-read, to avoid racing the store's async write.
#[tauri::command]
pub fn set_title_bar_style(app: tauri::AppHandle, style: String) -> Result<(), String> {
    let Some(window) = app.get_webview_window("main") else {
        return Err("main window is gone".to_string());
    };
    window
        .set_decorations(style == "native")
        .map_err(|e| e.to_string())
}

/// Applies a backdrop material to the main window and returns the one actually
/// in effect, which is solid when the OS cannot draw the requested one. Passed
/// directly rather than re-read, to avoid racing the store's async write.
#[tauri::command]
pub fn set_window_material(app: tauri::AppHandle, material: String) -> Result<String, String> {
    crate::material::apply(&app, &material).map(|m| m.as_str().to_string())
}

/// Turns Acrylic on or off for the flyout and the tray menu; takes effect the
/// next time one opens. Passed directly to avoid racing the store's async write.
#[tauri::command]
pub fn set_floating_acrylic(enabled: bool) {
    crate::flyout::set_acrylic(enabled);
}

/// Opens the folder holding the rotating log file, so a user can attach it to a
/// bug report. Nothing in the GUI build reaches stdout, so this is the only way
/// to see what the backend did.
#[tauri::command]
pub fn open_log_folder(app: tauri::AppHandle) -> Result<(), String> {
    crate::logging::open_log_dir(&app)
}

/// Opens a URL in the user's default browser. Used by the support tab in
/// settings to link to the GitHub issues page.
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    // Windows-native: `cmd /c start <url>` opens the default browser.
    std::process::Command::new("cmd")
        .args(["/c", "start", &url])
        .spawn()
        .map_err(|e| format!("Falha ao abrir URL: {e}"))?;
    Ok(())
}

/// Switches the language of the backend-owned strings (tray menu, notification
/// titles, updater messages) and rebuilds the tray so the change is visible at
/// once. The value is passed directly rather than re-read, to avoid racing the
/// store's async write.
#[tauri::command]
pub fn set_language(app: tauri::AppHandle, language: String) {
    crate::i18n::set_language(&language);
    crate::tray::refresh_texts(&app);
}
