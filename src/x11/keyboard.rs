//! Presses keys through the X server, which needs no permission for /dev/uinput.

use super::{LOCK_MASK, Layout, connect};
use crate::keys::{self, Trigger};
use crate::typing;
use anyhow::{Context, Result, bail};
use std::sync::Mutex;
use std::thread::sleep;
use std::time::Duration;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::xproto::{ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT, Window};
use x11rb::protocol::xtest::{self, ConnectionExt as _};
use x11rb::rust_connection::RustConnection;

/// Held while keys are down. The X server does not release them if the program ends.
static PRESSING: Mutex<()> = Mutex::new(());

/// Before the process ends: no key is down after this, and none will be pressed.
pub fn let_go() {
    std::mem::forget(PRESSING.lock());
}

pub struct Keyboard {
    conn: RustConnection,
    root: Window,
    layout: Layout,
}

impl Keyboard {
    /// Connects anew each time, so it knows the current layout.
    pub fn open() -> Result<Self> {
        let (conn, root) = connect()?;
        conn.extension_information(xtest::X11_EXTENSION_NAME)?
            .context("this X server does not let programs press keys (no XTEST)")?;
        let layout = Layout::load(&conn)?;
        Ok(Self { conn, root, layout })
    }

    /// Press a combination such as "Shift+Insert". `position` is where its main key is on a US
    /// keyboard.
    pub fn press(&self, combo: &str, position: u8) -> Result<()> {
        self.wait_released()?;
        let (modifiers, Trigger::Key(code)) = keys::parse(combo)? else {
            bail!("\"{combo}\" in paste_keys is a mouse button");
        };
        let (main, held) = match self.layout.locate(modifiers, code, combo) {
            Ok(found) => found[0],
            // On a keyboard without Latin letters, apps go by the position.
            Err(_) => (position, self.layout.mask(modifiers)),
        };
        let mut all = Vec::new();
        // Left Shift, Ctrl, Alt and Meta.
        let syms = [0xffe1, 0xffe3, 0xffe9, 0xffeb];
        for ((mask, _), sym) in self.layout.masks().into_iter().zip(syms) {
            if held & mask != 0 {
                let key = self.layout.find(sym).first().map(|k| k.0);
                all.push(key.context("this keyboard lacks a key for paste_keys")?);
            }
        }
        all.push(main);
        let steps = all
            .iter()
            .map(|k| (k, KEY_PRESS_EVENT))
            .chain(all.iter().rev().map(|k| (k, KEY_RELEASE_EVENT)));
        let _pressing = PRESSING.lock().unwrap();
        for (key, event) in steps {
            self.send(event, *key)?;
            sleep(Duration::from_millis(8));
        }
        Ok(())
    }

    /// Type text key by key. Says whether it did: without some letter on the keyboard, it types
    /// nothing.
    pub fn write(&self, text: &str, delay: Duration) -> Result<bool> {
        let state = self.wait_released()?;
        let (second, caps_lock) = (state >> 13 & 3 == 1, state & LOCK_MASK != 0);
        let spot = |c| self.layout.spot(c, second, caps_lock);
        let Some(strokes) = typing::strokes(text, spot) else {
            return Ok(false);
        };
        typing::run(&strokes, delay, |keys, hold| {
            let _pressing = PRESSING.lock().unwrap();
            for key in keys {
                self.send(KEY_PRESS_EVENT, *key as u8)?;
            }
            sleep(hold);
            for key in keys.iter().rev() {
                self.send(KEY_RELEASE_EVENT, *key as u8)?;
            }
            Ok(())
        })
        .context("typing the text")?;
        Ok(true)
    }

    /// Anything the user still holds would make a shortcut of what is pressed here. Returns what is
    /// down or locked then.
    fn wait_released(&self) -> Result<u16> {
        let mut state = 0;
        for _ in 0..100 {
            state = self.conn.query_pointer(self.root)?.reply()?.mask.into();
            if self.layout.held(state) == 0 {
                break;
            }
            sleep(Duration::from_millis(20));
        }
        Ok(state)
    }

    fn send(&self, event: u8, key: u8) -> Result<()> {
        self.conn
            .xtest_fake_input(event, key, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0)?
            .check()?;
        Ok(self.conn.flush()?)
    }
}
