//! How the commands of this program reach the running app.

use crate::paths;
use anyhow::{Context, Result, bail};
use std::os::unix::net::{UnixListener, UnixStream};
use std::time::Duration;

/// Doubles as the single-instance lock.
pub struct Listener(UnixListener);

impl Listener {
    pub fn open() -> Result<Self> {
        let path = paths::socket();
        if connect().is_ok() {
            bail!("LocalWhisper is already running");
        }
        let _ = std::fs::remove_file(&path);
        UnixListener::bind(&path)
            .map(Self)
            .with_context(|| format!("opening {}", path.display()))
    }
}

impl Iterator for Listener {
    type Item = UnixStream;

    fn next(&mut self) -> Option<UnixStream> {
        let stream = self.0.incoming().flatten().next()?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        Some(stream)
    }
}

pub fn connect() -> Result<UnixStream> {
    Ok(UnixStream::connect(paths::socket())?)
}

pub fn close() {
    let _ = std::fs::remove_file(paths::socket());
}
