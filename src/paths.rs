//! Everything lives in one portable folder: the one holding `models/`.

use std::path::PathBuf;
use std::sync::OnceLock;

/// `$LOCALWHISPER_HOME`, else the nearest folder above the executable that contains `models/`,
/// else the executable's own folder. Found once, because a running program that is replaced by a new
/// build no longer knows where it is.
pub fn root() -> PathBuf {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(find_root).clone()
}

fn find_root() -> PathBuf {
    if let Some(home) = std::env::var_os("LOCALWHISPER_HOME") {
        return home.into();
    }
    let exe = std::env::current_exe();
    // Windows would turn it into a kind of path that not every program understands.
    #[cfg(target_os = "linux")]
    let exe = exe.and_then(|p| p.canonicalize());
    let exe = exe.unwrap_or_else(|_| PathBuf::from("."));
    exe.ancestors()
        .skip(1)
        .find(|dir| dir.join("models").is_dir())
        .or(exe.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn models() -> PathBuf {
    root().join("models")
}

pub fn config() -> PathBuf {
    root().join("config.toml")
}

pub fn history() -> PathBuf {
    root().join("history.jsonl")
}

/// What to give back to KDE, see hotkey.rs.
#[cfg(target_os = "linux")]
pub fn borrowed() -> PathBuf {
    root().join("borrowed.json")
}

#[cfg(target_os = "linux")]
pub fn socket() -> PathBuf {
    runtime().join("localwhisper.sock")
}

/// Other apps that are muted during a dictation, see hush.rs. On Linux not in the runtime folder: the
/// sound server remembers the mute across a reboot, so this has to survive one too.
#[cfg(target_os = "linux")]
pub fn hushed() -> PathBuf {
    root().join("hushed.json")
}

#[cfg(windows)]
pub fn hushed() -> PathBuf {
    runtime().join("localwhisper-hushed.json")
}

fn runtime() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
}
