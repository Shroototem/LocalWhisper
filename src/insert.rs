//! Puts text into whatever window has focus: fill the clipboard, press the paste keys through a
//! virtual keyboard, then put the old clipboard back. On X11 the X server does both. Or type it key
//! by key, see `typing`.

use crate::config::{Insert, Method};
use crate::x11::clipboard::Which;
use crate::x11::keyboard::Keyboard;
use crate::{typing, x11};
use anyhow::{Context, Result, bail, ensure};
use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, EventType, InputEvent, KeyCode};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::thread::sleep;
use std::time::{Duration, Instant};
use wl_clipboard_rs::{copy, paste};

/// Clipboards bigger than this are not worth holding up a paste for.
const MAX_SAVED: u64 = 64 << 20;
/// For programs that do not answer.
const PATIENCE: Duration = Duration::from_secs(1);
/// For all formats together.
const MAX_WAIT: Duration = Duration::from_secs(3);
/// Between copying and pasting, and again before the old clipboard comes back.
const CLIPBOARD_WAIT: Duration = Duration::from_millis(250);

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
    /// Also the text that was pasted.
    Wayland(String, [Vec<copy::MimeSource>; 2]),
    X11([Vec<x11::clipboard::Data>; 2]),
}

impl Inserter {
    pub fn new(cfg: &Insert) -> Result<Self> {
        let keys = match cfg.method {
            Method::Copy => Keys::None,
            Method::Paste | Method::Type if x11::active() => {
                let keys = parse_keys(&cfg.paste_keys)?;
                Keys::X11(*keys.last().context("paste_keys is empty")?)
            }
            Method::Paste | Method::Type => {
                let keys = parse_keys(&cfg.paste_keys)?;
                let mut all: AttributeSet<_> = keys.iter().copied().collect();
                if cfg.method == Method::Type {
                    typing::keys().for_each(|key| all.insert(key));
                }
                let device = VirtualDevice::builder()
                    .and_then(|b| {
                        b.name("LocalWhisper virtual keyboard")
                            .with_keys(&all)?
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
        if self.cfg.method == Method::Type {
            let delay = Duration::from_millis(self.cfg.type_delay_ms);
            let typed = match &mut self.keys {
                Keys::None => false,
                Keys::Device(device, _) => typing::write(device, text, delay)?,
                Keys::X11(_) => Keyboard::open()?.write(text, delay)?,
            };
            if typed {
                return Ok(());
            }
            // The keyboard lacks a letter. Pasting still gets the text there.
        }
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
                sleep(CLIPBOARD_WAIT);
                let position = main.code() as u8 + 8;
                return keyboard
                    .press(&self.cfg.paste_keys, position)
                    .context("pressing the paste keys");
            }
        };
        if self.cfg.restore_clipboard {
            let both = [paste::ClipboardType::Regular, paste::ClipboardType::Primary];
            self.saved = Some(Saved::Wayland(text.into(), both.map(save)));
        }
        // Terminals paste from the primary selection, everything else from the clipboard.
        set(text, copy::ClipboardType::Both, true)?;
        sleep(CLIPBOARD_WAIT);
        press(device, keys).context("pressing the paste keys")
    }

    /// Leave the next text on the clipboard.
    pub fn forget_clipboard(&mut self) {
        self.saved = None;
    }

    /// Put back what was on the clipboard before the last paste, unless something else was copied
    /// meanwhile.
    pub fn restore_clipboard(&mut self) {
        let Some(saved) = self.saved.take() else {
            return;
        };
        // Slow apps fetch the clipboard a little after the key press.
        sleep(CLIPBOARD_WAIT);
        match saved {
            Saved::Wayland(text, [regular, primary]) => {
                if holds(paste::ClipboardType::Regular, &text) {
                    restore(copy::ClipboardType::Regular, regular);
                }
                if holds(paste::ClipboardType::Primary, &text) {
                    restore(copy::ClipboardType::Primary, primary);
                }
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
    let until = Instant::now() + MAX_WAIT;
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
        let Ok(bytes) = receive(pipe, left, until) else {
            continue;
        };
        left -= bytes.len() as u64;
        out.push(copy::MimeSource {
            source: copy::Source::Bytes(bytes.into()),
            mime_type: copy::MimeType::Specific(mime),
        });
    }
    out
}

/// Read up to `limit` bytes from another program, which may be stuck.
fn receive(mut pipe: impl Read + AsRawFd, limit: u64, until: Instant) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut piece = vec![0; 1 << 16];
    loop {
        let wait = until
            .saturating_duration_since(Instant::now())
            .min(PATIENCE);
        let mut ready = libc::pollfd {
            fd: pipe.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: `ready` is one valid entry, and the pipe is open.
        match unsafe { libc::poll(&mut ready, 1, wait.as_millis() as i32) } {
            0 => bail!("no answer"),
            -1 => return Err(std::io::Error::last_os_error().into()),
            _ => {}
        }
        let n = pipe.read(&mut piece)?;
        if n == 0 {
            return Ok(bytes);
        }
        bytes.extend_from_slice(&piece[..n]);
        ensure!(bytes.len() as u64 <= limit, "too big");
    }
}

/// Whether the pasted text is still there.
fn holds(which: paste::ClipboardType, text: &str) -> bool {
    match paste::get_contents(which, paste::Seat::Unspecified, paste::MimeType::Text) {
        Ok((pipe, _)) => receive(pipe, text.len() as u64, Instant::now() + PATIENCE)
            .is_ok_and(|now| now == text.as_bytes()),
        // Something that is not text.
        Err(paste::Error::NoMimeType) => false,
        // Nothing that could be overwritten.
        Err(_) => true,
    }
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

/// A program that never hands over its clipboard must not stop the dictation.
#[cfg(test)]
#[test]
fn gives_up_on_stuck_programs() {
    let pair = || std::os::unix::net::UnixStream::pair().unwrap();
    let soon = || Instant::now() + Duration::from_millis(100);
    let (stuck, _open) = pair();
    assert!(receive(stuck, 10, soon()).is_err());

    for (limit, fits) in [(4, false), (5, true)] {
        let (reader, mut writer) = pair();
        std::io::Write::write_all(&mut writer, b"hello").unwrap();
        drop(writer);
        assert_eq!(receive(reader, limit, soon()).is_ok(), fits);
    }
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
