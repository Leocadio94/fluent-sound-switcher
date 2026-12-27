//! Device-change notifications (native toast, on-screen banner and/or a short
//! sound) and the microphone mute sounds, per the user's config.

use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::config;
use crate::i18n::{self, Msg};

const SWITCH_WAV: &[u8] = include_bytes!("../sounds/switch.wav");
const MIC_MUTE_WAV: &[u8] = include_bytes!("../sounds/mic-mute.wav");
const MIC_UNMUTE_WAV: &[u8] = include_bytes!("../sounds/mic-unmute.wav");

/// Notifies that the default `direction` device changed to `name`.
pub fn device_changed(app: &AppHandle, name: &str, direction: &str) {
    let cfg = config::notifications(app);

    if cfg.banner {
        crate::banner::show(app, name, direction);
    }

    if cfg.native {
        let label = i18n::t(
            app,
            if direction == "output" {
                Msg::OutputDevice
            } else {
                Msg::InputDevice
            },
        );
        if let Err(e) = app.notification().builder().title(label).body(name).show() {
            log::warn!("native toast failed: {e}");
        }
    }

    if cfg.sound {
        play_sound(SWITCH_WAV);
    }
}

/// Toasts that a device was auto-disconnected. No banner and no sound: this is
/// housekeeping, not a switch — reserving the usual switch cues keeps it quiet.
pub fn device_disconnected(app: &AppHandle, name: &str) {
    let cfg = config::notifications(app);
    if !cfg.native {
        return;
    }
    let title = i18n::fmt1(app, Msg::DeviceDisconnected, name);
    if let Err(e) = app
        .notification()
        .builder()
        .title(title)
        .body(i18n::t(app, Msg::DeviceDisconnectedBody))
        .show()
    {
        log::warn!("native toast failed: {e}");
    }
}

/// Plays the sound of the microphone being muted or opened, when it is on.
pub fn mic_mute_changed(app: &AppHandle, muted: bool) {
    if config::mic_mute_sound(app) {
        play_sound(if muted { MIC_MUTE_WAV } else { MIC_UNMUTE_WAV });
    }
}

/// `'static` because `SND_ASYNC` keeps reading the buffer after the call.
#[cfg(windows)]
fn play_sound(wav: &'static [u8]) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::HMODULE;
    use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY};

    unsafe {
        if !PlaySoundW(
            PCWSTR(wav.as_ptr() as *const u16),
            HMODULE::default(),
            SND_MEMORY | SND_ASYNC,
        )
        .as_bool()
        {
            log::warn!("PlaySoundW failed");
        }
    }
}

#[cfg(not(windows))]
fn play_sound(_wav: &'static [u8]) {}
