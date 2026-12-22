//! Enumerates audio endpoints and reports the current default device.
//!
//! Unplugged and disabled endpoints are listed too, not just active ones: a
//! headset that goes to sleep would otherwise vanish from the list and from the
//! cycle order, losing its place until it came back.

use std::ffi::c_void;

use serde::Serialize;
use windows::core::{HRESULT, HSTRING, PROPVARIANT, PWSTR};
use windows::Win32::Devices::FunctionDiscovery::{
    PKEY_Device_EnumeratorName, PKEY_Device_FriendlyName,
};
use windows::Win32::Foundation::{ERROR_NOT_FOUND, E_INVALIDARG};
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, EDataFlow, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
    DEVICE_STATE, DEVICE_STATE_ACTIVE, DEVICE_STATE_DISABLED, DEVICE_STATE_NOTPRESENT,
    DEVICE_STATE_UNPLUGGED,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, STGM_READ};

/// A playback or recording endpoint exposed to the frontend.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AudioDevice {
    /// Stable endpoint id (used as the key for switching).
    pub id: String,
    /// Human-friendly name, e.g. "Speakers (Realtek Audio)".
    pub name: String,
    /// `"output"` for render endpoints, `"input"` for capture endpoints.
    pub direction: &'static str,
    /// Whether this is the current default (console role) device.
    pub is_default: bool,
    /// `"active"`, `"unplugged"` or `"disabled"`. Only an active endpoint can
    /// be made the default or carry a volume level.
    pub state: &'static str,
    /// Whether the endpoint is fed by a Bluetooth device (`BTHENUM` enumerator).
    pub is_bluetooth: bool,
    /// The paired Bluetooth device this endpoint belongs to (`AA:BB:CC:DD:EE:FF`),
    /// used to correlate with [`super::bluetooth::BtDevice`]. `None` when not
    /// Bluetooth or when the MAC cannot be read.
    pub bt_mac: Option<String>,
}

impl AudioDevice {
    pub fn is_available(&self) -> bool {
        self.state == "active"
    }
}

/// Which endpoints to enumerate.
///
/// `NOTPRESENT` is deliberately left out — that means the driver is gone, so
/// the endpoint is not something the user can pick again by plugging anything
/// back in.
pub(crate) const LISTED_STATES: u32 =
    DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0 | DEVICE_STATE_DISABLED.0;

/// Lists output and input endpoints — active, unplugged and disabled — marking
/// the current defaults.
pub fn list_devices() -> windows::core::Result<Vec<AudioDevice>> {
    super::ensure_com();
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let mut devices = Vec::new();
        collect(&enumerator, eRender, "output", &mut devices)?;
        collect(&enumerator, eCapture, "input", &mut devices)?;
        correlate_bluetooth(&mut devices);
        Ok(devices)
    }
}

/// Fills `bt_mac` on the Bluetooth endpoints by matching the paired device's
/// name against the part in parentheses of the endpoint friendly name — the
/// property store does not expose the pairing MAC directly.
fn correlate_bluetooth(devices: &mut [AudioDevice]) {
    if !devices.iter().any(|d| d.is_bluetooth) {
        return;
    }
    let paired = super::bluetooth::list_devices().devices;
    for device in devices.iter_mut().filter(|d| d.is_bluetooth) {
        let Some(close) = device.name.rfind('(') else {
            continue;
        };
        let Some(bt_name) = device.name.get(close + 1..device.name.len() - 1) else {
            continue;
        };
        if let Some(matched) = paired.iter().find(|b| b.name == bt_name) {
            device.bt_mac = Some(matched.mac.clone());
        }
    }
}

/// The current default output (render) device, if any.
pub fn default_output() -> windows::core::Result<Option<AudioDevice>> {
    Ok(list_devices()?
        .into_iter()
        .find(|d| d.direction == "output" && d.is_default))
}

/// What Windows still remembers about an endpoint id.
///
/// The id is not stable: a driver update or a USB device moved to another port
/// gives the same hardware a new one, leaving the old id behind. The frontend
/// uses this to tell a favorite that is gone for good from one that is merely
/// missing from a list snapshot.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedEndpoint {
    pub id: String,
    /// Friendly name, when Windows can still read it.
    pub name: Option<String>,
    /// `"active"`, `"unplugged"`, `"disabled"`, `"notpresent"` (driver gone,
    /// still in the registry) or `"missing"` (not known at all).
    pub state: &'static str,
}

