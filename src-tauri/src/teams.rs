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

const TEAMS_EXE: &str = "ms-teams.exe";
const MIC_BUTTON_ID: &str = "microphone-button";

/// Pace of the meeting search, and of the slower checks during a meeting.
const SEARCH_INTERVAL: Duration = Duration::from_secs(1);
const READ_INTERVAL: Duration = Duration::from_millis(150);
/// How long a meeting survives with only one of its two signals: swapping the
/// headset drops the session, and closing the compact window drops the button.
const LOST_GRACE: Duration = Duration::from_secs(2);
const UNREADABLE_WARNING: Duration = Duration::from_secs(10);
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

/// The Teams microphone button, found through UI Automation.
struct ButtonReader {
    automation: IUIAutomation2,
    is_mic_button: IUIAutomationCondition,
    button: Option<IUIAutomationElement>,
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
                button: None,
            })
        }
    }

    /// Reads the button found earlier, forgetting it once it stops answering.
    fn read(&mut self) -> Option<bool> {
        let name = unsafe { self.button.as_ref()?.CurrentName() };
        let muted = name.ok().and_then(|name| parse_button(&name.to_string()));
        if muted.is_none() {
            self.button = None;
        }
        muted
    }

    fn find(&mut self) -> Option<bool> {
        let mut window = HWND::default();
        loop {
            window = unsafe { FindWindowExW(None, window, w!("TeamsWebView"), None) }.ok()?;
            self.button = unsafe {
                self.automation
                    .ElementFromHandle(window)
                    .and_then(|root| root.FindFirst(TreeScope_Descendants, &self.is_mic_button))
                    .ok()
            };
            let muted = self.read();
            if muted.is_some() {
                return muted;
            }
        }
    }
}

#[derive(Default)]
struct Watcher {
    tracker: Tracker,
    /// Only alive while Teams records: a UI Automation client makes it maintain
    /// its accessibility tree.
    reader: Option<ButtonReader>,
    capturing: bool,
    session_checked: Option<Instant>,
    searched: Option<Instant>,
    unreadable_since: Option<Instant>,
    warned: bool,
}

fn is_due(last: Option<Instant>) -> bool {
    last.is_none_or(|at| at.elapsed() >= SEARCH_INTERVAL)
}

impl Watcher {
    fn poll(&mut self) -> Option<bool> {
        let mut button = self.reader.as_mut().and_then(ButtonReader::read);
        if button.is_none() || is_due(self.session_checked) {
            self.capturing = crate::audio::is_capturing(TEAMS_EXE).unwrap_or(false);
            self.session_checked = Some(Instant::now());
        }
        if self.capturing && button.is_none() && is_due(self.searched) {
            button = self.search();
            self.searched = Some(Instant::now());
        }
        self.warn_if_unreadable(button);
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
        self.reader.as_mut()?.find()
    }

    /// Covers a Teams language or version whose button we cannot read.
    fn warn_if_unreadable(&mut self, button: Option<bool>) {
        if !self.capturing || button.is_some() {
            self.unreadable_since = None;
            self.warned = self.warned && self.capturing;
            return;
        }
        let since = *self.unreadable_since.get_or_insert_with(Instant::now);
        if !self.warned && since.elapsed() >= UNREADABLE_WARNING {
            log::warn!("Teams is recording but its mic button cannot be read; muting in Windows");
            self.warned = true;
        }
    }
}

fn run(app: AppHandle) {
    crate::audio::ensure_com();
    let mut watcher = Watcher::default();
    let mut meeting = None;
    let mut windows_checked = None;
    loop {
        let state = if crate::config::mic_mute_call_shortcut(&app) {
            watcher.poll()
        } else {
            watcher = Watcher::default();
            None
        };
        if state.is_some() != meeting.is_some() {
            let edge = if state.is_some() { "detected" } else { "ended" };
            log::info!("Teams meeting {edge}");
        }
        if state != meeting {
            crate::mute::set_teams(&app, state);
        }
        let joined = meeting.is_none() && state.is_some();
        meeting = state;
        // Shows a mute made outside the app, e.g. by the CLI. Not while a change
        // is being applied: the value read could already be old.
        if state.is_some() && (joined || is_due(windows_checked)) && !crate::callmute::is_busy() {
            if let Ok(muted) = crate::audio::is_mic_muted() {
                crate::mute::observe_windows(&app, muted);
            }
            windows_checked = Some(Instant::now());
        }
        if joined && crate::mute::mic_state(&app).windows {
            crate::callmute::hand_over(&app);
        }
        thread::sleep(if state.is_some() {
            READ_INTERVAL
        } else {
            SEARCH_INTERVAL
        });
    }
}

/// Spawns the thread that follows Teams meetings. It idles while the
/// `micMuteCallShortcut` option is off.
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
