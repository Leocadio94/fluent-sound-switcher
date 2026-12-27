//! Finds a running Teams meeting and reads whether Teams has the mic muted.
//!
//! @see docs/mic-mute-scope.md

use std::thread;
use std::time::{Duration, Instant};

use tauri::AppHandle;
use windows::core::{w, VARIANT};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation2, IUIAutomationCondition, IUIAutomationElement,
    TreeScope_Descendants, UIA_AutomationIdPropertyId,
};
use windows::Win32::UI::WindowsAndMessaging::FindWindowExW;

pub const TEAMS_EXE: &str = "ms-teams.exe";
const MIC_BUTTON_ID: &str = "microphone-button";

/// Pace of the meeting search, and of the slower checks during a meeting.
const SEARCH_INTERVAL: Duration = Duration::from_secs(1);
const READ_INTERVAL: Duration = Duration::from_millis(150);
/// How long a meeting survives with only one of its two signals: swapping the
/// headset drops the session, and closing the compact window drops the button.
const LOST_GRACE: Duration = Duration::from_secs(2);
const RESCAN_INTERVAL: Duration = Duration::from_secs(5);
const NEW_WINDOW_SETTLE: Duration = Duration::from_secs(10);
const UNREADABLE_NOTE: Duration = Duration::from_secs(10);
/// Per recording, so the app never fights over the mute without end.
const MAX_UNDONE: u32 = 3;
/// A hung Teams must not hold the thread.
const UIA_TIMEOUT_MS: u32 = 1000;

/// Reads the mute state from the button's text, which names the *next* action.
/// `None` when the text is not one we know, e.g. Teams in another language.
fn parse_button(name: &str) -> Option<bool> {
    let name = name.to_lowercase();
    // Whole words: "desativar" contains "ativar", and "unmute" contains "mute".
    let mut words = name.split_whitespace();
    match (words.next(), words.next()) {
        (Some("desativar"), Some("mudo")) | (Some("unmute"), _) => Some(true),
        (Some("ativar"), Some("mudo")) | (Some("mute"), _) => Some(false),
        _ => None,
    }
}

/// Turns the two raw signals into "in a meeting, and muted or not".
#[derive(Default)]
struct Tracker {
    muted: Option<bool>,
    lost_since: Option<Instant>,
}

impl Tracker {
    fn observe(&mut self, now: Instant, capturing: bool, button: Option<bool>) -> Option<bool> {
        if capturing && button.is_some() {
            self.lost_since = None;
            self.muted = button;
        } else if self.muted.is_some() {
            let lost_since = *self.lost_since.get_or_insert(now);
            let over = !capturing && button.is_none();
            if over || now.duration_since(lost_since) >= LOST_GRACE {
                *self = Self::default();
            } else {
                self.muted = button.or(self.muted);
            }
        }
        self.muted
    }
}

/// The state across every button found: a second call has its own, and one open
/// microphone is enough for the user to be heard.
fn combine(buttons: impl IntoIterator<Item = Option<bool>>) -> Option<bool> {
    buttons
        .into_iter()
        .flatten()
        .reduce(|all, muted| all && muted)
}

/// Whether to look for more buttons while one is already readable. A window that
/// just appeared draws its button late; after that a search is only a safeguard.
fn rescan_due(since_search: Duration, since_new_window: Duration) -> bool {
    let pace = if since_new_window < NEW_WINDOW_SETTLE {
        SEARCH_INTERVAL
    } else {
        RESCAN_INTERVAL
    };
    since_search >= pace
}

/// The Teams microphone buttons, found through UI Automation.
struct ButtonReader {
    automation: IUIAutomation2,
    is_mic_button: IUIAutomationCondition,
    buttons: Vec<IUIAutomationElement>,
}

