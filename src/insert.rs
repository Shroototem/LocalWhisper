//! Puts text into whatever window has focus: fill the clipboard, press the paste keys through a
//! virtual keyboard, then put the old clipboard back.

use crate::config::{Insert, Method};
use anyhow::{Context, Result, bail};
use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, EventType, InputEvent, KeyCode};
use std::io::Read;
use std::thread::sleep;
use std::time::Duration;
use wl_clipboard_rs::{copy, paste};

/// Clipboards bigger than this are not worth holding up a paste for.
const MAX_SAVED: u64 = 64 << 20;

pub struct Inserter {
    cfg: Insert,
    keyboard: Option<(VirtualDevice, Vec<KeyCode>)>,
    /// Clipboard and primary selection from before the last paste.
    saved: Option<[Vec<copy::MimeSource>; 2]>,
}

impl Inserter {
    pub fn new(cfg: &Insert) -> Result<Self> {
        let keyboard = match cfg.method {
            Method::Copy => None,
            Method::Paste => {
                let keys = parse_keys(&cfg.paste_keys)?;
                let device = VirtualDevice::builder()
                    .and_then(|b| {
                        b.name("WhisperSTT virtual keyboard")
                            .with_keys(
                                &keys
                                    .iter()
                                    .copied()
                                    .chain([KeyCode::KEY_BACKSPACE])
                                    .collect::<AttributeSet<_>>(),
                            )?
                            .build()
                    })
                    .context("cannot open /dev/uinput, so text can only be copied (see README)")?;
                Some((device, keys))
            }
        };
        Ok(Self {
            cfg: cfg.clone(),
            keyboard,
            saved: None,
        })
    }

    pub fn copy_only(cfg: &Insert) -> Self {
        Self {
            cfg: cfg.clone(),
            keyboard: None,
            saved: None,
        }
    }

    /// Follow up with [`Self::restore_clipboard`].
    pub fn insert(&mut self, text: &str) -> Result<()> {
        let Some((device, keys)) = &mut self.keyboard else {
            return copy(text);
        };
        if self.cfg.restore_clipboard {
            self.saved =
                Some([paste::ClipboardType::Regular, paste::ClipboardType::Primary].map(save));
        }
        // Terminals paste from the primary selection, everything else from the clipboard.
        set(text, copy::ClipboardType::Both, true)?;
        sleep(Duration::from_millis(40));
        press(device, keys).context("pressing the paste keys")
    }

    /// Leave the next text on the clipboard.
    pub fn forget_clipboard(&mut self) {
        self.saved = None;
    }

    /// Put back what was on the clipboard before the last paste.
    pub fn restore_clipboard(&mut self) {
        if let Some([regular, primary]) = self.saved.take() {
            // Slow apps fetch the clipboard a little after the key press.
            sleep(Duration::from_millis(500));
            restore(copy::ClipboardType::Regular, regular);
            restore(copy::ClipboardType::Primary, primary);
        }
    }
}

impl Inserter {
    /// Press Backspace `count` times. Does nothing in copy-only mode.
    pub fn erase(&mut self, count: usize) -> Result<()> {
        if let Some((device, _)) = &mut self.keyboard {
            for _ in 0..count {
                for value in [1, 0] {
                    let key = KeyCode::KEY_BACKSPACE.code();
                    device.emit(&[InputEvent::new(EventType::KEY.0, key, value)])?;
                }
                sleep(Duration::from_millis(2));
            }
        }
        Ok(())
    }
}

/// Plain copy that stays on the clipboard.
pub fn copy(text: &str) -> Result<()> {
    set(text, copy::ClipboardType::Regular, false)
}

/// `transient` text is flagged so clipboard managers leave it out of their history.
fn set(text: &str, which: copy::ClipboardType, transient: bool) -> Result<()> {
    let mut options = copy::Options::new();
    options.clipboard(which).sensitive(transient);
    options
        .copy(
            copy::Source::Bytes(text.as_bytes().into()),
            copy::MimeType::Text,
        )
        .context("setting the clipboard")
}

fn save(which: paste::ClipboardType) -> Vec<copy::MimeSource> {
    let Ok(types) = paste::get_mime_types_ordered(which, paste::Seat::Unspecified) else {
        return Vec::new();
    };
    let mut left = MAX_SAVED;
    let mut out = Vec::new();
    for mime in types {
        // X11 bookkeeping targets carry no content.
        if matches!(
            mime.as_str(),
            "TARGETS" | "TIMESTAMP" | "MULTIPLE" | "SAVE_TARGETS"
        ) {
            continue;
        }
        let Ok((pipe, _)) = paste::get_contents(
            which,
            paste::Seat::Unspecified,
            paste::MimeType::Specific(&mime),
        ) else {
            continue;
        };
        let mut bytes = Vec::new();
        if pipe.take(left + 1).read_to_end(&mut bytes).is_err() || bytes.len() as u64 > left {
            continue;
        }
        left -= bytes.len() as u64;
        out.push(copy::MimeSource {
            source: copy::Source::Bytes(bytes.into()),
            mime_type: copy::MimeType::Specific(mime),
        });
    }
    out
}

fn restore(which: copy::ClipboardType, saved: Vec<copy::MimeSource>) {
    let result = if saved.is_empty() {
        copy::clear(which, copy::Seat::All).map_err(anyhow::Error::from)
    } else {
        let mut options = copy::Options::new();
        options
            .clipboard(which)
            .omit_additional_text_mime_types(true);
        options.copy_multi(saved).map_err(anyhow::Error::from)
    };
    if let Err(e) = result {
        eprintln!("restoring the clipboard: {e:#}");
    }
}

fn press(device: &mut VirtualDevice, keys: &[KeyCode]) -> Result<()> {
    let steps = keys
        .iter()
        .map(|k| (k, 1))
        .chain(keys.iter().rev().map(|k| (k, 0)));
    for (key, value) in steps {
        device.emit(&[InputEvent::new(EventType::KEY.0, key.code(), value)])?;
        sleep(Duration::from_millis(8));
    }
    Ok(())
}

/// Whether these settings can work.
pub fn check(cfg: &Insert) -> Result<()> {
    parse_keys(&cfg.paste_keys).map(drop)
}

fn parse_keys(combo: &str) -> Result<Vec<KeyCode>> {
    combo
        .split('+')
        .map(|part| {
            let name = match part.trim().to_uppercase().as_str() {
                "" => bail!("bad paste_keys \"{combo}\""),
                "CTRL" | "CONTROL" => "LEFTCTRL".into(),
                "SHIFT" => "LEFTSHIFT".into(),
                "ALT" => "LEFTALT".into(),
                "META" | "SUPER" => "LEFTMETA".into(),
                other => other.to_string(),
            };
            format!("KEY_{name}")
                .parse::<KeyCode>()
                .map_err(|_| anyhow::anyhow!("unknown key \"{part}\" in paste_keys"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paste_combos() {
        assert_eq!(
            parse_keys("Shift+Insert").unwrap(),
            [KeyCode::KEY_LEFTSHIFT, KeyCode::KEY_INSERT]
        );
        assert_eq!(
            parse_keys("ctrl + v").unwrap(),
            [KeyCode::KEY_LEFTCTRL, KeyCode::KEY_V]
        );
        assert!(parse_keys("Ctrl+").is_err());
        assert!(parse_keys("Ctrl+Banana").is_err());
    }
}