/// Looks up each id directly, so endpoints that `list_devices` leaves out
/// (`NOTPRESENT`) are still resolved.
pub fn resolve_endpoints(ids: &[String]) -> windows::core::Result<Vec<ResolvedEndpoint>> {
    super::ensure_com();
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        Ok(ids.iter().map(|id| resolve(&enumerator, id)).collect())
    }
}

unsafe fn resolve(enumerator: &IMMDeviceEnumerator, id: &str) -> ResolvedEndpoint {
    let device = match enumerator.GetDevice(&HSTRING::from(id)) {
        Ok(device) => device,
        Err(e) => {
            return ResolvedEndpoint {
                id: id.to_string(),
                name: None,
                state: lookup_failure_state(e.code()),
            }
        }
    };
    ResolvedEndpoint {
        id: id.to_string(),
        name: friendly_name(&device),
        // Same rule as `collect`: a state that cannot be read is never
        // `notpresent`, or a transient COM failure would look like a device
        // that is gone for good.
        state: device
            .GetState()
            .map(resolved_state_name)
            .unwrap_or("unplugged"),
    }
}

/// Only "Windows has never heard of this id" is `missing`. Any other failure is
/// treated like an unreadable `GetState`: during topology churn a device that
/// still exists can fail a lookup, and calling it missing would let the
/// frontend re-point its favorite at something else.
fn lookup_failure_state(code: HRESULT) -> &'static str {
    if code == ERROR_NOT_FOUND.to_hresult() || code == E_INVALIDARG {
        "missing"
    } else {
        "unplugged"
    }
}

unsafe fn friendly_name(device: &IMMDevice) -> Option<String> {
    device
        .OpenPropertyStore(STGM_READ)
        .ok()
        .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName).ok())
        .and_then(|prop| propvariant_to_string(&prop))
}

/// Maps a Windows endpoint state to the string the frontend uses.
fn state_name(state: DEVICE_STATE) -> &'static str {
    match state {
        DEVICE_STATE_UNPLUGGED => "unplugged",
        DEVICE_STATE_DISABLED => "disabled",
        _ => "active",
    }
}

/// [`state_name`] plus `NOTPRESENT`, which only a direct lookup can see.
fn resolved_state_name(state: DEVICE_STATE) -> &'static str {
    if state == DEVICE_STATE_NOTPRESENT {
        "notpresent"
    } else {
        state_name(state)
    }
}

unsafe fn collect(
    enumerator: &IMMDeviceEnumerator,
    flow: EDataFlow,
    direction: &'static str,
    out: &mut Vec<AudioDevice>,
) -> windows::core::Result<()> {
    // GetDefaultAudioEndpoint fails when there is no default for the flow
    // (e.g. no microphone). Treat that as "nothing is default".
    let default_id = enumerator
        .GetDefaultAudioEndpoint(flow, eConsole)
        .ok()
        .and_then(|device| device.GetId().ok())
        .and_then(|id| take_pwstr(id));

    let collection = enumerator.EnumAudioEndpoints(
        flow,
        windows::Win32::Media::Audio::DEVICE_STATE(LISTED_STATES),
    )?;
    let count = collection.GetCount()?;
    for i in 0..count {
        let device = collection.Item(i)?;
        let id = match device.GetId().ok().and_then(|p| take_pwstr(p)) {
            Some(id) => id,
            None => continue,
        };
        let name = friendly_name(&device).unwrap_or_else(|| "Unknown device".to_string());

        // BTHENUM marks Bluetooth-fed endpoints. The endpoint property store
        // does not expose the paired device's MAC (PKEY_Device_InstanceId is
        // empty here), so correlation happens in `list_devices` by name.
        let is_bluetooth = device
            .OpenPropertyStore(STGM_READ)
            .ok()
            .and_then(|store| store.GetValue(&PKEY_Device_EnumeratorName).ok())
            .and_then(|prop| propvariant_to_string(&prop))
            .is_some_and(|v| v == "BTHENUM");

        // An endpoint whose state cannot be read is treated as unplugged: a
        // failing `GetState` means the COM object is mid-teardown (topology
        // churn while a Bluetooth device negotiates), and rendering it as
        // *active* produced ghost rows — a disabled HDMI output flashing into
        // the list for the length of the handshake. Dimmed-and-hidden beats a
        // phantom device; a genuinely working endpoint essentially never
        // fails this call.
        let state = device.GetState().map(state_name).unwrap_or("unplugged");

        out.push(AudioDevice {
            is_default: default_id.as_deref() == Some(id.as_str()),
            id,
            name,
            direction,
            state,
            is_bluetooth,
            bt_mac: None,
        });
    }
    Ok(())
}

