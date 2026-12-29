//! Runs the app as a child process, so that a crash (a GPU driver fault, say) frees the keyboard
//! shortcuts and brings the app back instead of leaving a mess.

use crate::{daemon, hotkey, hush};
use anyhow::Result;
use std::process::{Command, ExitStatus};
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
    let watch = Watch::new()?;
    let mut crashes: Vec<Instant> = Vec::new();
    loop {
        let mut command = Command::new(&program);
        command.env(CHILD, "1");
        let status = watch.run(&mut command)?;
        // Ordinary errors (bad settings, already running) have already been reported.
        if let Some(code) = ordinary(status) {
            return Ok(code);
        }
        if let Err(e) = hotkey::release_stale() {
            eprintln!("freeing the shortcuts: {e:#}");
        }
        crashes.retain(|t| t.elapsed() < CRASH_WINDOW);
        crashes.push(Instant::now());
        if crashes.len() >= MAX_CRASHES {
            daemon::notify(
                "LocalWhisper keeps crashing",
                &format!("It has been stopped ({status})."),
            );
            // Otherwise the new process does this when it starts.
            hush::release_stale();
            #[cfg(target_os = "linux")]
            hush::wait();
            return Ok(1);
        }
        daemon::notify(
            "LocalWhisper crashed and was restarted",
            &status.to_string(),
        );
    }
}

#[cfg(target_os = "linux")]
fn ordinary(status: ExitStatus) -> Option<i32> {
    status.code()
}

/// Windows has an exit code after a crash too: one of the system's error numbers, all of which have
/// the upper bits set. 3 is what the C library uses when it gives up.
#[cfg(windows)]
fn ordinary(status: ExitStatus) -> Option<i32> {
    status.code().filter(|&code| code >= 0 && code != 3)
}

#[cfg(windows)]
use crate::windows::Watch;

/// Passes on the wish to quit, and ends the app if this process is killed.
#[cfg(target_os = "linux")]
struct Watch(std::sync::Arc<std::sync::atomic::AtomicI32>);

#[cfg(target_os = "linux")]
impl Watch {
    fn new() -> Result<Self> {
        let this = Self(Default::default());
        let pid = this.0.clone();
        let mut signals = signal_hook::iterator::Signals::new([
            signal_hook::consts::SIGINT,
            signal_hook::consts::SIGTERM,
        ])?;
        std::thread::spawn(move || {
            for _ in signals.forever() {
                match pid.load(std::sync::atomic::Ordering::SeqCst) {
                    0 => crate::quit(0),
                    // SAFETY: plain kill(2) on a child that has not been waited for yet.
                    child => unsafe { libc::kill(child, libc::SIGTERM) },
                };
            }
        });
        Ok(this)
    }

    fn run(&self, command: &mut Command) -> Result<ExitStatus> {
        use std::os::unix::process::CommandExt;
        use std::sync::atomic::Ordering;
        // SAFETY: prctl is async-signal-safe. The child ends with us if we are killed.
        unsafe {
            command.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                Ok(())
            });
        }
        let mut child = anyhow::Context::context(command.spawn(), "starting the app")?;
        self.0.store(child.id() as i32, Ordering::SeqCst);
        let status = child.wait()?;
        self.0.store(0, Ordering::SeqCst);
        Ok(status)
    }
}
