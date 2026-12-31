//! Keeps the dictation key from programs that hold back all shortcuts, like remote desktops.
//!
//! KDE then does not act on the key, but it still offers every key to the input method before the
//! window, which is what on-screen and Chinese keyboards use. So that is us: the dictation key stays
//! here, and all others are passed on. At other times KDE keeps the key for the shortcut, and it does
//! not get here.
//!
//! KDE gives this role only to a program that it starts itself, so this runs as a process of its own,
//! `localwhisper keyboard`. KDE's setting for it is ours only while the app runs, and only if nothing
//! else uses it.

use crate::keys::{self, Trigger};
use crate::{capture, config, daemon, hotkey, paths};
use anyhow::{Result, ensure};
use std::sync::mpsc::{Sender, channel};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_keyboard, wl_registry};
use wayland_client::{
    Connection, Dispatch, QueueHandle, WEnum, delegate_noop, event_created_child,
};
use wayland_protocols::wp::input_method::zv1::client::{
    zwp_input_method_context_v1::ZwpInputMethodContextV1 as Context,
    zwp_input_method_v1::{self, ZwpInputMethodV1 as InputMethod},
};
use xkbcommon::xkb;
use zbus::blocking::Proxy;

const SETTING: &str = "--file kwinrc --group Wayland --key InputMethod";

/// Tell KDE to start us as the input method.
pub fn set_up() -> Result<()> {
    release()?;
    let used = hotkey::setting(SETTING)?;
    ensure!(used.is_none(), "another input method is in use");
    let (root, program) = (paths::root(), std::env::current_exe()?);
    let ours = root.join("keyboard.desktop");
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=LocalWhisper\n\
         Exec=env 'LOCALWHISPER_HOME={}' '{}' keyboard {}\n",
        root.display(),
        program.display(),
        // KDE only starts it anew if the command is a different one.
        std::process::id(),
    );
    std::fs::write(&ours, entry)?;
    hotkey::set(SETTING, Some(&ours.to_string_lossy()))
}

/// Also for what a crash left behind. Says whether the role was ours.
pub fn release() -> Result<bool> {
    let ours = paths::root().join("keyboard.desktop");
    if hotkey::setting(SETTING)?.is_none_or(|used| used != ours.to_string_lossy()) {
        return Ok(false);
    }
    hotkey::set(SETTING, None)?;
    Ok(true)
}

struct State {
    /// The way to the window in front, and the keyboard, whose keys all come here.
    front: Option<(Context, wl_keyboard::WlKeyboard)>,
    xkb: Option<xkb::State>,
    /// The dictation key, and its number on the keyboard while it is held.
    key: Option<(i32, Trigger)>,
    held: Option<u32>,
    kwin: Proxy<'static>,
    app: Sender<&'static str>,
}

/// The process that KDE starts.
pub fn run() -> Result<()> {
    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<State>(&conn)?;
    let _role: InputMethod = globals.bind(&queue.handle(), 1..=1, ())?;
    let bus = zbus::blocking::Connection::session()?;
    let (service, interface) = ("org.kde.KWin", "org.kde.kwin.VirtualKeyboard");
    let kwin = Proxy::new(&bus, service, "/VirtualKeyboard", interface)?;
    kwin.call::<_, _, ()>("forceActivate", &())?;

    // On a thread of its own, so that the other keys never wait for the app.
    let (app, commands) = channel();
    std::thread::spawn(move || {
        for command in commands {
            if daemon::send(command).is_err() {
                // Without the app the key belongs to the window again.
                std::process::exit(0);
            }
        }
    });
    let mut state = State {
        front: None,
        xkb: None,
        key: None,
        held: None,
        kwin,
        app,
    };
    loop {
        queue.blocking_dispatch(&mut state)?;
    }
}

/// It may have been changed in the settings.
fn dictation_key() -> Result<(i32, Trigger)> {
    let mut key = keys::parse(&config::load()?.hotkey.key)?;
    if let Trigger::Button(_) = key.1 {
        key.1 = Trigger::Key(hotkey::STAND_IN.1);
    }
    Ok(key)
}

impl State {
    fn is_ours(&self, key: u32) -> bool {
        let pressed = self.xkb.as_ref().and_then(|xkb| {
            let (sym, modifiers) = capture::pressed(xkb, key);
            keys::parse(&keys::combine(modifiers, &keys::name_of(sym)?)).ok()
        });
        pressed.is_some() && pressed == self.key
    }
}

impl Dispatch<InputMethod, ()> for State {
    fn event(
        this: &mut Self,
        _: &InputMethod,
        event: zwp_input_method_v1::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let Some((context, keyboard)) = this.front.take() {
            keyboard.release();
            context.destroy();
        }
        if this.held.take().is_some() {
            let _ = this.app.send("key up");
        }
        if let zwp_input_method_v1::Event::Activate { id } = event {
            this.key = dictation_key().ok();
            let keyboard = id.grab_keyboard(qh, ());
            this.front = Some((id, keyboard));
        } else {
            // KDE only does this by itself for text fields.
            let _ = this.kwin.call::<_, _, ()>("forceActivate", &());
        }
    }

    event_created_child!(State, InputMethod, [
        zwp_input_method_v1::EVT_ACTIVATE_OPCODE => (Context, ()),
    ]);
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
        let Some((context, _)) = &this.front else {
            return;
        };
        match event {
            wl_keyboard::Event::Keymap { fd, size, .. } => {
                this.xkb = capture::keymap(fd, size).map(|keymap| xkb::State::new(&keymap));
            }
            wl_keyboard::Event::Modifiers {
                serial,
                mods_depressed: down,
                mods_latched: latched,
                mods_locked: locked,
                group,
            } => {
                if let Some(xkb) = &mut this.xkb {
                    xkb.update_mask(down, latched, locked, 0, 0, group);
                }
                context.modifiers(serial, down, latched, locked, group);
            }
            wl_keyboard::Event::Key {
                serial,
                time,
                key,
                state,
            } => {
                // 0 is up, 1 is down, 2 is a repetition.
                let state = match state {
                    WEnum::Value(state) => state.into(),
                    WEnum::Unknown(state) => state,
                };
                if this.held == Some(key) {
                    if state == 0 {
                        this.held = None;
                        let _ = this.app.send("key up");
                    }
                } else if state == 1 && this.is_ours(key) {
                    this.held = Some(key);
                    let _ = this.app.send("key down");
                } else {
                    context.key(serial, time, key, state);
                }
            }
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

delegate_noop!(State: ignore Context);
