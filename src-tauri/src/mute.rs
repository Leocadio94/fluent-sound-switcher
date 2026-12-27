//! Central mute state. Any mute change funnels through here so the tray icon,
//! the on-screen overlay and the frontend all stay in sync.
//!
//! There are two independent states: the microphone (what the tray icon and the
//! mute overlay have always shown) and the default output. During a Teams meeting
//! the microphone has two mutes of its own, see [`MicState`].

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::{AppHandle, Emitter, Manager};

/// The microphone's mutes. `teams` is `None` outside a meeting.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct MicState {
    pub windows: bool,
    pub teams: Option<bool>,
}

impl MicState {
    /// What the user sees: nobody hears them if either side is muted.
    pub fn shown(self) -> bool {
        self.windows || self.teams == Some(true)
    }
}

/// Changes to a microphone mute still running. The endpoint changes before the
/// stored state does, and a reader must not take that gap for someone else's.
static CHANGES: AtomicUsize = AtomicUsize::new(0);

pub struct ChangeGuard;

impl Drop for ChangeGuard {
    fn drop(&mut self) {
        CHANGES.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Marks a mute change as ours until the guard is dropped.
pub fn begin_change() -> ChangeGuard {
    CHANGES.fetch_add(1, Ordering::SeqCst);
    ChangeGuard
}

/// The PC is locked and that muted the microphone: nothing may open it until the
/// session is unlocked or the user asks for it.
static HELD: AtomicBool = AtomicBool::new(false);

/// A lock muted the microphone since [`take_lock_mute`] was last asked.
static LOCK_MUTED: AtomicBool = AtomicBool::new(false);

/// Whether the mute of a locked PC is in force.
pub fn is_held() -> bool {
    HELD.load(Ordering::SeqCst)
}

/// Ends the mute's hold without opening the microphone.
pub fn release_hold() {
    HELD.store(false, Ordering::SeqCst);
}

/// Whether a lock muted the microphone since the last call.
pub fn take_lock_mute() -> bool {
    LOCK_MUTED.swap(false, Ordering::SeqCst)
}

/// What a press of the mute shortcut acts on.
#[derive(Debug, PartialEq)]
enum Press {
    Teams,
    Windows,
    Nothing,
}

fn press_target(mic: MicState, mutes_teams: bool) -> Press {
    match mic {
        MicState { teams: Some(_), .. } if mutes_teams => Press::Teams,
        // Teams is what mutes, and it is not ours to open: flipping Windows
        // would only add a second mute.
        MicState {
            windows: false,
            teams: Some(true),
        } => Press::Nothing,
        _ => Press::Windows,
    }
}

/// Last known mute status of the microphone and of the default output.
#[derive(Default)]
pub struct MuteState {
    mic: Mutex<MicState>,
    /// Muted on top of the usual scope, to be opened with it: the ones Teams uses
    /// and those that became the default on a locked PC.
    extra_mics: Mutex<Vec<String>>,
    output: AtomicBool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Both microphone mutes, for callers that must tell them apart.
pub fn mic_state(app: &AppHandle) -> MicState {
    *lock(&app.state::<MuteState>().mic)
}

/// Whether the microphone shows as muted.
pub fn current(app: &AppHandle) -> bool {
    mic_state(app).shown()
}

/// The last applied output mute state.
pub fn current_output(app: &AppHandle) -> bool {
    app.state::<MuteState>().output.load(Ordering::Relaxed)
}

/// What the tray, the overlay and the page depend on.
fn visible_part(mic: MicState) -> (bool, bool) {
    (mic.shown(), mic.teams.is_some())
}

/// Changes the microphone state, returning it before and after.
fn swap_mic(app: &AppHandle, change: impl FnOnce(&mut MicState)) -> (MicState, MicState) {
    let state = app.state::<MuteState>();
    let mut mic = lock(&state.mic);
    let before = *mic;
    change(&mut mic);
    (before, *mic)
}

/// [`swap_mic`] for a mute or unmute that just happened, so it has a sound.
/// Returns whether what is shown changed.
fn update_mic(app: &AppHandle, change: impl FnOnce(&mut MicState)) -> bool {
    let (before, after) = swap_mic(app, change);
    play_change(app, before, after);
    visible_part(before) != visible_part(after)
}

fn play_change(app: &AppHandle, before: MicState, after: MicState) {
    if before.shown() != after.shown() {
        crate::notify::mic_mute_changed(app, after.shown());
    }
}

/// Stores the Windows mute and always propagates, even when nothing changed.
pub fn apply_windows(app: &AppHandle, muted: bool) {
    update_mic(app, |mic| mic.windows = muted);
    publish_mic(app);
}

/// Stores the Windows mute read right after the user changed a device's mute,
/// propagating it if it shows.
pub fn observe_windows(app: &AppHandle, muted: bool) {
    if !muted {
        // Someone else opened the mic; the extra ones must not stay behind.
        reopen_extra_mics(app);
    }
    if update_mic(app, |mic| mic.windows = muted) {
        publish_mic(app);
    }
}

/// Picks up a mute changed outside the app: the CLI, Windows itself, or Teams.
pub fn follow_windows(app: &AppHandle) {
    let known = mic_state(app).windows;
    let Ok(muted) = crate::audio::is_mic_muted() else {
        return;
    };
    if !is_settled(app, known) {
        return;
    }
    let (before, after) = learn_windows(app, muted);
    if visible_part(before) != visible_part(after) {
        publish_mic(app);
    }
}

// Silent, unlike `observe_windows`: another device's state is not somebody muting.
fn learn_windows(app: &AppHandle, muted: bool) -> (MicState, MicState) {
    if !muted && is_held() {
        let before = mic_state(app);
        match hold_new_default(app) {
            Ok(()) => return (before, mic_state(app)),
            Err(e) => log::error!("could not mute the default mic of a locked PC: {e}"),
        }
    }
    if !muted {
        reopen_extra_mics(app);
    }
    swap_mic(app, |mic| mic.windows = muted)
}

fn hold_new_default(app: &AppHandle) -> windows::core::Result<()> {
    log::info!("the default mic is open on a locked PC; muting it");
    let new_default = crate::audio::list_devices()?
        .into_iter()
        .find(|d| d.direction == "input" && d.is_default);
    set_windows(app, true)?;
    lock(&app.state::<MuteState>().extra_mics).extend(new_default.map(|d| d.id));
    Ok(())
}

/// Mutes again if the PC was locked while a toggle was opening the microphone.
pub fn enforce_hold(app: &AppHandle) {
    if !is_held() {
        return;
    }
    if let Err(e) = set_windows(app, true) {
        log::error!("could not keep the mic of a locked PC muted: {e}");
    }
}

/// Whether nothing of ours touched the mute since `known` was read. Only valid
/// when asked *after* reading the endpoint.
fn is_settled(app: &AppHandle, known: bool) -> bool {
    CHANGES.load(Ordering::SeqCst) == 0 && mic_state(app).windows == known
}

/// Whether a mute the app set was lifted by somebody else.
pub fn was_opened_elsewhere(app: &AppHandle) -> bool {
    if !mic_state(app).windows {
        return false;
    }
    let mut opened = matches!(crate::audio::is_mic_muted(), Ok(false));
    if !opened && crate::config::mic_mute_all(app) {
        let mics = crate::audio::mics_used_by(crate::teams::TEAMS_EXE).unwrap_or_default();
        opened = mics
            .iter()
            .any(|id| matches!(crate::audio::is_muted(Some(id), "input"), Ok(false)));
    }
    opened && is_settled(app, true)
}

/// Stores the mute of the Teams meeting, `None` when there is no meeting.
pub fn set_teams(app: &AppHandle, teams: Option<bool>) {
    let (before, after) = swap_mic(app, |mic| mic.teams = teams);
    // A meeting that starts or ends changes what is shown, but nobody muted.
    if before.teams.is_some() && after.teams.is_some() {
        play_change(app, before, after);
    }
    if visible_part(before) != visible_part(after) {
        publish_mic(app);
    }
}

/// Propagates the microphone state to the tray, overlay and frontend.
fn publish_mic(app: &AppHandle) {
    loop {
        let published = visible_part(mic_state(app));
        let (muted, _) = published;
        crate::tray::set_mute_icon(app, muted);
        crate::overlay::update(app, muted);
        if let Err(e) = app.emit("mic-mute-changed", muted) {
            log::warn!("could not emit mic-mute-changed: {e}");
        }
        // Another thread may have published a newer state in the middle. Not a
        // lock: these calls wait on the main thread, which also publishes.
        if visible_part(mic_state(app)) == published {
            return;
        }
    }
}

/// Propagates an output mute state to the frontend.
///
/// Called both by our own toggle and by the endpoint-volume callback, so a mute
/// applied from the Windows mixer shows up here too. The swap keeps it quiet
/// when nothing actually changed: that callback fires for every change,
/// including the ones we caused.
pub fn apply_output(app: &AppHandle, muted: bool) {
    let previous = app
        .state::<MuteState>()
        .output
        .swap(muted, Ordering::Relaxed);
    if previous == muted {
        return;
    }
    if let Err(e) = app.emit("output-mute-changed", muted) {
        log::warn!("could not emit output-mute-changed: {e}");
    }
}

/// Flips the microphone mute, covering every active capture endpoint when the
/// `micMuteAllDevices` setting is on, and propagates the result. During a Teams
/// meeting it flips Teams instead, and returns the state from before Teams
/// answers; `mic-mute-changed` brings the new one.
///
/// The one entry point for the hotkey, the tray, the gamepad and the UI, so
/// they cannot disagree about the scope.
pub fn toggle_mic(app: &AppHandle) -> windows::core::Result<bool> {
    release_hold();
    match press_target(mic_state(app), crate::config::mic_mute_call_shortcut(app)) {
        Press::Teams => {
            // Best effort: without a default mic, Teams can still be muted.
            follow_windows(app);
            let shown = current(app);
            crate::callmute::toggle(app, shown);
            return Ok(shown);
        }
        Press::Nothing => {
            log::info!("the mic is muted in Teams; the shortcut only controls Windows");
            return Ok(current(app));
        }
        Press::Windows => {}
    }
    let _change = begin_change();
    // The mute may have changed outside the app since it was last read, and the
    // sound depends on what this press really changes.
    if let Ok(muted) = crate::audio::is_mic_muted() {
        swap_mic(app, |mic| mic.windows = muted);
    }
    let muted = if crate::config::mic_mute_all(app) {
        crate::audio::toggle_all_mics_mute()?
    } else {
        crate::audio::toggle_mic_mute()?
    };
    if !muted {
        reopen_extra_mics(app);
    }
    apply_windows(app, muted);
    enforce_hold(app);
    Ok(muted)
}

/// Sets the Windows mute with a Teams meeting in mind: the usual scope, plus the
/// microphone Teams is really using.
pub fn set_windows(app: &AppHandle, muted: bool) -> windows::core::Result<()> {
    let _change = begin_change();
    if crate::config::mic_mute_all(app) {
        crate::audio::set_all_mics_mute(muted)?;
    } else {
        crate::audio::set_mic_mute(muted)?;
    }
    if muted {
        mute_teams_mics(app);
    } else {
        reopen_extra_mics(app);
    }
    apply_windows(app, muted);
    Ok(())
}

/// Mutes the microphone because the PC was locked, if the user asked for that.
/// @see docs/mic-mute-scope.md
pub fn mute_on_lock(app: &AppHandle) {
    if !crate::config::mic_mute_on_lock(app) {
        return;
    }
    // Before leaving this thread, so an unlock right after cannot be overtaken.
    HELD.store(true, Ordering::SeqCst);
    LOCK_MUTED.store(true, Ordering::SeqCst);
    crate::callmute::cancel();
    // The mute talks to COM and waits on the main thread, which is the caller's.
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || match set_windows(&app, true) {
        Ok(()) => log::info!("PC locked; microphone muted"),
        Err(e) => log::error!("could not mute the microphone on lock: {e}"),
    });
}

/// Teams can be pinned to a microphone that is not the default one. Remembers
/// which ones were open, so that only those are opened again.
fn mute_teams_mics(app: &AppHandle) {
    let mics = match crate::audio::mics_used_by(crate::teams::TEAMS_EXE) {
        Ok(mics) => mics,
        Err(e) => return log::warn!("could not find the microphone Teams uses: {e}"),
    };
    for id in mics {
        if !matches!(crate::audio::is_muted(Some(&id), "input"), Ok(false)) {
            continue;
        }
        match crate::audio::set_capture_mute(&id, true) {
            Ok(true) => lock(&app.state::<MuteState>().extra_mics).push(id),
            Ok(false) => {}
            Err(e) => log::warn!("could not mute the microphone Teams uses: {e}"),
        }
    }
}

/// Keeps the ones that are unplugged right now, to try again later: Windows
/// remembers the mute of an endpoint that is away.
fn reopen_extra_mics(app: &AppHandle) {
    let state = app.state::<MuteState>();
    let mut mics = std::mem::take(&mut *lock(&state.extra_mics));
    mics.retain(|id| !matches!(crate::audio::set_capture_mute(id, false), Ok(true)));
    lock(&state.extra_mics).extend(mics);
}

/// Toggles the microphone mute, logging a failure instead of returning it.
pub fn toggle(app: &AppHandle) {
    // Leaving the tray/overlay showing the previous state is confusing on its
    // own; at least leave a trace of why.
    if let Err(e) = toggle_mic(app) {
        log::error!("could not toggle the mic mute: {e}");
    }
}

/// Brings a microphone that just arrived in line with the current mute state.
///
/// Windows keeps the flag per endpoint, and an unplugged one is skipped by the
/// toggle, so it comes back with whatever it had. Syncing both ways covers a
/// mute that was turned on *and* one that was lifted while it was away.
pub fn sync_arrived_mic(app: &AppHandle, device_id: &str) {
    if !crate::config::mic_mute_all(app) {
        return;
    }
    // Not `current`: a mute that lives in Teams must not stick to the endpoint.
    let muted = mic_state(app).windows || is_held();
    match crate::audio::set_capture_mute(device_id, muted) {
        Ok(true) => {
            log::info!("set the microphone that just arrived to muted={muted} ({device_id})")
        }
        Ok(false) => {}
        Err(e) => log::warn!("could not sync the arrived microphone {device_id}: {e}"),
    }
}

/// Toggles the default output's mute, then propagates the result.
pub fn toggle_output(app: &AppHandle) {
    match crate::audio::toggle_mute(None, "output") {
        Ok(muted) => apply_output(app, muted),
        Err(e) => log::error!("could not toggle the output mute: {e}"),
    }
}

/// Reads the real hardware mute states and propagates them (startup / refresh).
pub fn refresh(app: &AppHandle) {
    match crate::audio::is_mic_muted() {
        Ok(muted) => {
            learn_windows(app, muted);
            publish_mic(app);
        }
        Err(e) => log::error!("could not read the mic mute state: {e}"),
    }
    refresh_output(app);
}

/// Re-reads the default output's mute state. Called when the default output
/// changes, so the stored state never describes a device we no longer use.
pub fn refresh_output(app: &AppHandle) {
    match crate::audio::is_muted(None, "output") {
        Ok(muted) => {
            // Emit unconditionally here, unlike `apply_output`: a window that
            // just opened needs the current state even if it has not changed.
            app.state::<MuteState>()
                .output
                .store(muted, Ordering::Relaxed);
            if let Err(e) = app.emit("output-mute-changed", muted) {
                log::warn!("could not emit output-mute-changed: {e}");
            }
        }
        Err(e) => log::warn!("could not read the output mute state: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_never_adds_a_second_mute() {
        let press =
            |windows, teams, mutes_teams| press_target(MicState { windows, teams }, mutes_teams);
        assert_eq!(press(false, None, true), Press::Windows);
        assert_eq!(press(false, Some(true), true), Press::Teams);
        // Without the option only Windows is ours, and it is not what mutes.
        assert_eq!(press(false, Some(true), false), Press::Nothing);
        assert_eq!(press(true, Some(true), false), Press::Windows);
        assert_eq!(press(false, Some(false), false), Press::Windows);
    }

    #[test]
    fn shows_muted_when_either_side_is() {
        let shown = |windows, teams| MicState { windows, teams }.shown();
        assert!(!shown(false, None));
        assert!(shown(true, None));
        assert!(!shown(false, Some(false)));
        assert!(shown(false, Some(true)));
        assert!(shown(true, Some(false)));
    }
}
