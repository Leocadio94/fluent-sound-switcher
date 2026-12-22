//! Which processes are recording right now, from the capture audio sessions.

use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::{
    eCapture, AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2, IMMDevice,
    IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

/// Whether a process named `exe` has an active capture session on any microphone.
pub fn is_capturing(exe: &str) -> windows::core::Result<bool> {
    super::ensure_com();
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let devices = enumerator.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        for index in 0..devices.GetCount()? {
            // An endpoint can vanish between the listing and here; the others
            // still have an answer.
            let found = devices
                .Item(index)
                .and_then(|device| records_on(&device, exe));
            if found.unwrap_or(false) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

unsafe fn records_on(device: &IMMDevice, exe: &str) -> windows::core::Result<bool> {
    let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
    let sessions = manager.GetSessionEnumerator()?;
    for index in 0..sessions.GetCount()? {
        let session = sessions.GetSession(index)?;
        if session.GetState()? != AudioSessionStateActive {
            continue;
        }
        let pid = session.cast::<IAudioSessionControl2>()?.GetProcessId();
        if pid
            .ok()
            .and_then(|pid| process_path(pid))
            .is_some_and(|path| is_exe(&path, exe))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

unsafe fn process_path(pid: u32) -> Option<String> {
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut buffer = [0u16; 1024];
    let mut len = buffer.len() as u32;
    let read = QueryFullProcessImageNameW(
        process,
        PROCESS_NAME_WIN32,
        PWSTR(buffer.as_mut_ptr()),
        &mut len,
    );
    let _ = CloseHandle(process);
    read.ok()?;
    Some(String::from_utf16_lossy(&buffer[..len as usize]))
}

fn is_exe(path: &str, exe: &str) -> bool {
    path.rsplit('\\')
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case(exe))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_only_the_file_name_ignoring_case() {
        assert!(is_exe(r"C:\Apps\MS-Teams.exe", "ms-teams.exe"));
        assert!(!is_exe(r"C:\ms-teams.exe\other.exe", "ms-teams.exe"));
        assert!(!is_exe(r"C:\Apps\not-ms-teams.exe", "ms-teams.exe"));
    }
}
