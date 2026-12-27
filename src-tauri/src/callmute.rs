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

/// While the PC is locked only Windows counts: the chord does not reach Teams, and
/// nothing may open the microphone.
fn step_for(target: bool, state: MicState, held: bool) -> Step {
    match (held, state.windows) {
        (true, false) => Step::MuteWindows,
        (true, true) => Step::Done,
        (false, _) => next_step(target, state),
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

    /// Targets `muted` unless the user already asked for something.
    fn hand_over(&mut self, muted: bool) -> bool {
        let idle = self.target.is_none();
        self.target.get_or_insert(muted);
        idle
    }

    /// Changes the pending target, if there is one.
    fn retarget(&mut self, muted: bool) {
        if let Some(target) = &mut self.target {
            *target = muted;
        }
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

fn lock(queue: &Mutex<Queue>) -> MutexGuard<'_, Queue> {
    queue.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Flips the microphone during a meeting, given the state the user sees.
pub fn toggle(app: &AppHandle, shown: bool) {
    if lock(&QUEUE).toggle(shown) {
        start_worker(app);
    }
}

/// Replaces a Windows mute by `muted` in the meeting that just started.
pub fn hand_over(app: &AppHandle, muted: bool) {
    if lock(&QUEUE).hand_over(muted) {
        start_worker(app);
    }
}

/// Makes a change still being applied end on `muted`. Does nothing without one.
pub fn retarget(muted: bool) {
    lock(&QUEUE).retarget(muted);
}

/// Whether a change is still being applied.
pub fn is_busy() -> bool {
    lock(&QUEUE).target().is_some()
}

fn start_worker(app: &AppHandle) {
    let mic = LiveMic(app.clone());
    tauri::async_runtime::spawn_blocking(move || work(&QUEUE, &mic));
}

/// What the worker needs from the machine, so its decisions can be tested.
trait Mic {
    fn state(&self) -> MicState;
    /// The mute of a locked PC is in force.
    fn is_held(&self) -> bool;
    fn set_windows(&self, muted: bool) -> bool;
    /// Waits for the user's keys to be up. `false` when they never were.
    fn wait_for_release(&self) -> bool;
    fn send_chord(&self);
    /// Waits for Teams to show `muted`, or for the meeting to end.
    fn wait_for_teams(&self, muted: bool) -> bool;
}

struct LiveMic(AppHandle);

impl Mic for LiveMic {
    fn state(&self) -> MicState {
        crate::mute::mic_state(&self.0)
    }

    fn is_held(&self) -> bool {
        crate::mute::is_held()
    }

    fn set_windows(&self, muted: bool) -> bool {
        crate::mute::set_windows(&self.0, muted)
            .inspect_err(|e| log::error!("could not set the Windows mic mute to {muted}: {e}"))
            .is_ok()
    }

    fn wait_for_release(&self) -> bool {
        poll_until(RELEASE_TIMEOUT, || {
            !HELD_KEYS.iter().any(|&key| key_down(key))
        })
    }

    fn send_chord(&self) {
        send_chord();
    }

    fn wait_for_teams(&self, muted: bool) -> bool {
        poll_until(CONFIRM_TIMEOUT, || self.state().teams != Some(!muted))
    }
}

fn poll_until(timeout: Duration, ready: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    while !ready() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(POLL);
    }
    true
}

fn work(queue: &Mutex<Queue>, mic: &impl Mic) {
    loop {
        let Some(target) = lock(queue).target() else {
            return;
        };
        let settled = match step_for(target, mic.state(), mic.is_held()) {
            Step::Done => Some(target),
            Step::OpenWindows => {
                let opened = mic.set_windows(false);
                // The PC may have been locked in the middle, and its mute undone.
                if mic.is_held() {
                    mic.set_windows(true);
                }
                (!opened).then_some(target)
            }
            Step::MuteWindows => (!mic.set_windows(true)).then_some(target),
            Step::SendChord => send_and_confirm(queue, mic, target),
        };
        if settled.is_some_and(|target| lock(queue).finish(target)) {
            return;
        }
    }
}

/// Sends the chord if it is still needed once the keys are up. Returns the
/// target to give up on, or `None` to keep going.
fn send_and_confirm(queue: &Mutex<Queue>, mic: &impl Mic, asked: bool) -> Option<bool> {
    // The mute hotkey is usually still down here. Its Ctrl/Shift/Alt would
    // merge into the chord and Windows would see a different shortcut.
    let released = mic.wait_for_release();
    let target = lock(queue).target()?;
    if step_for(target, mic.state(), mic.is_held()) != Step::SendChord {
        return None;
    }
    if released {
        mic.send_chord();
        if mic.wait_for_teams(target) {
            return None;
        }
        log::warn!("Teams did not follow Win+Alt+K");
    } else {
        log::warn!("keys still held; Win+Alt+K not sent");
    }
    // The button stopped answering, so its state cannot drive another step
    // towards muted: that step could be reopening Windows.
    let latest = lock(queue).target()?;
    if latest {
        log::warn!("muting in Windows instead");
        mic.set_windows(true);
    }
    (latest || !asked).then_some(latest)
}

fn key_down(key: VIRTUAL_KEY) -> bool {
    // The high bit of the returned state is "currently down".
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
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
    use std::cell::Cell;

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
        assert!(!queue.hand_over(true));
        assert_eq!(queue.target(), Some(false));
    }

    #[test]
    fn retargeting_without_pending_work_starts_none() {
        let mut queue = Queue::default();
        queue.retarget(true);
        assert_eq!(queue.target(), None);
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

    type OnWait<'a> = Box<dyn Fn(&Cell<MicState>, bool) -> bool + 'a>;
    type OnHold<'a> = Box<dyn Fn(&Cell<MicState>) + 'a>;

    /// A machine whose keys, Teams and button behave as each test needs.
    struct FakeMic<'a> {
        state: Cell<MicState>,
        keys_released: bool,
        /// Runs in place of the wait for Teams; returns whether it confirmed.
        teams: OnWait<'a>,
        /// Runs while the keys are still held.
        while_held: OnHold<'a>,
        chords: Cell<u32>,
        locked: std::rc::Rc<Cell<bool>>,
    }

    impl<'a> FakeMic<'a> {
        fn new(state: MicState) -> Self {
            Self {
                state: Cell::new(state),
                keys_released: true,
                teams: Box::new(|state, muted| {
                    let windows = state.get().windows;
                    state.set(MicState {
                        windows,
                        teams: Some(muted),
                    });
                    true
                }),
                while_held: Box::new(|_| {}),
                chords: Cell::new(0),
                locked: Default::default(),
            }
        }
    }

    impl Mic for FakeMic<'_> {
        fn state(&self) -> MicState {
            self.state.get()
        }
        fn is_held(&self) -> bool {
            self.locked.get()
        }
        fn set_windows(&self, windows: bool) -> bool {
            let teams = self.state.get().teams;
            self.state.set(MicState { windows, teams });
            true
        }
        fn wait_for_release(&self) -> bool {
            (self.while_held)(&self.state);
            self.keys_released
        }
        fn send_chord(&self) {
            self.chords.set(self.chords.get() + 1);
        }
        fn wait_for_teams(&self, muted: bool) -> bool {
            (self.teams)(&self.state, muted)
        }
    }

    fn pressed(shown: bool) -> Mutex<Queue> {
        let mut queue = Queue::default();
        queue.toggle(shown);
        Mutex::new(queue)
    }

    #[test]
    fn a_hand_over_ends_with_only_teams_muted() {
        let mut queue = Queue::default();
        queue.hand_over(true);
        let queue = Mutex::new(queue);
        let mic = FakeMic::new(state(true, Some(false)));
        work(&queue, &mic);
        assert_eq!(mic.state(), state(false, Some(true)));
        assert_eq!(mic.chords.get(), 1);
    }

    #[test]
    fn a_meeting_that_was_only_lost_for_a_moment_keeps_what_teams_shows() {
        let mut queue = Queue::default();
        // Opened in Teams while the button could not be read.
        queue.hand_over(false);
        let queue = Mutex::new(queue);
        let mic = FakeMic::new(state(true, Some(false)));
        work(&queue, &mic);
        assert_eq!(mic.state(), state(false, Some(false)));
        assert_eq!(mic.chords.get(), 0);
    }

    #[test]
    fn windows_is_muted_when_teams_does_not_follow() {
        let queue = pressed(false);
        let mut mic = FakeMic::new(state(false, Some(false)));
        mic.teams = Box::new(|_, _| false);
        work(&queue, &mic);
        assert_eq!(mic.state(), state(true, Some(false)));
        assert_eq!(lock(&queue).target(), None);
    }

    #[test]
    fn a_mute_asked_during_an_unanswered_open_stays_in_windows() {
        let queue = pressed(true);
        let mut mic = FakeMic::new(state(false, Some(true)));
        // The button is stuck on "muted" and the user presses again meanwhile.
        mic.teams = Box::new(|_, _| {
            lock(&queue).toggle(true);
            false
        });
        work(&queue, &mic);
        assert!(mic.state().windows);
        assert_eq!(lock(&queue).target(), None);
    }

    #[test]
    fn a_locked_pc_keeps_windows_muted_whatever_teams_shows() {
        for teams in [None, Some(false), Some(true)] {
            for target in [false, true] {
                assert_eq!(step_for(target, state(true, teams), true), Step::Done);
                assert_eq!(
                    step_for(target, state(false, teams), true),
                    Step::MuteWindows
                );
            }
        }
    }

    #[test]
    fn locking_while_the_keys_are_held_sends_no_chord() {
        let queue = pressed(true);
        let locked = std::rc::Rc::new(Cell::new(false));
        let mut mic = FakeMic::new(state(false, Some(true)));
        mic.locked = locked.clone();
        mic.while_held = Box::new(|s| {
            locked.set(true);
            lock(&queue).retarget(true);
            s.set(state(true, Some(true)));
        });
        work(&queue, &mic);
        // Not reopened, although Teams shows muted.
        assert_eq!(mic.state(), state(true, Some(true)));
        assert_eq!(mic.chords.get(), 0);
        assert_eq!(lock(&queue).target(), None);
    }

    #[test]
    fn locking_while_teams_opens_ends_muted() {
        let queue = pressed(true);
        let locked = std::rc::Rc::new(Cell::new(false));
        let mut mic = FakeMic::new(state(false, Some(true)));
        mic.locked = locked.clone();
        mic.teams = Box::new(|s, _| {
            locked.set(true);
            lock(&queue).retarget(true);
            s.set(state(true, Some(false)));
            true
        });
        work(&queue, &mic);
        assert_eq!(mic.state(), state(true, Some(false)));
        assert_eq!(mic.chords.get(), 1);
        assert_eq!(lock(&queue).target(), None);
    }

    #[test]
    fn muting_in_teams_while_holding_the_keys_is_enough() {
        let queue = pressed(false);
        let mut mic = FakeMic::new(state(false, Some(false)));
        mic.keys_released = false;
        mic.while_held = Box::new(|s| s.set(state(false, Some(true))));
        work(&queue, &mic);
        assert_eq!(mic.state(), state(false, Some(true)));
        assert_eq!(mic.chords.get(), 0);
    }
}
