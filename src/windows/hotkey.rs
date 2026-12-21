//! The dictation key on Windows. Windows' own shortcuts do not report when a key is let go, and
//! leave out the ones Windows uses itself, like Win+Space. So this watches the keyboard, and the
//! mouse if the key is a mouse button, and keeps only the dictation key from other programs.

use crate::keys::{self, ALT, Key, META, Trigger};
use crate::windows::hook::{self, Hook, Input};
use crate::windows::keys as codes;
use crate::windows::{CAPTURING, lock_exists};
use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type OnKey = Arc<Mutex<dyn Fn(Key) + Send>>;

/// A key that is held down reports itself at least this often, unless another one was pressed.
const REPEAT: Duration = Duration::from_millis(1500);

pub struct Hotkeys {
    hook: Mutex<Hook>,
    on_key: OnKey,
    /// Whether Esc belongs to us.
    escape: Arc<AtomicBool>,
}

impl Hotkeys {
    /// Report the dictation key to `on_key` from a background thread. No key has to be taken from
    /// another program, because this comes first anyway.
    pub fn register(key: &str, _take: bool, on_key: impl Fn(Key) + Send + 'static) -> Result<Self> {
        let on_key: OnKey = Arc::new(Mutex::new(on_key));
        let escape = Arc::new(AtomicBool::new(false));
        let hook = Mutex::new(watch(key, on_key.clone(), escape.clone())?);
        Ok(Self {
            hook,
            on_key,
            escape,
        })
    }

    /// Windows does not tell which program uses a key.
    pub fn holder(&self, _key: &str) -> Result<Option<String>> {
        Ok(None)
    }

    /// Move to another key. The old one stays when that fails.
    pub fn change(&self, _old: &str, new: &str) -> Result<()> {
        let new = watch(new, self.on_key.clone(), self.escape.clone())?;
        *self.hook.lock().unwrap() = new;
        Ok(())
    }

    /// Esc belongs to us only while recording.
    pub fn grab_escape(&self, on: bool) -> Result<()> {
        self.escape.store(on, Ordering::SeqCst);
        Ok(())
    }

    /// Nothing outlives the process.
    pub fn release(&self) {}
}

pub fn release_stale() -> Result<()> {
    Ok(())
}

fn watch(key: &str, on_key: OnKey, escape: Arc<AtomicBool>) -> Result<Hook> {
    let (modifiers, trigger) = keys::parse(key)?;
    let main = match trigger {
        Trigger::Key(qt) => Input::Key(codes::find(qt)?),
        Trigger::Button(number) => Input::Button(number),
    };
    let mouse = matches!(main, Input::Button(_));
    let tell = move |key| on_key.lock().unwrap()(key);
    // When the dictation key was last heard of, while it is down.
    let mut held: Option<Instant> = None;
    let mut escape_held = false;
    Hook::start(mouse, move |input, down| {
        if input == main {
            match (down, held) {
                (true, Some(last)) => {
                    // Not heard letting go, for example because the screen was locked.
                    if last.elapsed() > REPEAT && !mouse {
                        tell(Key::Up);
                    }
                    held = Some(Instant::now());
                }
                (true, None) => {
                    if codes::modifiers() != modifiers || lock_exists(CAPTURING) {
                        return false;
                    }
                    held = Some(Instant::now());
                    if modifiers & (META | ALT) != 0 {
                        let nothing = [(codes::NOTHING, true), (codes::NOTHING, false)];
                        let _ = hook::press(&nothing);
                    }
                    tell(Key::Down);
                }
                (false, Some(_)) => {
                    held = None;
                    tell(Key::Up);
                }
                (false, None) => return false,
            }
            return true;
        }
        if input == Input::Key(codes::ESC) {
            if down && !escape_held && escape.load(Ordering::SeqCst) {
                let now = codes::modifiers();
                // The ones of the dictation key may still be down.
                escape_held = now == 0 || now == modifiers;
                if escape_held {
                    tell(Key::Cancel);
                }
                return escape_held;
            }
            return match down {
                true => escape_held,
                false => std::mem::take(&mut escape_held),
            };
        }
        false
    })
}
