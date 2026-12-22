//! Applies the microphone mute during a Teams meeting through Win+Alt+K, the
//! Windows 11 "call mute" shortcut, checking the result on Teams' own button.
//!
//! @see docs/mic-mute-scope.md

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tauri::AppHandle;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_K, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};

use crate::mute::MicState;

/// How long to wait for the user's own shortcut to be let go of.
const RELEASE_TIMEOUT: Duration = Duration::from_secs(5);
/// How long Teams has to follow the chord. It takes about 0.1 s.
const CONFIRM_TIMEOUT: Duration = Duration::from_millis(1500);
const POLL: Duration = Duration::from_millis(15);

/// Keys that must be up before the chord goes out: the modifiers of the user's
/// own shortcut, and K itself, in case that shortcut ends on it.
const HELD_KEYS: [VIRTUAL_KEY; 6] = [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN, VK_K];

/// Win+Alt+K as (key, is_release) steps: pressed in order, released in reverse.
const CHORD: [(VIRTUAL_KEY, bool); 6] = [
    (VK_LWIN, false),
    (VK_MENU, false),
    (VK_K, false),
    (VK_K, true),
    (VK_MENU, true),
    (VK_LWIN, true),
];

/// What brings the microphone one step closer to the target.
#[derive(Debug, PartialEq)]
enum Step {
    Done,
    SendChord,
    OpenWindows,
    MuteWindows,
}

/// `target` is `true` for muted.
///
/// Muting reopens Windows last, so the mic is never live while Teams has not
/// confirmed.
fn next_step(target: bool, state: MicState) -> Step {
    match (target, state.teams, state.windows) {
        (true, Some(false), _) => Step::SendChord,
        (true, Some(true), true) => Step::OpenWindows,
        (true, None, false) => Step::MuteWindows,
        (false, _, true) => Step::OpenWindows,
        (false, Some(true), false) => Step::SendChord,
        _ => Step::Done,
    }
}

/// The state being worked towards. At most one worker runs, and presses that
/// come in meanwhile only change the target.
#[derive(Default)]
struct Queue {
    target: Option<bool>,
}

impl Queue {
    const fn new() -> Self {
        Self { target: None }
    }

    fn target(&self) -> Option<bool> {
        self.target
    }

    /// Inverts the pending target, or `shown` when there is none. Returns
    /// whether a worker has to be started.
    fn toggle(&mut self, shown: bool) -> bool {
        let idle = self.target.is_none();
        self.target = Some(!self.target.unwrap_or(shown));
        idle
    }

    /// Targets muted unless the user already asked for something.
    fn hand_over(&mut self) -> bool {
        let idle = self.target.is_none();
        self.target.get_or_insert(true);
        idle
    }

    /// Ends the work on `done`, unless the target changed in the meantime.
    fn finish(&mut self, done: bool) -> bool {
        let settled = self.target == Some(done);
        if settled {
            self.target = None;
        }
        settled
    }
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue::new());

fn queue() -> MutexGuard<'static, Queue> {
    QUEUE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Flips the microphone during a meeting, given the state the user sees.
pub fn toggle(app: &AppHandle, shown: bool) {
    if queue().toggle(shown) {
        start_worker(app);
    }
}

/// Moves a Windows mute into the meeting that just started.
pub fn hand_over(app: &AppHandle) {
    if queue().hand_over() {
        start_worker(app);
    }
}

/// Whether a change is still being applied.
pub fn is_busy() -> bool {
    queue().target().is_some()
}

fn start_worker(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || work(&app));
}

fn work(app: &AppHandle) {
    loop {
        let Some(target) = queue().target() else {
            return;
        };
        let progressed = match next_step(target, crate::mute::mic_state(app)) {
            Step::Done => false,
            Step::OpenWindows => set_windows(app, false),
            Step::MuteWindows => set_windows(app, true),
            Step::SendChord => send_and_confirm(app),
        };
        if !progressed && queue().finish(target) {
            return;
        }
    }
}

fn set_windows(app: &AppHandle, muted: bool) -> bool {
    crate::mute::set_windows(app, muted)
        .inspect_err(|e| log::error!("could not set the Windows mic mute to {muted}: {e}"))
        .is_ok()
}

