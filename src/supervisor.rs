//! Runs the app as a child process, so that a crash (a GPU driver fault, say) frees the keyboard
//! shortcuts and brings the app back instead of leaving a mess.

use crate::{daemon, hotkey, hush};
use anyhow::{Context, Result};
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant};

const CHILD: &str = "LOCALWHISPER_CHILD";
const MAX_CRASHES: usize = 3;
const CRASH_WINDOW: Duration = Duration::from_secs(60);

pub fn is_child() -> bool {
    std::env::var_os(CHILD).is_some()
}

/// Returns the exit code for the whole program.
pub fn run() -> Result<i32> {
    // Resolved once: after a rebuild this path leads to the new program.
    let program = std::env::current_exe()?;
    let pid = Arc::new(AtomicI32::new(0));
    {
        let pid = pid.clone();
        let mut signals = signal_hook::iterator::Signals::new([
            signal_hook::consts::SIGINT,
            signal_hook::consts::SIGTERM,
        ])?;
        std::thread::spawn(move || {
            for _ in signals.forever() {
                match pid.load(Ordering::SeqCst) {
                    0 => crate::quit(0),
                    // SAFETY: plain kill(2) on a child that has not been waited for yet.
                    child => unsafe { libc::kill(child, libc::SIGTERM) },
                };
            }
        });
    }
    let mut crashes: Vec<Instant> = Vec::new();
    loop {
        let mut command = Command::new(&program);
        command.env(CHILD, "1");
        // SAFETY: prctl is async-signal-safe. The child ends with us if we are killed.
        unsafe {
            command.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                Ok(())
            });
        }
        let mut child = command.spawn().context("starting the app")?;
        pid.store(child.id() as i32, Ordering::SeqCst);
        let status = child.wait()?;
        pid.store(0, Ordering::SeqCst);

        // Ordinary errors (bad settings, already running) have already been reported.
        if let Some(code) = status.code() {
            return Ok(code);
        }
        if let Err(e) = hotkey::release_stale() {
            eprintln!("freeing the shortcuts: {e:#}");
        }
        hush::release_stale();
        crashes.retain(|t| t.elapsed() < CRASH_WINDOW);
        crashes.push(Instant::now());
        if crashes.len() >= MAX_CRASHES {
            daemon::notify(
                "LocalWhisper keeps crashing",
                &format!("It has been stopped ({status})."),
            );
            return Ok(1);
        }
        daemon::notify(
            "LocalWhisper crashed and was restarted",
            &status.to_string(),
        );
    }
}
