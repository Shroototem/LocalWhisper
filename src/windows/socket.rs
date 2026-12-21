//! How the commands of this program reach the running app: a named pipe.

use crate::windows::handle;
use anyhow::{Context, Result, bail};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::windows::io::{FromRawHandle, RawHandle};
use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED,
};
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FlushFileBuffers, PIPE_ACCESS_DUPLEX,
};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT, WaitNamedPipeW,
};
use windows::core::{Error, HSTRING};

/// Every user has their own.
fn name() -> String {
    let user = std::env::var("USERNAME").unwrap_or_default();
    format!(r"\\.\pipe\localwhisper-{}", user.replace('\\', "-"))
}

/// Doubles as the single-instance lock.
pub struct Listener(File);

impl Listener {
    pub fn open() -> Result<Self> {
        match pipe(true) {
            Ok(pipe) => Ok(Self(pipe)),
            Err(e) if e.code() == ERROR_ACCESS_DENIED.to_hresult() => {
                bail!("LocalWhisper is already running")
            }
            Err(e) => Err(e).context("opening the pipe for commands"),
        }
    }
}

/// One end of a new connection. Nobody has to be at the other one yet.
fn pipe(first: bool) -> windows::core::Result<File> {
    let mut mode = PIPE_ACCESS_DUPLEX;
    if first {
        mode |= FILE_FLAG_FIRST_PIPE_INSTANCE;
    }
    let kind = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    let size = 1 << 16;
    // SAFETY: the name lives until the call returns, and the new handle has no other owner.
    unsafe {
        let pipe = CreateNamedPipeW(
            &HSTRING::from(name()),
            mode,
            kind,
            PIPE_UNLIMITED_INSTANCES,
            size,
            size,
            0,
            None,
        );
        if pipe.is_invalid() {
            return Err(Error::from_thread());
        }
        Ok(File::from_raw_handle(pipe.0 as RawHandle))
    }
}

impl Iterator for Listener {
    type Item = Stream;

    fn next(&mut self) -> Option<Stream> {
        loop {
            // SAFETY: the handle is open.
            let connected = unsafe { ConnectNamedPipe(handle(&self.0), None) };
            let fine = match &connected {
                Ok(()) => true,
                Err(e) if e.code() == ERROR_PIPE_CONNECTED.to_hresult() => true,
                // Already gone again.
                Err(e) if e.code() == ERROR_NO_DATA.to_hresult() => false,
                Err(e) => {
                    eprintln!("commands do not work any more: {e}");
                    return None;
                }
            };
            let next = pipe(false)
                .inspect_err(|e| eprintln!("commands do not work any more: {e}"))
                .ok()?;
            let stream = Stream(std::mem::replace(&mut self.0, next));
            if fine {
                return Some(stream);
            }
        }
    }
}

/// The app's end of a connection.
pub struct Stream(File);

impl Read for Stream {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buffer)
    }
}

impl Write for Stream {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

impl Drop for Stream {
    /// Windows throws away what has not been read when a pipe is closed.
    fn drop(&mut self) {
        // SAFETY: the handle is open.
        let _ = unsafe { FlushFileBuffers(handle(&self.0)) };
    }
}

pub fn connect() -> Result<File> {
    let name = name();
    loop {
        match OpenOptions::new().read(true).write(true).open(&name) {
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY.0 as i32) => {
                // SAFETY: the name lives until the call returns.
                if !unsafe { WaitNamedPipeW(&HSTRING::from(&name), 2_000) }.as_bool() {
                    bail!("the app does not answer");
                }
            }
            opened => return Ok(opened?),
        }
    }
}

/// Nothing outlives the process.
pub fn close() {}