/// Reads a COM-allocated wide string into an owned `String` and frees it.
pub(super) unsafe fn take_pwstr(p: PWSTR) -> Option<String> {
    if p.is_null() {
        return None;
    }
    let s = p.to_string().ok();
    CoTaskMemFree(Some(p.0 as *const c_void));
    s
}

pub(crate) unsafe fn propvariant_to_string(prop: &PROPVARIANT) -> Option<String> {
    PropVariantToStringAlloc(prop)
        .ok()
        .and_then(|p| take_pwstr(p))
}

#[cfg(test)]
mod tests {
    use super::{lookup_failure_state, resolved_state_name, state_name};
    use windows::Win32::Foundation::{ERROR_NOT_FOUND, E_FAIL, E_INVALIDARG};
    use windows::Win32::Media::Audio::{
        DEVICE_STATE, DEVICE_STATE_ACTIVE, DEVICE_STATE_DISABLED, DEVICE_STATE_NOTPRESENT,
        DEVICE_STATE_UNPLUGGED,
    };

    #[test]
    fn a_direct_lookup_can_see_not_present() {
        assert_eq!(resolved_state_name(DEVICE_STATE_NOTPRESENT), "notpresent");
        assert_eq!(resolved_state_name(DEVICE_STATE_UNPLUGGED), "unplugged");
        assert_eq!(resolved_state_name(DEVICE_STATE_ACTIVE), "active");
    }

    #[test]
    fn maps_the_states_the_ui_distinguishes() {
        assert_eq!(state_name(DEVICE_STATE_ACTIVE), "active");
        assert_eq!(state_name(DEVICE_STATE_UNPLUGGED), "unplugged");
        assert_eq!(state_name(DEVICE_STATE_DISABLED), "disabled");
    }

    #[test]
    fn treats_anything_unexpected_as_active() {
        // Better to offer a device and have the switch fail than to hide one
        // that works.
        assert_eq!(state_name(DEVICE_STATE_NOTPRESENT), "active");
        assert_eq!(state_name(DEVICE_STATE(0)), "active");
    }

    /// Live check that a direct lookup resolves listed endpoints and reports an
    /// unknown id as missing: run with `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn resolves_listed_and_unknown_ids() {
        let listed = super::list_devices().unwrap();
        let mut ids: Vec<String> = listed.iter().map(|d| d.id.clone()).collect();
        ids.push("{0.0.0.00000000}.{00000000-0000-0000-0000-000000000000}".to_string());
        let resolved = super::resolve_endpoints(&ids).unwrap();
        for (device, endpoint) in listed.iter().zip(&resolved) {
            assert_eq!(endpoint.name.as_deref(), Some(device.name.as_str()));
            assert_eq!(endpoint.state, device.state);
        }
        assert_eq!(resolved.last().unwrap().state, "missing");
    }

    #[test]
    fn only_a_not_found_lookup_means_missing() {
        // Measured: a well-formed id Windows has forgotten gives ERROR_NOT_FOUND,
        // a malformed one E_INVALIDARG.
        assert_eq!(
            lookup_failure_state(ERROR_NOT_FOUND.to_hresult()),
            "missing"
        );
        assert_eq!(lookup_failure_state(E_INVALIDARG), "missing");
        // Anything else is a transient COM failure: the device may well exist.
        assert_eq!(lookup_failure_state(E_FAIL), "unplugged");
    }

    /// Live check that Bluetooth endpoints get flagged and correlated with
    /// their paired device: run with `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn marks_bluetooth_endpoints() {
        for device in super::list_devices().unwrap().into_iter() {
            if device.is_bluetooth {
                println!("{} -> {:?}", device.name, device.bt_mac);
            }
        }
    }
}