impl ButtonReader {
    fn new() -> windows::core::Result<Self> {
        unsafe {
            let automation: IUIAutomation2 = CoCreateInstance(&CUIAutomation8, None, CLSCTX_ALL)?;
            automation.SetConnectionTimeout(UIA_TIMEOUT_MS)?;
            automation.SetTransactionTimeout(UIA_TIMEOUT_MS)?;
            let is_mic_button = automation.CreatePropertyCondition(
                UIA_AutomationIdPropertyId,
                &VARIANT::from(MIC_BUTTON_ID),
            )?;
            Ok(Self {
                automation,
                is_mic_button,
                buttons: Vec::new(),
            })
        }
    }

    /// Reads the buttons found earlier, forgetting those that stopped answering.
    fn read(&mut self) -> Option<bool> {
        let mut states = Vec::with_capacity(self.buttons.len());
        self.buttons.retain(|button| {
            let name = unsafe { button.CurrentName() };
            let muted = name.ok().and_then(|name| parse_button(&name.to_string()));
            states.push(muted);
            muted.is_some()
        });
        combine(states)
    }

    fn search(&mut self, windows: &[isize]) -> Option<bool> {
        self.buttons = windows
            .iter()
            .filter_map(|&window| unsafe {
                self.automation
                    .ElementFromHandle(HWND(window as *mut _))
                    .and_then(|root| root.FindFirst(TreeScope_Descendants, &self.is_mic_button))
                    .ok()
            })
            .collect();
        self.read()
    }
}

/// The Teams windows, sorted so that a change of z-order is not a change.
fn teams_windows() -> Vec<isize> {
    let mut windows = Vec::new();
    let mut last = HWND::default();
    while let Ok(window) = unsafe { FindWindowExW(None, last, w!("TeamsWebView"), None) } {
        windows.push(window.0 as isize);
        last = window;
    }
    windows.sort_unstable();
    windows
}

#[derive(Default)]
struct Watcher {
    tracker: Tracker,
    /// Only alive while Teams records: a UI Automation client makes it maintain
    /// its accessibility tree.
    reader: Option<ButtonReader>,
    capturing: bool,
    checked: Option<Instant>,
    windows: Vec<isize>,
    windows_changed: Option<Instant>,
    searched: Option<Instant>,
    unreadable_since: Option<Instant>,
    noted: bool,
}

fn is_due(last: Option<Instant>) -> bool {
    last.is_none_or(|at| at.elapsed() >= SEARCH_INTERVAL)
}

impl Watcher {
    fn poll(&mut self) -> Option<bool> {
        let known_buttons = self.reader.as_ref().map_or(0, |r| r.buttons.len());
        let mut button = self.reader.as_mut().and_then(ButtonReader::read);
        // One call's button may be gone while another's still answers.
        let lost_one = self
            .reader
            .as_ref()
            .is_some_and(|r| r.buttons.len() < known_buttons);
        let meeting_at_risk = button.is_none() && self.tracker.muted.is_some();
        if meeting_at_risk || is_due(self.checked) {
            self.capturing =
                crate::audio::mics_used_by(TEAMS_EXE).is_ok_and(|mics| !mics.is_empty());
            let windows = teams_windows();
            if windows != self.windows {
                self.windows = windows;
                self.windows_changed = Some(Instant::now());
            }
            self.checked = Some(Instant::now());
        }
        let search = match (button, self.searched, self.windows_changed) {
            (Some(_), Some(searched), Some(changed)) => {
                rescan_due(searched.elapsed(), changed.elapsed())
            }
            _ => is_due(self.searched),
        };
        if self.capturing && (search || lost_one) {
            button = self.search();
            self.searched = Some(Instant::now());
        }
        self.note_if_unreadable(button);
        let state = self.tracker.observe(Instant::now(), self.capturing, button);
        if state.is_none() && !self.capturing {
            self.reader = None;
        }
        state
    }

    fn search(&mut self) -> Option<bool> {
        if self.reader.is_none() {
            self.reader = ButtonReader::new()
                .inspect_err(|e| log::warn!("could not start UI Automation: {e}"))
                .ok();
        }
        self.reader.as_mut()?.search(&self.windows)
    }

