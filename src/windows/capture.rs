//! Waits for the user to press the new dictation key while the settings window has the focus. All
//! keys belong to this alone meanwhile, so that shortcuts of Windows, and the current dictation
//! key, can be pressed too.

use crate::keys::{self, Pressed};
use crate::windows::hook::{Hook, Input};
use crate::windows::keys as codes;
use crate::windows::{CAPTURING, Lock};
use anyhow::Result;
use std::sync::{Arc, Mutex};

pub struct Capture {
    now: Arc<Mutex<Pressed>>,
    _hook: Hook,
    /// The running app lets its key through while this exists.
    _lock: Lock,
}

impl Capture {
    pub fn start<W>(_window: &W) -> Result<Self> {
        let lock = Lock::new(CAPTURING)?;
        let now = Arc::new(Mutex::new(Pressed::Waiting(String::new())));
        let shared = now.clone();
        // Windows does not count what is kept from it, so the modifiers are remembered here.
        let mut modifiers: Vec<(u32, i32)> = codes::held().collect();
        // The key or button that is down, and its name.
        let mut held: Option<(Input, String)> = None;
        let hook = Hook::start(true, move |input, down| {
            let mut now = shared.lock().unwrap();
            // For the settings window, and for clicks elsewhere, which end this.
            if matches!(input, Input::Button(1 | 2)) {
                return false;
            }
            if matches!(*now, Pressed::Done(_) | Pressed::Cancelled) {
                return true;
            }
            let modifier = codes::MODIFIERS.iter().find(|m| input == Input::Key(m.0));
            if let Some(modifier) = modifier {
                modifiers.retain(|m| m != modifier);
                if down {
                    modifiers.push(*modifier);
                }
                if held.is_none() {
                    // Also away from "cannot be used" again.
                    *now = Pressed::Waiting(keys::combine(flags(&modifiers), ""));
                }
                return true;
            }
            if !down {
                // Only then is it safe to make it a shortcut, or it would go off at once.
                if let Some((_, name)) = held.take_if(|(key, _)| *key == input) {
                    *now = Pressed::Done(name);
                }
                return true;
            }
            let name = match input {
                Input::Key(codes::ESC) => {
                    *now = Pressed::Cancelled;
                    return true;
                }
                Input::Key(code) => codes::name(code),
                Input::Button(number) => Some(format!("Button{number}")),
            };
            *now = match name {
                Some(name) => {
                    let name = keys::combine(flags(&modifiers), &name);
                    held = Some((input, name.clone()));
                    Pressed::Waiting(name)
                }
                None => Pressed::Unusable,
            };
            true
        })?;
        Ok(Self {
            now,
            _hook: hook,
            _lock: lock,
        })
    }

    /// Call this on every frame.
    pub fn poll(&mut self) -> Pressed {
        self.now.lock().unwrap().clone()
    }

    /// Whether the window loses the focus just because of this.
    pub fn takes_focus(&self) -> bool {
        false
    }
}

fn flags(modifiers: &[(u32, i32)]) -> i32 {
    modifiers.iter().fold(0, |all, (_, flag)| all | flag)
}
