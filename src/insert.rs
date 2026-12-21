//! Puts text into whatever window has focus: fill the clipboard, press the paste keys through a
//! virtual keyboard, then put the old clipboard back. On X11 the X server does both.

use crate::config::{Insert, Method};
use crate::x11;
use crate::x11::clipboard::Which;
use crate::x11::keyboard::Keyboard;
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
    keys: Keys,
    /// Clipboard and primary selection from before the last paste.
    saved: Option<Saved>,
}

/// How the paste keys are pressed.
enum Keys {
    /// Not at all, the text is only copied.
    None,
    Device(VirtualDevice, Vec<KeyCode>),
    /// The main key, for keyboards without Latin letters.
    X11(KeyCode),
}

enum Saved {
    Wayland([Vec<copy::MimeSource>; 2]),
    X11([Vec<x11::clipboard::Data>; 2]),
}

impl Inserter {
    pub fn new(cfg: &Insert) -> Result<Self> {
        let keys = match cfg.method {
            Method::Copy => Keys::None,
            Method::Paste if x11::active() => {
                let keys = parse_keys(&cfg.paste_keys)?;
                Keys::X11(*keys.last().context("paste_keys is empty")?)
            }
            Method::Paste => {
                let keys = parse_keys(&cfg.paste_keys)?;
                let device = VirtualDevice::builder()
                    .and_then(|b| {
                        b.name("LocalWhisper virtual keyboard")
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
                Keys::Device(device, keys)
            }
        };
        Ok(Self {
            cfg: cfg.clone(),
            keys,
            saved: None,
        })
    }

    pub fn copy_only(cfg: &Insert) -> Self {
        Self {
            cfg: cfg.clone(),
            keys: Keys::None,
            saved: None,
        }
    }

    /// Follow up with [`Self::restore_clipboard`].
    pub fn insert(&mut self, text: &str) -> Result<()> {
        let (device, keys) = match &mut self.keys {
            Keys::None => return copy(text),
            Keys::Device(device, keys) => (device, keys),
            Keys::X11(main) => {
                let keyboard = Keyboard::open()?;
                let both = [Which::Regular, Which::Primary];
                if self.cfg.restore_clipboard {
                    self.saved = Some(Saved::X11(both.map(|which| {
                        x11::clipboard::read(which, MAX_SAVED).unwrap_or_else(|e| {
                            eprintln!("reading the clipboard: {e:#}");
                            Vec::new()
                        })
                    })));
                }
                x11::clipboard::set_text(text, &both, true)?;
                sleep(Duration::from_millis(40));
                let position = main.code() as u8 + 8;
                return keyboard
                    .press(&self.cfg.paste_keys, position)
                    .context("pressing the paste keys");
            }
        };
        if self.cfg.restore_clipboard {
            let both = [paste::ClipboardType::Regular, paste::ClipboardType::Primary];
            self.saved = Some(Saved::Wayland(both.map(save)));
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
        let Some(saved) = self.saved.take() else {
            return;
        };
        // Slow apps fetch the clipboard a little after the key press.
        sleep(Duration::from_millis(500));
        match saved {
            Saved::Wayland([regular, primary]) => {
                restore(copy::ClipboardType::Regular, regular);
                restore(copy::ClipboardType::Primary, primary);
            }
            Saved::X11([regular, primary]) => {
                for (which, data) in [(Which::Regular, regular), (Which::Primary, primary)] {
                    if let Err(e) = x11::clipboard::put_back(which, data) {
                        eprintln!("restoring the clipboard: {e:#}");
                    }
                }
            }
        }
    }
}

impl Inserter {
    /// Press Backspace `count` times. Does nothing in copy-only mode.
    pub fn erase(&mut self, count: usize) -> Result<()> {
        let device = match &mut self.keys {
            Keys::None => return Ok(()),
            Keys::X11(_) => return Keyboard::open()?.erase(count),
            Keys::Device(device, _) => device,
        };
        for _ in 0..count {
            for value in [1, 0] {
                let key = KeyCode::KEY_BACKSPACE.code();
                device.emit(&[InputEvent::new(EventType::KEY.0, key, value)])?;
            }
            sleep(Duration::from_millis(2));
        }
        Ok(())
    }
}

/// Plain copy that stays on the clipboard.
pub fn copy(text: &str) -> Result<()> {
    if x11::active() {
        return x11::clipboard::set_text(text, &[Which::Regular], false)
            .context("setting the clipboard");
    }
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
        // X11 bookkeeping targets carry no content. With the last one, which is on what KDE puts on
        // an empty clipboard, it would not replace the dictated text.
        if matches!(
            mime.as_str(),
            "TARGETS"
                | "TIMESTAMP"
                | "MULTIPLE"
                | "SAVE_TARGETS"
                | "application/x-kde-onlyReplaceEmpty"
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

/// Before the process ends: no key stays down.
pub fn let_go() {
    x11::keyboard::let_go();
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
