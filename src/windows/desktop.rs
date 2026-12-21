//! What Windows says about colours and fonts, and its notifications.

use crate::windows::{registry, tray};
use anyhow::{Context, Result};
use std::path::PathBuf;

/// Whether windows are to be light instead of dark.
pub fn light() -> bool {
    let key = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    registry::number(key, "AppsUseLightTheme") != Some(0)
}

pub fn accent() -> Option<[u8; 3]> {
    let color = registry::number(r"Software\Microsoft\Windows\DWM", "AccentColor")?;
    let [r, g, b, _] = color.to_le_bytes();
    Some([r, g, b])
}

/// The font file of the desktop, and which of the fonts in it to use.
pub fn font() -> Result<(Vec<u8>, u32)> {
    let windows = std::env::var_os("SystemRoot").context("no Windows folder")?;
    let file = PathBuf::from(windows).join(r"Fonts\segoeui.ttf");
    let font = std::fs::read(&file).with_context(|| format!("reading {}", file.display()))?;
    Ok((font, 0))
}

pub fn notify(title: &str, body: &str) -> Result<()> {
    tray::notify(title, body);
    Ok(())
}
