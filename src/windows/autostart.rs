//! Starting at login, through the list in the registry that Windows shows under "Startup apps". The
//! entry itself is the setting, so there is no second copy to disagree.

use crate::windows::registry;
use anyhow::{Context, Result};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where Windows notes that the user switched an entry off in its own settings.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "LocalWhisper";

fn command() -> Result<String> {
    let exe = std::env::current_exe()?;
    let exe = exe
        .to_str()
        .context("the folder name is not valid Unicode")?;
    Ok(format!("\"{exe}\""))
}

/// Whether the entry starts this very program. One left behind by a moved folder does not count.
pub fn enabled() -> bool {
    let entry = registry::text(RUN, NAME);
    // An odd number stands for off.
    let off = registry::number(APPROVED, NAME).is_some_and(|state| state & 1 == 1);
    !off && entry.is_some() && entry == command().ok()
}

pub fn set(on: bool) -> Result<()> {
    if on {
        registry::set_text(RUN, NAME, &command()?)?;
    } else {
        registry::delete(RUN, NAME)?;
    }
    registry::delete(APPROVED, NAME)
}
