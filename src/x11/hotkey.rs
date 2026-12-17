//! The dictation key on X11. The X server itself hands the key to one program, whatever the
//! desktop is, and takes it back when the program ends or crashes. Another program that uses the
//! same key does not see it meanwhile.

use super::{Layout, connect};
use crate::daemon;
use crate::hotkey::Key;
use crate::keys::{self, Trigger};
use anyhow::{Result, ensure};
use std::sync::{Arc, Mutex};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::errors::ReplyError;
use x11rb::protocol::xinput::{self, ConnectionExt as _, XIEventMask};
use x11rb::protocol::xkb::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{ConnectionExt as _, EventMask, GrabMode, ModMask, Window};
use x11rb::protocol::{ErrorKind, Event};
use x11rb::rust_connection::RustConnection;

const ESCAPE: u32 = 0xff1b;
/// All keyboards or mice.
const ALL_DEVICES: u16 = 1;

#[derive(Clone, Copy, PartialEq)]
enum Input {
    Key(u8),
    Button(u8),
}

pub struct Hotkeys(Arc<Shared>);

struct Shared {
    conn: RustConnection,
    root: Window,
    /// Whether the X server has the newer way to ask for keys.
    new_way: bool,
    state: Mutex<State>,
}

struct State {
    layout: Layout,
    key: String,
    /// The same as `key`, with what has to be held.
    dictate: Vec<(Input, u16)>,
    /// Empty when Esc does not belong to us.
    escape: Vec<(Input, u16)>,
}

impl Hotkeys {
    pub fn register(key: &str, on_key: impl Fn(Key) + Send + 'static) -> Result<Self> {
        let (conn, root) = connect()?;
        let layout = Layout::load(&conn)?;
        let new_way = conn
            .extension_information(xinput::X11_EXTENSION_NAME)?
            .is_some()
            && conn.xinput_xi_query_version(2, 2)?.reply()?.major_version >= 2;
        // The old event for this does not reach programs that know about XKB.
        let events = xkb::EventType::MAP_NOTIFY | xkb::EventType::NEW_KEYBOARD_NOTIFY;
        let (none, parts) = (xkb::EventType::default(), xkb::MapPart::KEY_SYMS);
        let parts = parts | xkb::MapPart::MODIFIER_MAP;
        let all = xkb::SelectEventsAux::new();
        conn.xkb_select_events(
            xkb::ID::USE_CORE_KBD.into(),
            none,
            events,
            parts,
            parts,
            &all,
        )?;
        let state = Mutex::new(State {
            layout,
            key: key.to_string(),
            dictate: Vec::new(),
            escape: Vec::new(),
        });
        let shared = Arc::new(Shared {
            conn,
            root,
            new_way,
            state,
        });
        shared.bind(&mut shared.state.lock().unwrap(), key)?;
        let this = shared.clone();
        std::thread::spawn(move || {
            if let Err(e) = this.listen(on_key) {
                daemon::notify("The dictation key stopped working", &format!("{e:#}"));
            }
        });
        Ok(Self(shared))
    }

    /// The old key stays when the new one does not work.
    pub fn change(&self, old: &str, new: &str) -> Result<()> {
        let mut state = self.0.state.lock().unwrap();
        self.0.bind(&mut state, new).inspect_err(|_| {
            if let Err(e) = self.0.bind(&mut state, old) {
                eprintln!("going back to {old}: {e:#}");
            }
        })
    }

    /// Esc belongs to us only while recording.
    pub fn grab_escape(&self, on: bool) -> Result<()> {
        let mut state = self.0.state.lock().unwrap();
        self.0.drop_escape(&mut state)?;
        if on {
            state.escape = state.keys(ESCAPE, 0);
            self.0.grab(&state.layout, &state.escape, "Esc")?;
        }
        Ok(())
    }

    pub fn release(&self) {
        let mut state = self.0.state.lock().unwrap();
        let _ = self.0.drop_escape(&mut state);
        let _ = self.0.drop_dictate(&mut state);
    }
}