    /// Leaves a trace of a Teams language or version whose button we cannot read.
    fn note_if_unreadable(&mut self, button: Option<bool>) {
        if !self.capturing || button.is_some() {
            self.unreadable_since = None;
            self.noted = self.noted && self.capturing;
            return;
        }
        let since = *self.unreadable_since.get_or_insert_with(Instant::now);
        if !self.noted && since.elapsed() >= UNREADABLE_NOTE {
            // Also true on the join screen, which has no such button.
            log::info!("Teams is recording but shows no mic button we can read");
            self.noted = true;
        }
    }
}

/// Whether the meeting that just ended had the user muted.
fn left_muted(before: Option<bool>, now: Option<bool>) -> bool {
    before == Some(true) && now.is_none()
}

/// Teams opens the Windows mute when a call starts with its own mic open, which
/// would lose the mute the user joined with. Returns whether it was undone.
fn undo_teams_opening(app: &AppHandle) -> bool {
    if !crate::mute::was_opened_elsewhere(app) {
        return false;
    }
    log::info!("Teams opened the Windows mic while joining; muting it again");
    crate::mute::set_windows(app, true)
        .inspect_err(|e| log::error!("could not mute the Windows mic again: {e}"))
        .is_ok()
}

fn run(app: AppHandle) {
    crate::audio::ensure_com();
    let mut watcher = Watcher::default();
    let mut meeting = None;
    let mut windows_checked = None;
    let mut undone = 0;
    // The meeting ended muted, but Teams never stopped recording.
    let mut may_return = false;
    loop {
        let active = crate::config::follows_teams(&app);
        let mutes_teams = active && crate::config::mic_mute_call_shortcut(&app);
        let state = if active {
            watcher.poll()
        } else {
            watcher = Watcher::default();
            None
        };
        if state.is_some() != meeting.is_some() {
            let edge = if state.is_some() { "detected" } else { "ended" };
            log::info!("Teams meeting {edge}");
        }
        // Before dropping the Teams state, so the mic never shows as open. A
        // pending press already knows what it wants.
        if mutes_teams && left_muted(meeting, state) && !crate::callmute::is_busy() {
            // A mute that was already there is not ours to lift later.
            may_return = !crate::mute::mic_state(&app).windows;
            if let Err(e) = crate::mute::set_windows(&app, true) {
                log::error!("could not keep the mic muted after the meeting: {e}");
            }
        }
        if state != meeting {
            crate::mute::set_teams(&app, state);
        }
        let joined = meeting.is_none() && state.is_some();
        meeting = state;

        if !watcher.capturing {
            undone = 0;
            may_return = false;
        }
        let joining = mutes_teams
            && undone < MAX_UNDONE
            && watcher.capturing
            && (joined || state.is_none())
            && crate::mute::mic_state(&app).windows;
        if joining && undo_teams_opening(&app) {
            undone += 1;
        }
        // Not while a change is being applied: the value read could be old. Nor
        // while joining muted: an opening read here would pass for the user's.
        if active && !joining && (joined || is_due(windows_checked)) && !crate::callmute::is_busy()
        {
            crate::mute::follow_windows(&app);
            windows_checked = Some(Instant::now());
        }
        if crate::mute::take_lock_mute() {
            may_return = false;
        }
        let hands_over = joined && mutes_teams && !crate::mute::is_held();
        if hands_over && crate::mute::mic_state(&app).windows {
            // After a false end the mute is ours, so Teams has the last word.
            let muted = !may_return || state == Some(true);
            crate::callmute::hand_over(&app, muted);
        }
        if joined {
            may_return = false;
        }
        thread::sleep(if state.is_some() || joining {
            READ_INTERVAL
        } else {
            SEARCH_INTERVAL
        });
    }
}

