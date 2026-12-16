//! Starting at login, through a desktop entry. KDE, GNOME and friends all honour it and list it in
//! their own settings. The entry itself is the setting, so there is no second copy to disagree.

use anyhow::{Context, Result, bail};
use std::path::PathBuf;

fn entry_path() -> Result<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|h| h.join(".config")))
        .context("no home folder")?;
    Ok(config.join("autostart/whisperstt.desktop"))
}

fn program() -> Result<String> {
    let exe = std::env::current_exe()?;
    let exe = exe.to_str().context("the folder name is not valid UTF-8")?;
    // Linux adds this when the program was rebuilt while it was running.
    Ok(exe.trim_end_matches(" (deleted)").to_string())
}

fn entry(program: &str) -> Result<String> {
    if program.contains(['"', '`', '$', '\\', '%', '\n']) {
        bail!("the folder name contains characters that autostart entries cannot hold");
    }
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName=WhisperSTT\nComment=Private voice typing\n\
         Exec=\"{program}\"\nIcon=audio-input-microphone\nTerminal=false\n"
    ))
}

/// Whether an entry starts this very program. One left behind by a moved folder does not count.
fn starts(entry: &str, program: &str) -> bool {
    let exec = format!("Exec=\"{program}\"");
    entry.lines().any(|l| l == exec) && !entry.lines().any(|l| l == "Hidden=true")
}

pub fn enabled() -> bool {
    let check = || -> Result<bool> {
        Ok(starts(
            &std::fs::read_to_string(entry_path()?)?,
            &program()?,
        ))
    };
    check().unwrap_or(false)
}

pub fn set(on: bool) -> Result<()> {
    let path = entry_path()?;
    if on {
        let entry = entry(&program()?)?;
        std::fs::create_dir_all(path.parent().expect("has a parent"))?;
        std::fs::write(&path, entry).with_context(|| format!("writing {}", path.display()))?;
    } else if path.exists() {
        std::fs::remove_file(&path).with_context(|| format!("removing {}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_matches_only_this_program() {
        let text = entry("/opt/my apps/whisperstt").unwrap();
        assert!(starts(&text, "/opt/my apps/whisperstt"));
        assert!(!starts(&text, "/elsewhere/whisperstt"));
        assert!(!starts(
            &(text + "Hidden=true\n"),
            "/opt/my apps/whisperstt"
        ));
        assert!(entry("/opt/$HOME/whisperstt").is_err());
    }
}
