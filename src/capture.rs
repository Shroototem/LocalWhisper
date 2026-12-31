//! Waits for the user to press the new dictation key while the settings window has the focus.
//!
//! The window toolkit does not report every key, and KDE acts on global shortcuts like Meta+E
//! itself. So this listens to the keyboard and mouse directly, on the window's own Wayland
//! connection, and asks KDE to hold its shortcuts back meanwhile. X11 has its own way, in x11/.

use crate::keys::{self, ALT, CTRL, META, Pressed, SHIFT};
use crate::{guard, x11};
use anyhow::{Context, Result, bail};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use std::os::fd::OwnedFd;
use wayland_backend::client::{Backend, ObjectId};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_keyboard, wl_pointer, wl_registry, wl_seat, wl_surface};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::wp::keyboard_shortcuts_inhibit::zv1::client::{
    zwp_keyboard_shortcuts_inhibit_manager_v1::ZwpKeyboardShortcutsInhibitManagerV1 as Manager,
    zwp_keyboard_shortcuts_inhibitor_v1::ZwpKeyboardShortcutsInhibitorV1 as Inhibitor,
};
use xkbcommon::xkb;

const LEFT: u32 = 0x110;
const RIGHT: u32 = 0x111;
const MIDDLE: u32 = 0x112;
const ESC: u32 = 0xff1b;

pub enum Capture {
    Wayland(Box<Wayland>),
    X11(x11::capture::Capture),
}

impl Capture {
    pub fn start(window: &(impl HasWindowHandle + HasDisplayHandle)) -> Result<Self> {
        Ok(match window.window_handle()?.as_raw() {
            RawWindowHandle::Xlib(handle) => {
                Self::X11(x11::capture::Capture::start(handle.window as u32)?)
            }
            RawWindowHandle::Xcb(handle) => {
                Self::X11(x11::capture::Capture::start(handle.window.get())?)
            }
            _ => Self::Wayland(Box::new(Wayland::start(window)?)),
        })
    }

    /// Call this on every frame.
    pub fn poll(&mut self) -> Pressed {
        match self {
            Self::Wayland(capture) => capture.poll(),
            Self::X11(capture) => capture.poll(),
        }
    }

    /// Whether the window loses the focus just because of this.
    pub fn takes_focus(&self) -> bool {
        matches!(self, Self::X11(_))
    }
}

pub struct Wayland {
    conn: Connection,
    queue: EventQueue<State>,
    state: State,
    inhibitor: Option<Inhibitor>,
    keyboard: wl_keyboard::WlKeyboard,
    pointer: wl_pointer::WlPointer,
    guarded: bool,
}

struct State {
    xkb: Option<xkb::State>,
    /// The key or button that is down, and its name.
    held: Option<(Input, String)>,
    now: Pressed,
}

#[derive(Clone, Copy, PartialEq)]
enum Input {
    Key(u32),
    Button(u32),
}

impl Wayland {
    fn start(window: &(impl HasWindowHandle + HasDisplayHandle)) -> Result<Self> {
        let display = window.display_handle()?;
        let surface = window.window_handle()?;
        let (RawDisplayHandle::Wayland(display), RawWindowHandle::Wayland(surface)) =
            (display.as_raw(), surface.as_raw())
        else {
            bail!("this needs a Wayland or X11 window");
        };
        // SAFETY: both belong to the settings window, which outlives the capture.
        let backend = unsafe { Backend::from_foreign_display(display.display.as_ptr().cast()) };
        let conn = Connection::from_backend(backend);
        // SAFETY: as above.
        let surface = unsafe {
            let interface = wl_surface::WlSurface::interface();
            ObjectId::from_ptr(interface, surface.surface.as_ptr().cast())
        }?;
        let surface = wl_surface::WlSurface::from_id(&conn, surface)?;

        let (globals, mut queue) = registry_queue_init::<State>(&conn)?;
        let qh = queue.handle();
        let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=5, ()).context("no keyboard")?;
        let keyboard = seat.get_keyboard(&qh, ());
        let pointer = seat.get_pointer(&qh, ());
        let manager: Result<Manager, _> = globals.bind(&qh, 1..=1, ());
        // It would keep the current dictation key from this window too.
        let guarded = guard::release().unwrap_or(false);
        let inhibitor = manager
            .ok()
            .map(|m| m.inhibit_shortcuts(&surface, &seat, &qh, ()));
        let mut state = State {
            xkb: None,
            held: None,
            now: Pressed::Waiting(String::new()),
        };
        queue.roundtrip(&mut state)?;
        Ok(Self {
            conn,
            queue,
            state,
            inhibitor,
            keyboard,
            pointer,
            guarded,
        })
    }

    /// The window itself reads the events from the connection.
    fn poll(&mut self) -> Pressed {
        if self.queue.dispatch_pending(&mut self.state).is_err() {
            return Pressed::Cancelled;
        }
        self.state.now.clone()
    }
}

impl Drop for Wayland {
    fn drop(&mut self) {
        if let Some(inhibitor) = &self.inhibitor {
            inhibitor.destroy();
        }
        if self.keyboard.version() >= 3 {
            self.keyboard.release();
            self.pointer.release();
        }
        let _ = self.conn.flush();
        if self.guarded {
            let _ = guard::set_up();
        }
    }
}