impl State {
    fn keys(&self, sym: u32, modifiers: u16) -> Vec<(Input, u16)> {
        let found = self.layout.find(sym).into_iter();
        found
            .map(|(code, held)| (Input::Key(code), held | modifiers))
            .collect()
    }

    fn is(&self, what: &[(Input, u16)], input: Input, state: u16) -> bool {
        what.contains(&(input, self.layout.held(state)))
    }
}

impl Shared {
    fn bind(&self, state: &mut State, key: &str) -> Result<()> {
        self.drop_dictate(state)?;
        let wanted = match keys::parse(key)? {
            (modifiers, Trigger::Key(code)) => {
                let found = state.layout.locate(modifiers, code, key)?.into_iter();
                found.map(|(code, held)| (Input::Key(code), held)).collect()
            }
            (modifiers, Trigger::Button(button)) => {
                let button = Input::Button(to_x11(button));
                vec![(button, state.layout.mask(modifiers))]
            }
        };
        if let Err(e) = self.grab(&state.layout, &wanted, key) {
            self.release(&state.layout, &wanted)?;
            return Err(e);
        }
        state.dictate = wanted;
        state.key = key.to_string();
        Ok(())
    }

    fn drop_dictate(&self, state: &mut State) -> Result<()> {
        let dictate = std::mem::take(&mut state.dictate);
        self.release(&state.layout, &dictate)
    }

    fn drop_escape(&self, state: &mut State) -> Result<()> {
        let escape = std::mem::take(&mut state.escape);
        self.release(&state.layout, &escape)
    }

    /// The X server has an old and a new way to ask for a key, and a program that has it in one
    /// way does not keep others from getting it in the other. So ask in both.
    fn grab(&self, layout: &Layout, wanted: &[(Input, u16)], name: &str) -> Result<()> {
        for &(input, held) in wanted {
            for lock in layout.locks() {
                let old = self.grab_old(input, held | lock)?;
                let new = self.grab_new(input, held | lock)?;
                ensure!(old || new, "other programs do not let go of {name}");
            }
        }
        Ok(())
    }

    /// Whether it worked.
    fn grab_old(&self, input: Input, held: u16) -> Result<bool> {
        let (root, held, mode) = (self.root, ModMask::from(held), GrabMode::ASYNC);
        let request = match input {
            Input::Key(code) => self.conn.grab_key(false, root, held, code, mode, mode)?,
            Input::Button(button) => {
                let events = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE;
                let (none, button) = (x11rb::NONE, button.into());
                self.conn
                    .grab_button(false, root, events, mode, mode, none, none, button, held)?
            }
        };
        match request.check() {
            Err(ReplyError::X11Error(e)) if e.error_kind == ErrorKind::Access => Ok(false),
            other => Ok(other.map(|()| true)?),
        }
    }

    fn grab_new(&self, input: Input, held: u16) -> Result<bool> {
        if !self.new_way {
            return Ok(false);
        }
        let (kind, detail) = new_kind(input);
        let events = match input {
            Input::Key(_) => XIEventMask::KEY_PRESS | XIEventMask::KEY_RELEASE,
            Input::Button(_) => XIEventMask::BUTTON_PRESS | XIEventMask::BUTTON_RELEASE,
        };
        let refused = self
            .conn
            .xinput_xi_passive_grab_device(
                x11rb::CURRENT_TIME,
                self.root,
                x11rb::NONE,
                detail,
                ALL_DEVICES,
                kind,
                xinput::GrabMode22::ASYNC,
                GrabMode::ASYNC,
                xinput::GrabOwner::NO_OWNER,
                &[events.into()],
                &[held.into()],
            )?
            .reply()?;
        Ok(refused.modifiers.is_empty())
    }

