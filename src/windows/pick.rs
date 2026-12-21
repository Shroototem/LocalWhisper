//! Windows' own "open file" window.

use anyhow::{Result, bail};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::Controls::Dialogs::{
    CommDlgExtendedError, GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY,
    OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
use windows::core::{HSTRING, PCWSTR, PWSTR};

/// Waits for the user. `None` when they cancel.
pub fn file(title: &str, kind: &str, patterns: &[&str]) -> Result<Option<PathBuf>> {
    // Pairs of a name and its patterns, each with a zero behind it, and one more at the end.
    let filter = format!("{kind}\0{}\0All files\0*.*\0\0", patterns.join(";"));
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let title = HSTRING::from(title);
    let mut path = vec![0u16; 1 << 15];
    // SAFETY: all pointers are valid until the call returns, and the buffer is as long as it says.
    let picked = unsafe {
        // Some of what plugs into this window needs it. The thread ends soon after.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        // The settings window, which waits meanwhile.
        let mut owner = GetForegroundWindow();
        let mut process = 0;
        GetWindowThreadProcessId(owner, Some(&mut process));
        if process != std::process::id() {
            owner = Default::default();
        }
        let mut ask = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: owner,
            lpstrFilter: PCWSTR(filter.as_ptr()),
            lpstrFile: PWSTR(path.as_mut_ptr()),
            nMaxFile: path.len() as u32,
            lpstrTitle: PCWSTR(title.as_ptr()),
            Flags: OFN_EXPLORER
                | OFN_FILEMUSTEXIST
                | OFN_PATHMUSTEXIST
                | OFN_HIDEREADONLY
                // Paths of this program may depend on the current folder.
                | OFN_NOCHANGEDIR,
            ..Default::default()
        };
        GetOpenFileNameW(&mut ask).as_bool()
    };
    if !picked {
        // SAFETY: takes no pointers.
        return match unsafe { CommDlgExtendedError() }.0 {
            0 => Ok(None),
            code => bail!("the file window did not open (error {code})"),
        };
    }
    let length = path.iter().position(|unit| *unit == 0).unwrap_or(0);
    Ok(Some(OsString::from_wide(&path[..length]).into()))
}
