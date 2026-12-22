//! What the desktop says about colours and fonts, and its notifications.

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::process::Command;
use std::sync::mpsc::channel;
use std::time::Duration;
use zbus::blocking::Connection;
use zbus::zvariant::{OwnedValue, Value};

fn portal(setting: &str) -> Result<OwnedValue> {
    let reply = Connection::session()?.call_method(
        Some("org.freedesktop.portal.Desktop"),
        "/org/freedesktop/portal/desktop",
        Some("org.freedesktop.portal.Settings"),
        "ReadOne",
        &("org.freedesktop.appearance", setting),
    )?;
    Ok(reply.body().deserialize()?)
}

/// Whether windows are to be light instead of dark.
pub fn light() -> bool {
    portal("color-scheme").is_ok_and(|v| u32::try_from(v) == Ok(2))
}

pub fn accent() -> Option<[u8; 3]> {
    let (r, g, b): (f64, f64, f64) = portal("accent-color").ok()?.try_into().ok()?;
    let byte = |v: f64| (0.0..=1.0).contains(&v).then(|| (v * 255.0).round() as u8);
    Some([byte(r)?, byte(g)?, byte(b)?])
}

/// The font file of the desktop, and which of the fonts in it to use.
pub fn font() -> Result<(Vec<u8>, u32)> {
    let out = Command::new("fc-match")
        .args(["-f", "%{file}\n%{index}", "sans-serif"])
        .output()?;
    let out = String::from_utf8(out.stdout)?;
    let (file, index) = out.split_once('\n').context("no font found")?;
    // The upper half picks a named style of a variable font.
    Ok((std::fs::read(file)?, index.trim().parse::<u32>()? & 0xffff))
}

/// Normally takes a few milliseconds. But the desktop may be stuck, or not ready yet at login, and
/// dictation must not wait for that.
pub fn notify(title: &str, body: &str) -> Result<()> {
    let (title, body) = (title.to_string(), body.to_string());
    let (done, result) = channel();
    std::thread::spawn(move || done.send(show(&title, &body)));
    let result = result.recv_timeout(Duration::from_millis(500));
    result.context("the desktop does not answer")?
}

fn show(title: &str, body: &str) -> Result<()> {
    let hints = HashMap::<&str, Value>::new();
    Connection::session()?.call_method(
        Some("org.freedesktop.Notifications"),
        "/org/freedesktop/Notifications",
        Some("org.freedesktop.Notifications"),
        "Notify",
        &(
            "LocalWhisper",
            0u32,
            "audio-input-microphone",
            title,
            body,
            Vec::<&str>::new(),
            hints,
            6000i32,
        ),
    )?;
    Ok(())
}
