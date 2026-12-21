//! While you dictate, other apps that listen to the same microphone hear silence.
//!
//! Muting the microphone itself would silence LocalWhisper too. So this mutes the other apps'
//! recordings of it, each of which has a volume of its own, and afterwards unmutes exactly those
//! again. Sound coming out of apps is never touched.

use crate::paths;
use anyhow::{Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator, eCapture,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::core::Interface;

/// Other apps' recordings stay muted while this lives.
#[derive(Serialize, Deserialize)]
pub struct Hush {
    /// Windows' own names of the recordings.
    muted: Vec<String>,
}

struct Session {
    device: usize,
    name: String,
    process: u32,
    volume: ISimpleAudioVolume,
}

impl Hush {
    /// Call once the microphone runs, so LocalWhisper's own recording can be told apart.
    pub fn start() -> Option<Self> {
        apart(Self::try_start)
            .inspect_err(|e| eprintln!("muting other apps' microphone: {e:#}"))
            .ok()
            .flatten()
    }

    fn try_start() -> Result<Option<Self>> {
        let sessions = sessions()?;
        let me = std::process::id();
        let own = sessions.iter().filter(|s| s.process == me);
        let devices: Vec<usize> = own.map(|s| s.device).collect();
        if devices.is_empty() {
            bail!("LocalWhisper's own recording is not listed");
        }
        let others: Vec<&Session> = sessions
            .iter()
            // 0 is Windows itself.
            .filter(|s| ![0, me].contains(&s.process) && devices.contains(&s.device))
            // SAFETY: takes no pointers.
            .filter(|s| unsafe { s.volume.GetMute() }.is_ok_and(|muted| !muted.as_bool()))
            .collect();
        if others.is_empty() {
            return Ok(None);
        }
        let hush = Self {
            muted: others.iter().map(|s| s.name.clone()).collect(),
        };
        // Written first, so a crash in between still leaves a way back.
        std::fs::write(paths::hushed(), serde_json::to_vec(&hush)?)?;
        for session in others {
            session.mute(true);
        }
        Ok(Some(hush))
    }
}

impl Session {
    fn mute(&self, mute: bool) {
        // SAFETY: a null pointer is allowed here.
        if let Err(e) = unsafe { self.volume.SetMute(mute, std::ptr::null()) } {
            eprintln!("changing the recording of process {}: {e}", self.process);
        }
    }
}

impl Drop for Hush {
    fn drop(&mut self) {
        let muted = std::mem::take(&mut self.muted);
        let unmute = move || -> Result<()> {
            for session in sessions()?.iter().filter(|s| muted.contains(&s.name)) {
                session.mute(false);
            }
            Ok(())
        };
        if let Err(e) = apart(unmute) {
            eprintln!("unmuting other apps' microphone: {e:#}");
        }
        let _ = std::fs::remove_file(paths::hushed());
    }
}

/// After a crash: unmute what the crashed app had muted.
pub fn release_stale() {
    let Ok(saved) = std::fs::read(paths::hushed()) else {
        return;
    };
    match serde_json::from_slice::<Hush>(&saved) {
        Ok(hush) => drop(hush),
        Err(_) => {
            let _ = std::fs::remove_file(paths::hushed());
        }
    }
}

/// On a thread of its own, because each has to choose once how it talks to Windows' sound system.
fn apart<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    let thread = std::thread::spawn(|| {
        // SAFETY: takes no pointers.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        work()
    });
    thread.join().map_err(|_| anyhow!("the thread ended"))?
}

/// Every recording of every microphone.
fn sessions() -> Result<Vec<Session>> {
    let mut found = Vec::new();
    // SAFETY: plain calls. The name is copied before its memory is freed.
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let devices = devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        for device in 0..devices.GetCount()? {
            let manager = devices.Item(device)?;
            let Ok(manager) = manager.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
                continue;
            };
            let list = manager.GetSessionEnumerator()?;
            for i in 0..list.GetCount()? {
                let control: IAudioSessionControl2 = list.GetSession(i)?.cast()?;
                let name = control.GetSessionInstanceIdentifier()?;
                found.push(Session {
                    device: device as usize,
                    name: name.to_string()?,
                    process: control.GetProcessId().unwrap_or(0),
                    volume: control.cast()?,
                });
                CoTaskMemFree(Some(name.0.cast()));
            }
        }
    }
    Ok(found)
}
