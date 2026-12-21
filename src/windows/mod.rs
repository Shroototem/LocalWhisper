//! What only Windows needs. The other files in this folder replace the ones of the same name in the
//! folder above.

pub mod hook;
pub mod keys;
pub mod overlay;
pub mod registry;
pub mod tray;

use anyhow::{Context, Result};
use std::os::windows::io::AsRawHandle;
use std::process::{Command, ExitStatus};
use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
    SetStdHandle,
};
use windows::Win32::System::Diagnostics::Debug::{
    SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE, TerminateProcess,
};
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;
use windows::core::{HSTRING, PCWSTR, w};

/// End the process at once, but not before its last notification has been seen.
pub fn end(code: i32) -> ! {
    tray::finish();
    // SAFETY: takes no pointers and does not return.
    unsafe {
        let _ = TerminateProcess(GetCurrentProcess(), code as u32);
    }
    std::process::abort()
}

/// Print to the terminal this was started from. Windows does not connect a program that has windows
/// by itself, unless its output goes to a file or another program.
pub fn use_terminal() {
    // SAFETY: plain calls. The handles stay open until the process ends.
    unsafe {
        let missing = [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE]
            .map(|which| GetStdHandle(which).is_ok_and(|h| !h.is_invalid()))
            .map(|there| !there);
        if missing == [false; 2] || AttachConsole(ATTACH_PARENT_PROCESS).is_err() {
            return;
        }
        for (which, missing) in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE]
            .into_iter()
            .zip(missing)
        {
            let console = CreateFileW(
                w!("CONOUT$"),
                (GENERIC_READ | GENERIC_WRITE).0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                Default::default(),
                None,
            );
            if missing && let Ok(console) = console {
                let _ = SetStdHandle(which, console);
            }
        }
    }
}

/// Let the window of another process come to the front, which only works right after a click here.
/// `u32::MAX` stands for any process.
pub fn let_come_forward(process: u32) {
    // SAFETY: takes no pointers.
    let _ = unsafe { AllowSetForegroundWindow(process) };
}

/// Ends the app if this process is killed.
pub struct Watch;

impl Watch {
    pub fn new() -> Result<Self> {
        // SAFETY: the pointer is valid for the given size. The job is left open: Windows closes it
        // when this process ends, and that ends the others in it.
        unsafe {
            // No window that says the program has stopped working. The supervisor deals with it.
            SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
            let job = CreateJobObjectW(None, PCWSTR::null())?;
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of_val(&limits) as u32,
            )?;
            // Its children are in it too.
            if let Err(e) = AssignProcessToJobObject(job, GetCurrentProcess()) {
                eprintln!("the app would survive this process: {e}");
            }
        }
        Ok(Self)
    }

    pub fn run(&self, command: &mut Command) -> Result<ExitStatus> {
        Ok(command.spawn().context("starting the app")?.wait()?)
    }
}

/// Exists while the settings window waits for a new dictation key.
pub const CAPTURING: &str = "Local\\LocalWhisper is waiting for a key";

/// Something all processes of LocalWhisper can see, by its name.
pub struct Lock(HANDLE);

impl Lock {
    pub fn new(name: &str) -> Result<Self> {
        // SAFETY: the name lives until the call returns.
        Ok(Self(unsafe {
            CreateMutexW(None, false, &HSTRING::from(name))?
        }))
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // SAFETY: the handle is ours and used nowhere else.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

pub fn lock_exists(name: &str) -> bool {
    // SAFETY: the name lives until the call returns, and the handle is closed once.
    unsafe {
        let found = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &HSTRING::from(name));
        found.is_ok_and(|lock| CloseHandle(lock).is_ok())
    }
}

/// For calls that want the handle of a Rust file.
pub fn handle(of: &impl AsRawHandle) -> HANDLE {
    HANDLE(of.as_raw_handle())
}
