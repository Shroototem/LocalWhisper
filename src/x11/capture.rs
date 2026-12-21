//! Waits for the new dictation key on X11. The keyboard and mouse belong to this alone meanwhile,
//! so that shortcuts of the desktop, and the current dictation key, can be pressed too.

use super::hotkey::from_x11;
use super::{Layout, connect};
use crate::capture::is_modifier;
use crate::keys::{self, Pressed};
use anyhow::{Result, ensure};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    ConnectionExt as _, EventMask, GrabMode, GrabStatus, MappingNotifyEvent, Window,
};
use x11rb::rust_connection::RustConnection;

const ESC: u32 = 0xff1b;

pub struct Capture {
    conn: RustConnection,
    window: Window,
    layout: Layout,
    /// The key or button that is down, and its name.
    held: Option<(bool, u8, String)>,
    now: Pressed,
}

impl Capture {
    pub fn start(window: Window) -> Result<Self> {
        let (conn, _) = connect()?;
        let layout = Layout::load(&conn)?;
        let (mode, time) = (GrabMode::ASYNC, x11rb::CURRENT_TIME);
        let keyboard = conn
            .grab_keyboard(false, window, time, mode, mode)?
            .reply()?;
        let events = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE;
        let none = x11rb::NONE;
        let pointer = conn
            .grab_pointer(false, window, events, mode, mode, none, none, time)?
            .reply()?;
        ensure!(
            [keyboard.status, pointer.status] == [GrabStatus::SUCCESS; 2],
            "another program is holding the keyboard or mouse; close open menus and try again"
        );
        Ok(Self {
            conn,
            window,
            layout,
            held: None,
            now: Pressed::Waiting(String::new()),
        })
    }

    pub fn poll(&mut self) -> Pressed {
        if self.update().is_err() {
            self.now = Pressed::Cancelled;
        }
        self.now.clone()
    }

    fn update(&mut self) -> Result<()> {
        while let Some(event) = self.conn.poll_for_event()? {
            if matches!(self.now, Pressed::Done(_) | Pressed::Cancelled) {
                return Ok(());
            }
            match event {
                Event::KeyPress(e) => self.key_down(e.detail, e.state.into()),
                Event::KeyRelease(e) => self.up(true, e.detail),
                Event::ButtonPress(e) => match from_x11(e.detail) {
                    Some(button) => {
                        let modifiers = self.layout.modifiers(e.state.into());
                        let name = keys::combine(modifiers, &format!("Button{button}"));
                        self.down(false, e.detail, name);
                    }
                    None => {
                        let size = self.conn.get_geometry(self.window)?.reply()?;
                        let inside = (0..size.width as i32).contains(&e.event_x.into())
                            && (0..size.height as i32).contains(&e.event_y.into());
                        if !inside {
                            self.now = Pressed::Cancelled;
                        }
                    }
                },
                Event::ButtonRelease(e) => self.up(false, e.detail),
                Event::MappingNotify(MappingNotifyEvent { .. }) => {
                    self.layout = Layout::load(&self.conn)?;
                }
                _ => {}
            }
        }
        if self.held.is_none() && matches!(self.now, Pressed::Waiting(_)) {
            let state = self.conn.query_pointer(self.window)?.reply()?.mask;
            let modifiers = self.layout.modifiers(state.into());
            self.now = Pressed::Waiting(keys::combine(modifiers, ""));
        }
        Ok(())
    }

    fn key_down(&mut self, code: u8, state: u16) {
        let (sym, modifiers) = self.layout.pressed(code, state);
        match sym {
            ESC => self.now = Pressed::Cancelled,
            // Away from "cannot be used" again.
            sym if is_modifier(sym) => self.now = Pressed::Waiting(String::new()),
            sym => match keys::name_of(sym) {
                Some(name) => self.down(true, code, keys::combine(modifiers, &name)),
                None => self.now = Pressed::Unusable,
            },
        }
    }

    fn down(&mut self, is_key: bool, code: u8, name: String) {
        self.now = Pressed::Waiting(name.clone());
        self.held = Some((is_key, code, name));
    }

    /// Only then is it safe to make it a shortcut, or it would go off at once.
    fn up(&mut self, is_key: bool, code: u8) {
        if let Some((.., name)) = self.held.take_if(|(k, c, _)| (*k, *c) == (is_key, code)) {
            self.now = Pressed::Done(name);
        }
    }
}