/// Sends the chord if it is still needed once the keys are up. Returns whether
/// to keep going; when Teams does not follow a mute, Windows is muted instead.
fn send_and_confirm(app: &AppHandle) -> bool {
    // The mute hotkey is usually still down here. Its Ctrl/Shift/Alt would
    // merge into the chord and Windows would see a different shortcut.
    let problem = if wait_for_release() {
        let Some(target) = queue().target() else {
            return false;
        };
        if next_step(target, crate::mute::mic_state(app)) != Step::SendChord {
            return true;
        }
        send_chord();
        if wait_for_teams(app, target) {
            return true;
        }
        "Teams did not follow Win+Alt+K"
    } else {
        "keys still held; Win+Alt+K not sent"
    };
    if queue().target() == Some(true) {
        log::warn!("{problem}; muting in Windows");
        set_windows(app, true);
    } else {
        log::warn!("{problem}; the microphone stays muted in Teams");
    }
    false
}

/// Waits for the button to show `muted`, or for the meeting to end.
fn wait_for_teams(app: &AppHandle, muted: bool) -> bool {
    let deadline = Instant::now() + CONFIRM_TIMEOUT;
    while crate::mute::mic_state(app).teams == Some(!muted) {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(POLL);
    }
    true
}

fn key_down(key: VIRTUAL_KEY) -> bool {
    // The high bit of the returned state is "currently down".
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

fn wait_for_release() -> bool {
    let deadline = Instant::now() + RELEASE_TIMEOUT;
    while HELD_KEYS.iter().any(|&key| key_down(key)) {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(POLL);
    }
    true
}

fn key_input((key, release): (VIRTUAL_KEY, bool)) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: 0,
                dwFlags: if release {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn send_chord() {
    let inputs = CHORD.map(key_input);
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        // Typically UIPI: an elevated foreground window drops input from a
        // non-elevated process.
        log::warn!(
            "Win+Alt+K: {sent} of {} key events were accepted",
            inputs.len()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(windows: bool, teams: Option<bool>) -> MicState {
        MicState { windows, teams }
    }

    #[test]
    fn muting_in_a_meeting_touches_only_teams() {
        assert_eq!(next_step(true, state(false, Some(false))), Step::SendChord);
        assert_eq!(next_step(true, state(false, Some(true))), Step::Done);
    }

    #[test]
    fn windows_reopens_only_after_teams_confirms_the_mute() {
        assert_eq!(next_step(true, state(true, Some(false))), Step::SendChord);
        assert_eq!(next_step(true, state(true, Some(true))), Step::OpenWindows);
    }

    #[test]
    fn opening_clears_both_sides() {
        assert_eq!(next_step(false, state(true, Some(true))), Step::OpenWindows);
        assert_eq!(next_step(false, state(false, Some(true))), Step::SendChord);
        assert_eq!(next_step(false, state(false, Some(false))), Step::Done);
    }

    #[test]
    fn without_a_meeting_no_chord_goes_out() {
        assert_eq!(next_step(true, state(false, None)), Step::MuteWindows);
        assert_eq!(next_step(true, state(true, None)), Step::Done);
        assert_eq!(next_step(false, state(true, None)), Step::OpenWindows);
        assert_eq!(next_step(false, state(false, None)), Step::Done);
    }

    #[test]
    fn quick_presses_only_change_the_target() {
        let mut queue = Queue::default();
        assert!(queue.toggle(false)); // starts the worker, target: muted
        assert!(!queue.toggle(false)); // still waiting: back to open
        assert!(!queue.toggle(false)); // and muted again
        assert_eq!(queue.target(), Some(true));
    }

    #[test]
    fn a_press_during_the_last_step_keeps_the_worker_going() {
        let mut queue = Queue::default();
        queue.toggle(false);
        queue.toggle(false);
        assert!(!queue.finish(true)); // the target became open meanwhile
        assert!(queue.finish(false));
        assert_eq!(queue.target(), None);
    }

    #[test]
    fn a_hand_over_never_overrides_a_press() {
        let mut queue = Queue::default();
        queue.toggle(true); // target: open
        assert!(!queue.hand_over());
        assert_eq!(queue.target(), Some(false));
    }

    #[test]
    fn every_key_pressed_is_released_in_reverse_order() {
        let (down, up) = CHORD.split_at(CHORD.len() / 2);
        assert!(down.iter().all(|&(_, release)| !release));
        assert!(up.iter().all(|&(_, release)| release));
        let pressed: Vec<_> = down.iter().map(|&(key, _)| key.0).collect();
        let released: Vec<_> = up.iter().rev().map(|&(key, _)| key.0).collect();
        assert_eq!(pressed, released);
    }
}
