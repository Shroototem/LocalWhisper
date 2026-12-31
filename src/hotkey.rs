//! Global shortcuts through KDE's own shortcut service. It reports both press and release, needs
//! no root, and lists the shortcut in System Settings. X11 desktops of any kind have their own way,
//! in x11/hotkey.rs. Others can bind `localwhisper toggle` in their keyboard settings instead.
//!
//! KDE has no shortcuts for mouse buttons, but it can turn a button into a key. The dictation
//! button becomes F19, and F19 the shortcut. That, and any shortcut taken over from another
//! program, is only borrowed: `borrowed.json` says what to put back.
//!
//! While a program like a remote desktop holds back all shortcuts, guard.rs tells us about the key.

use crate::guard;
use crate::keys::{self, Key, Trigger};
use crate::paths;
use crate::x11;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::process::Command;
use std::time::{Duration, Instant};
use zbus::blocking::{Connection, MessageIterator, Proxy, fdo::DBusProxy};

const SERVICE: &str = "org.kde.kglobalaccel";
const COMPONENT: &str = "localwhisper";
const DICTATE: [&str; 4] = [
    COMPONENT,
    "dictate",
    "LocalWhisper",
    "Dictate (hold, or tap to lock)",
];
const CANCEL: [&str; 4] = [COMPONENT, "cancel", "LocalWhisper", "Cancel dictation"];
/// KGlobalAccel flags: the shortcut is live, and this call overrides any remembered key.
const PRESENT: u32 = 2;
const NO_AUTOLOADING: u32 = 4;
const ESCAPE: i32 = 0x0100_0000;
/// What a mouse button is turned into. Hardly any keyboard has it, but every layout knows it.
pub const STAND_IN: (&str, i32) = ("F19", 0x0100_0042);

/// KDE's own spelling of a list of shortcuts, each of up to four key codes.
type Shortcuts = Vec<(Vec<i32>,)>;

#[derive(Serialize, Deserialize, Default)]
struct Borrowed {
    /// Actions of other programs, with the shortcuts they had.
    shortcuts: Vec<(Vec<String>, Shortcuts)>,
    /// KDE's name of the mouse button, and what it was turned into before, if anything.
    button: Option<(String, Option<String>)>,
}

/// Action, its title, program, its title, context, its title, keys, default keys.
type Holder = (
    String,
    String,
    String,
    String,
    String,
    String,
    Vec<i32>,
    Vec<i32>,
);

pub enum Hotkeys {
    Kde(Kde),
    X11(x11::hotkey::Hotkeys),
}

impl Hotkeys {
    /// Grab the dictation key and report presses to `on_key` from a background thread.
    /// `take` allows taking the key from another program, which only KDE can do.
    pub fn register(key: &str, take: bool, on_key: impl Fn(Key) + Send + 'static) -> Result<Self> {
        if x11::active() {
            return x11::hotkey::Hotkeys::register(key, on_key).map(Self::X11);
        }
        Kde::register(key, take, on_key).map(Self::Kde)
    }

    /// The program that already uses this key, if it can be taken from there.
    pub fn holder(&self, key: &str) -> Result<Option<String>> {
        match self {
            Self::Kde(kde) => kde.holder(key),
            Self::X11(_) => Ok(None),
        }
    }

    /// Move to another key, taking it from another program if need be. The old one stays when
    /// that fails.
    pub fn change(&self, old: &str, new: &str) -> Result<()> {
        match self {
            Self::Kde(kde) => kde.change(old, new),
            Self::X11(x11) => x11.change(old, new),
        }
    }

    /// Esc belongs to us only while recording.
    pub fn grab_escape(&self, on: bool) -> Result<()> {
        match self {
            Self::Kde(kde) => kde.grab_escape(on),
            Self::X11(x11) => x11.grab_escape(on),
        }
    }

    pub fn release(&self) {
        match self {
            Self::Kde(kde) => kde.release(),
            Self::X11(x11) => x11.release(),
        }
    }
}

pub struct Kde {
    accel: Proxy<'static>,
}