    fn release(&self, layout: &Layout, what: &[(Input, u16)]) -> Result<()> {
        for &(input, held) in what {
            for lock in layout.locks() {
                let held = held | lock;
                let mask = ModMask::from(held);
                match input {
                    Input::Key(code) => self.conn.ungrab_key(code, self.root, mask)?,
                    Input::Button(button) => {
                        self.conn.ungrab_button(button.into(), self.root, mask)?
                    }
                };
                if self.new_way {
                    let (kind, detail) = new_kind(input);
                    self.conn.xinput_xi_passive_ungrab_device(
                        self.root,
                        detail,
                        ALL_DEVICES,
                        kind,
                        &[held.into()],
                    )?;
                }
            }
        }
        Ok(self.conn.flush()?)
    }

    fn listen(&self, on_key: impl Fn(Key)) -> Result<()> {
        let mut new_layout = false;
        loop {
            let event = match self.conn.poll_for_event()? {
                Some(event) => event,
                None => {
                    if std::mem::take(&mut new_layout) {
                        self.follow_layout();
                    }
                    self.conn.wait_for_event()?
                }
            };
            let key = match event {
                Event::KeyPress(e) => self.down(Input::Key(e.detail), e.state.into()),
                Event::KeyRelease(e) => self.up(Input::Key(e.detail)),
                Event::ButtonPress(e) => self.down(Input::Button(e.detail), e.state.into()),
                Event::ButtonRelease(e) => self.up(Input::Button(e.detail)),
                Event::XinputKeyPress(e) => {
                    self.down(Input::Key(e.detail as u8), e.mods.effective as u16)
                }
                Event::XinputKeyRelease(e) => self.up(Input::Key(e.detail as u8)),
                Event::XinputButtonPress(e) => {
                    self.down(Input::Button(e.detail as u8), e.mods.effective as u16)
                }
                Event::XinputButtonRelease(e) => self.up(Input::Button(e.detail as u8)),
                Event::MappingNotify(_)
                | Event::XkbMapNotify(_)
                | Event::XkbNewKeyboardNotify(_) => {
                    new_layout = true;
                    None
                }
                _ => None,
            };
            if let Some(key) = key {
                on_key(key);
            }
        }
    }

    fn down(&self, input: Input, held: u16) -> Option<Key> {
        let state = self.state.lock().unwrap();
        if state.is(&state.dictate, input, held) {
            return Some(Key::Down);
        }
        // While the dictation key is held, every other key arrives here too.
        let escape = state.escape.iter().any(|(escape, _)| *escape == input);
        escape.then_some(Key::Cancel)
    }

    fn up(&self, input: Input) -> Option<Key> {
        let state = self.state.lock().unwrap();
        let ours = state.dictate.iter().any(|(ours, _)| *ours == input);
        ours.then_some(Key::Up)
    }

    /// The keyboard layout changed, so the same key may be somewhere else now.
    fn follow_layout(&self) {
        let mut state = self.state.lock().unwrap();
        let result = Layout::load(&self.conn).and_then(|layout| {
            let key = state.key.clone();
            let escape = !state.escape.is_empty();
            self.drop_escape(&mut state)?;
            self.drop_dictate(&mut state)?;
            state.layout = layout;
            if escape {
                state.escape = state.keys(ESCAPE, 0);
                self.grab(&state.layout, &state.escape, "Esc")?;
            }
            self.bind(&mut state, &key)
        });
        drop(state);
        if let Err(e) = result {
            daemon::notify("The dictation key is not active", &format!("{e:#}"));
        }
    }
}

fn new_kind(input: Input) -> (xinput::GrabType, u32) {
    match input {
        Input::Key(code) => (xinput::GrabType::KEYCODE, code.into()),
        Input::Button(button) => (xinput::GrabType::BUTTON, button.into()),
    }
}

/// X11 has the middle button second, and counts the wheel as buttons 4 to 7.
fn to_x11(button: u32) -> u8 {
    match button {
        3 => 2,
        n => n as u8 + 4,
    }
}

pub fn from_x11(button: u8) -> Option<u32> {
    match button {
        2 => Some(3),
        8.. => Some(u32::from(button) - 4),
        _ => None,
    }
}