/// Spawns the thread that follows Teams meetings. It idles while nothing needs
/// them, see `config::follows_teams`.
pub fn start(app: &AppHandle) {
    let handle = app.clone();
    thread::Builder::new()
        .name("teams-meeting".into())
        .spawn(move || run(handle))
        .map(|_| ())
        .unwrap_or_else(|e| log::error!("could not spawn the Teams thread: {e}"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read-only look at the Teams on this machine. Run it during a meeting to
    /// check the button text of another Teams version or language.
    #[test]
    #[ignore]
    fn reads_the_running_teams() {
        crate::audio::ensure_com();
        let mut watcher = Watcher::default();
        let started = Instant::now();
        let state = watcher.poll();
        println!(
            "windows={} capturing={} state={state:?} in {:?}",
            watcher.windows.len(),
            watcher.capturing,
            started.elapsed()
        );
    }

    #[test]
    fn the_button_offers_the_opposite_of_the_state() {
        assert_eq!(
            parse_button("Ativar\u{a0}mudo do\u{a0}microfone"),
            Some(false)
        );
        assert_eq!(
            parse_button("Desativar\u{a0}mudo do\u{a0}microfone"),
            Some(true)
        );
        assert_eq!(parse_button("Mute mic"), Some(false));
        assert_eq!(parse_button("Unmute mic"), Some(true));
    }

    #[test]
    fn an_empty_or_unknown_name_is_not_a_state() {
        for name in ["", "Muted", "Ativar câmera", "Mikrofon stummschalten"] {
            assert_eq!(parse_button(name), None, "{name}");
        }
    }

    #[test]
    fn with_several_calls_one_open_button_means_open() {
        assert_eq!(combine([]), None);
        assert_eq!(combine([None, None]), None);
        assert_eq!(combine([None, Some(true)]), Some(true));
        assert_eq!(combine([Some(true), Some(true)]), Some(true));
        assert_eq!(combine([Some(true), Some(false)]), Some(false));
    }

    #[test]
    fn a_new_window_is_searched_often_and_a_settled_one_rarely() {
        let secs = Duration::from_secs;
        assert!(rescan_due(secs(1), secs(0)));
        assert!(rescan_due(secs(1), secs(9)));
        assert!(!rescan_due(secs(1), secs(11)));
        assert!(rescan_due(secs(5), secs(11)));
        assert!(!rescan_due(Duration::from_millis(900), secs(0)));
    }

    #[test]
    fn only_a_meeting_left_muted_passes_its_mute_on() {
        assert!(left_muted(Some(true), None));
        assert!(!left_muted(Some(false), None));
        assert!(!left_muted(None, None));
        assert!(!left_muted(Some(true), Some(false)));
    }

    #[test]
    fn a_meeting_needs_both_signals() {
        let t = Instant::now();
        assert_eq!(Tracker::default().observe(t, true, None), None);
        assert_eq!(Tracker::default().observe(t, false, Some(true)), None);
        assert_eq!(Tracker::default().observe(t, true, Some(true)), Some(true));
    }

    #[test]
    fn losing_one_signal_is_tolerated_for_two_seconds() {
        let t = Instant::now();
        let s = |ms| t + Duration::from_millis(ms);
        let mut headset_swap = Tracker::default();
        headset_swap.observe(t, true, Some(true));
        assert_eq!(headset_swap.observe(s(100), false, Some(true)), Some(true));
        assert_eq!(headset_swap.observe(s(1900), true, Some(true)), Some(true));
        // The grace restarts after a recovery, and the last state is kept.
        assert_eq!(headset_swap.observe(s(3000), true, None), Some(true));
        assert_eq!(headset_swap.observe(s(4900), true, None), Some(true));
        assert_eq!(headset_swap.observe(s(5100), true, None), None);
    }

    #[test]
    fn losing_both_signals_ends_the_meeting_at_once() {
        let t = Instant::now();
        let mut tracker = Tracker::default();
        tracker.observe(t, true, Some(true));
        assert_eq!(tracker.observe(t, false, None), None);
    }
}