impl Kde {
    fn register(key: &str, take: bool, on_key: impl Fn(Key) + Send + 'static) -> Result<Self> {
        keys::parse(key)?;
        let conn = Connection::session()?;
        let bus = DBusProxy::new(&conn)?;
        let there = || -> Result<bool> { Ok(bus.name_has_owner(SERVICE.try_into()?)?) };
        // At login KDE may still be starting.
        let kde = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|names| names.contains("KDE"));
        let until = Instant::now() + Duration::from_secs(if kde { 10 } else { 0 });
        while !there()? && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(250));
        }
        if !there()? {
            bail!("no KDE shortcut service here; bind a key to `localwhisper toggle` yourself");
        }
        let accel = Proxy::new(&conn, SERVICE, "/kglobalaccel", "org.kde.KGlobalAccel")?;
        let this = Self { accel };
        this.accel
            .call::<_, _, ()>("doRegister", &(DICTATE.to_vec(),))?;
        this.accel
            .call::<_, _, ()>("doRegister", &(CANCEL.to_vec(),))?;
        // A crash while recording could have left Esc grabbed.
        this.grab_escape(false)?;
        this.bind(key, take)?;

        let rule = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .sender(SERVICE)?
            .interface("org.kde.kglobalaccel.Component")?
            .path(format!("/component/{COMPONENT}"))?
            .build();
        let signals = MessageIterator::for_match_rule(rule, &conn, Some(64))
            .context("listening for the shortcut")?;
        if let Err(e) = guard::set_up() {
            eprintln!("programs that hold back shortcuts will get the dictation key: {e:#}");
        }
        std::thread::spawn(move || {
            for msg in signals.flatten() {
                let Ok((_, action, _)) = msg.body().deserialize::<(String, String, i64)>() else {
                    continue;
                };
                let header = msg.header();
                let signal = header
                    .member()
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default();
                match (action.as_str(), signal.as_str()) {
                    ("dictate", "globalShortcutPressed") => on_key(Key::Down),
                    ("dictate", "globalShortcutReleased") => on_key(Key::Up),
                    ("cancel", "globalShortcutPressed") => on_key(Key::Cancel),
                    _ => {}
                }
            }
        });
        Ok(this)
    }

    fn bind(&self, key: &str, take: bool) -> Result<()> {
        self.give_back();
        let (modifiers, trigger) = keys::parse(key)?;
        let code = modifiers
            | match trigger {
                Trigger::Key(code) => code,
                Trigger::Button(_) => STAND_IN.1,
            };
        // KDE lets two programs share a key and then picks one, so look who has it.
        let holders = self.others(code)?;
        if let Some(other) = holders.first()
            && !take
        {
            bail!("{key} is already used by {} ({})", other.3, other.1);
        }

        let mut borrowed = Borrowed::default();
        for h in &holders {
            let action = vec![h.2.clone(), h.0.clone(), h.3.clone(), h.1.clone()];
            let had: Shortcuts = self.accel.call("shortcutKeys", &(&action,))?;
            borrowed.shortcuts.push((action, had));
        }
        if let Trigger::Button(number) = trigger {
            let button = match number {
                3 => "MiddleButton".to_string(),
                n => format!("ExtraButton{}", n - 3),
            };
            let before = setting(&place(&button))?;
            borrowed.button = Some((button, before));
        }
        if borrowed.shortcuts.is_empty() && borrowed.button.is_none() {
            return self.grab(key, code);
        }
        // Written first, so that nothing is lost if this is interrupted.
        std::fs::write(paths::borrowed(), serde_json::to_string(&borrowed)?)?;
        let take_over = || -> Result<()> {
            for (action, had) in &borrowed.shortcuts {
                let others = |k: &&(Vec<i32>,)| k.0.first() != Some(&code);
                let left: Shortcuts = had.iter().filter(others).cloned().collect();
                self.accel
                    .call::<_, _, ()>("setForeignShortcutKeys", &(action, left))?;
            }
            if let Some((button, _)) = &borrowed.button {
                set(&place(button), Some(&format!("Key,{}", STAND_IN.0)))?;
            }
            self.grab(key, code)
        };
        take_over().inspect_err(|_| self.give_back())
    }

    fn grab(&self, key: &str, code: i32) -> Result<()> {
        if self.set(&DICTATE, code)? != [code] {
            bail!("{key} is already used by another shortcut");
        }
        Ok(())
    }

    fn others(&self, code: i32) -> Result<Vec<Holder>> {
        let mut holders: Vec<Holder> = self.accel.call("getGlobalShortcutsByKey", &(code,))?;
        holders.retain(|h| h.2 != COMPONENT);
        Ok(holders)
    }

    fn holder(&self, key: &str) -> Result<Option<String>> {
        match keys::parse(key)? {
            (modifiers, Trigger::Key(code)) => {
                let others = self.others(modifiers | code)?;
                Ok(others.into_iter().next().map(|h| h.3))
            }
            (_, Trigger::Button(_)) => Ok(None),
        }
    }

    /// Undo everything that was borrowed.
    fn give_back(&self) {
        let file = paths::borrowed();
        let Ok(text) = std::fs::read_to_string(&file) else {
            return;
        };
        let put_back = || -> Result<()> {
            self.set(&DICTATE, 0)?;
            let borrowed: Borrowed = serde_json::from_str(&text)?;
            for (action, had) in &borrowed.shortcuts {
                self.accel
                    .call::<_, _, ()>("setForeignShortcutKeys", &(action, had))?;
            }
            if let Some((button, before)) = &borrowed.button {
                set(&place(button), before.as_deref())?;
            }
            Ok(std::fs::remove_file(&file)?)
        };
        if let Err(e) = put_back() {
            eprintln!("giving back a borrowed shortcut: {e:#}");
        }
    }

    fn change(&self, old: &str, new: &str) -> Result<()> {
        self.bind(new, true).inspect_err(|_| {
            if let Err(e) = self.bind(old, true) {
                eprintln!("going back to {old}: {e:#}");
            }
        })
    }

    fn set(&self, action: &[&str; 4], code: i32) -> Result<Vec<i32>> {
        let args = (action.to_vec(), vec![code], PRESENT | NO_AUTOLOADING);
        Ok(self.accel.call("setShortcut", &args)?)
    }

    fn grab_escape(&self, on: bool) -> Result<()> {
        if on {
            self.set(&CANCEL, ESCAPE)?;
        } else {
            self.set(&CANCEL, 0)?;
            self.accel
                .call::<_, _, ()>("setInactive", &(CANCEL.to_vec(),))?;
        }
        Ok(())
    }

    fn release(&self) {
        let _ = guard::release();
        let _ = self.grab_escape(false);
        // Being inactive is not enough: KDE would still list the key as ours.
        let _ = self.set(&DICTATE, 0);
        let _ = self
            .accel
            .call::<_, _, ()>("setInactive", &(DICTATE.to_vec(),));
        self.give_back();
    }
}