impl State {
    fn modifiers(&self) -> i32 {
        self.xkb.as_ref().map_or(0, modifiers)
    }

    fn down(&mut self, input: Input, name: String) {
        self.now = Pressed::Waiting(name.clone());
        self.held = Some((input, name));
    }

    /// Only then is it safe to make it a shortcut, or it would go off at once.
    fn up(&mut self, input: Input) {
        if self.held.as_ref().is_some_and(|(held, _)| *held == input)
            && let Some((_, name)) = self.held.take()
        {
            self.now = Pressed::Done(name);
        }
    }

    fn key_down(&mut self, key: u32) {
        let Some(xkb) = &self.xkb else { return };
        let (sym, modifiers) = pressed(xkb, key);
        match sym {
            ESC => self.now = Pressed::Cancelled,
            sym if is_modifier(sym) => {}
            sym => match keys::name_of(sym) {
                Some(name) => self.down(Input::Key(key), keys::combine(modifiers, &name)),
                None => self.now = Pressed::Unusable,
            },
        }
    }
}

/// What a key that was just pressed gives, and the modifiers that count with it.
pub fn pressed(xkb: &xkb::State, key: u32) -> (u32, i32) {
    let code = xkb::Keycode::new(key + 8);
    let sym = xkb.key_get_one_sym(code);
    let mut modifiers = modifiers(xkb);
    // Shift makes "!" out of "1", and KDE then expects "!". Letters keep the Shift.
    let shift = xkb.get_keymap().mod_get_index(xkb::MOD_NAME_SHIFT);
    let is_letter = char::from_u32(xkb::keysym_to_utf32(sym)).is_some_and(char::is_alphabetic);
    if xkb.mod_index_is_consumed(code, shift) && !is_letter {
        modifiers &= !SHIFT;
    }
    (sym.raw(), modifiers)
}

fn modifiers(xkb: &xkb::State) -> i32 {
    let held = [
        (xkb::MOD_NAME_SHIFT, SHIFT),
        (xkb::MOD_NAME_CTRL, CTRL),
        (xkb::MOD_NAME_ALT, ALT),
        (xkb::MOD_NAME_LOGO, META),
    ];
    held.iter()
        .filter(|(name, _)| xkb.mod_name_is_active(name, xkb::STATE_MODS_EFFECTIVE))
        .fold(0, |all, (_, flag)| all | flag)
}

pub fn keymap(fd: OwnedFd, size: u32) -> Option<xkb::Keymap> {
    let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let (format, flags) = (xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS);
    // SAFETY: the compositor hands out a valid keymap file.
    let keymap = unsafe { xkb::Keymap::new_from_fd(&context, fd, size as usize, format, flags) };
    keymap.ok().flatten()
}

/// Shift, Ctrl, Alt, Meta and the third-level keys. Caps Lock can be a shortcut.
pub fn is_modifier(sym: u32) -> bool {
    matches!(sym, 0xffe1..=0xffe4 | 0xffe6..=0xffee | 0xfe01..=0xfe13 | 0xff7e)
}

impl Dispatch<wl_keyboard::WlKeyboard, ()> for State {
    fn event(
        this: &mut Self,
        _: &wl_keyboard::WlKeyboard,
        event: wl_keyboard::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if matches!(this.now, Pressed::Done(_) | Pressed::Cancelled) {
            return;
        }
        match event {
            wl_keyboard::Event::Keymap { fd, size, .. } => {
                this.xkb = keymap(fd, size).map(|k| xkb::State::new(&k));
            }
            wl_keyboard::Event::Modifiers {
                mods_depressed,
                mods_latched,
                mods_locked,
                group,
                ..
            } => {
                if let Some(xkb) = &mut this.xkb {
                    xkb.update_mask(mods_depressed, mods_latched, mods_locked, 0, 0, group);
                }
                if this.held.is_none() {
                    let modifiers = this.modifiers();
                    this.now = Pressed::Waiting(keys::combine(modifiers, ""));
                }
            }
            wl_keyboard::Event::Key { key, state, .. } => match state {
                WEnum::Value(wl_keyboard::KeyState::Pressed) => this.key_down(key),
                WEnum::Value(wl_keyboard::KeyState::Released) => this.up(Input::Key(key)),
                _ => {}
            },
            wl_keyboard::Event::Leave { .. } => this.now = Pressed::Cancelled,
            _ => {}
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for State {
    fn event(
        this: &mut Self,
        _: &wl_pointer::WlPointer,
        event: wl_pointer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let wl_pointer::Event::Button { button, state, .. } = event else {
            return;
        };
        if matches!(this.now, Pressed::Done(_) | Pressed::Cancelled)
            || matches!(button, LEFT | RIGHT)
        {
            return;
        }
        match state {
            WEnum::Value(wl_pointer::ButtonState::Pressed) if button >= MIDDLE => {
                let name = format!("Button{}", button - LEFT + 1);
                let name = keys::combine(this.modifiers(), &name);
                this.down(Input::Button(button), name);
            }
            WEnum::Value(wl_pointer::ButtonState::Released) => this.up(Input::Button(button)),
            _ => {}
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(State: ignore wl_seat::WlSeat);
delegate_noop!(State: Manager);
delegate_noop!(State: ignore Inhibitor);