/// Free shortcuts a crashed instance left behind. KDE keeps them grabbed otherwise, which would
/// leave Esc dead everywhere if the crash happened while recording.
pub fn release_stale() -> Result<()> {
    if x11::active() {
        return Ok(()); // The X server does that by itself.
    }
    let conn = Connection::session()?;
    let accel = Proxy::new(&conn, SERVICE, "/kglobalaccel", "org.kde.KGlobalAccel")?;
    Kde { accel }.release();
    Ok(())
}

/// Where KDE keeps what one mouse button is turned into.
fn place(button: &str) -> String {
    format!("--file kcminputrc --group ButtonRebinds --group Mouse --key {button}")
}

/// One of KDE's settings.
pub fn setting(place: &str) -> Result<Option<String>> {
    let out = Command::new("kreadconfig6")
        .args(place.split(' '))
        .output()
        .context("this needs kreadconfig6 from KDE")?;
    let value = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok((!value.is_empty()).then_some(value))
}

pub fn set(place: &str, value: Option<&str>) -> Result<()> {
    let mut command = Command::new("kwriteconfig6");
    command.args(place.split(' ')).arg("--notify");
    match value {
        Some(value) => command.arg(value),
        None => command.args(["--delete", ""]),
    };
    let status = command
        .status()
        .context("this needs kwriteconfig6 from KDE")?;
    ensure!(status.success(), "KDE did not accept the setting");
    Ok(())
}
