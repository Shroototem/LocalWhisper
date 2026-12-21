//! Names of keys and mouse buttons, as written in config.toml, and their codes.

use anyhow::{Result, bail};

pub const SHIFT: i32 = 0x0200_0000;
pub const CTRL: i32 = 0x0400_0000;
pub const ALT: i32 = 0x0800_0000;
pub const META: i32 = 0x1000_0000;
pub const KEYPAD: i32 = 0x2000_0000;
/// What the key with the logo is called.
const LOGO: &str = if cfg!(windows) { "Win" } else { "Meta" };
const MODIFIERS: [(&str, i32); 4] = [(LOGO, META), ("Ctrl", CTRL), ("Alt", ALT), ("Shift", SHIFT)];

/// What the dictation key and Esc do.
pub enum Key {
    Down,
    Up,
    Cancel,
}

/// What is pressed, as it would be written in config.toml.
#[derive(Clone, Debug, PartialEq)]
pub enum Pressed {
    /// Only modifiers so far, if any: "Meta+".
    Waiting(String),
    /// Pressed and let go again.
    Done(String),
    /// Not a key that can be a shortcut.
    Unusable,
    Cancelled,
}

/// Name, Qt key code, X keysym. Letters, digits and function keys are worked out instead. What
/// Windows calls them is in windows/keys.rs.
const KEYS: &[(&str, i32, u32)] = &[
    ("Space", 0x20, 0x20),
    ("Plus", 0x2b, 0x2b),
    ("Esc", 0x0100_0000, 0xff1b),
    ("Tab", 0x0100_0001, 0xff09),
    ("Backtab", 0x0100_0002, 0xfe20),
    ("Backspace", 0x0100_0003, 0xff08),
    ("Enter", 0x0100_0004, 0xff0d),
    ("Insert", 0x0100_0006, 0xff63),
    ("Delete", 0x0100_0007, 0xffff),
    ("Pause", 0x0100_0008, 0xff13),
    ("Print", 0x0100_0009, 0xff61),
    ("Home", 0x0100_0010, 0xff50),
    ("End", 0x0100_0011, 0xff57),
    ("Left", 0x0100_0012, 0xff51),
    ("Up", 0x0100_0013, 0xff52),
    ("Right", 0x0100_0014, 0xff53),
    ("Down", 0x0100_0015, 0xff54),
    ("PageUp", 0x0100_0016, 0xff55),
    ("PageDown", 0x0100_0017, 0xff56),
    ("CapsLock", 0x0100_0024, 0xffe5),
    ("NumLock", 0x0100_0025, 0xff7f),
    ("ScrollLock", 0x0100_0026, 0xff14),
    ("Menu", 0x0100_0055, 0xff67),
    ("Back", 0x0100_0061, 0x1008_ff26),
    ("Forward", 0x0100_0062, 0x1008_ff27),
    ("VolumeDown", 0x0100_0070, 0x1008_ff11),
    ("VolumeMute", 0x0100_0071, 0x1008_ff12),
    ("VolumeUp", 0x0100_0072, 0x1008_ff13),
    ("MediaStop", 0x0100_0081, 0x1008_ff15),
    ("MediaPrevious", 0x0100_0082, 0x1008_ff16),
    ("MediaNext", 0x0100_0083, 0x1008_ff17),
    ("MediaPause", 0x0100_0085, 0x1008_ff31),
    ("MediaPlayPause", 0x0100_0086, 0x1008_ff14),
    ("HomePage", 0x0100_0090, 0x1008_ff18),
    ("Search", 0x0100_0092, 0x1008_ff1b),
    ("Mail", 0x0100_00a0, 0x1008_ff19),
    ("Calculator", 0x0100_00cb, 0x1008_ff1d),
    ("Tools", 0x0100_00f1, 0x1008_ff81),
    ("MicMute", 0x0100_0113, 0x1008_ffb2),
    ("NumEnter", KEYPAD | 0x0100_0005, 0xff8d),
    ("NumPlus", KEYPAD | 0x2b, 0xffab),
    ("NumMinus", KEYPAD | 0x2d, 0xffad),
    ("NumTimes", KEYPAD | 0x2a, 0xffaa),
    ("NumDivide", KEYPAD | 0x2f, 0xffaf),
    ("NumDot", KEYPAD | 0x2e, 0xffae),
    ("Num0", KEYPAD | 0x30, 0xffb0),
    ("Num1", KEYPAD | 0x31, 0xffb1),
    ("Num2", KEYPAD | 0x32, 0xffb2),
    ("Num3", KEYPAD | 0x33, 0xffb3),
    ("Num4", KEYPAD | 0x34, 0xffb4),
    ("Num5", KEYPAD | 0x35, 0xffb5),
    ("Num6", KEYPAD | 0x36, 0xffb6),
    ("Num7", KEYPAD | 0x37, 0xffb7),
    ("Num8", KEYPAD | 0x38, 0xffb8),
    ("Num9", KEYPAD | 0x39, 0xffb9),
];

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Trigger {
    /// Qt key code.
    Key(i32),
    /// Counted like everywhere: 1 left, 2 right, 3 middle, 4 back, 5 forward.
    Button(u32),
}

/// "Meta+Space" or "Button5": the modifiers as Qt flags, and what to press with them.
pub fn parse(combo: &str) -> Result<(i32, Trigger)> {
    let mut modifiers = 0;
    let mut main = None;
    for part in combo.split('+').map(str::trim) {
        match part.to_lowercase().as_str() {
            "shift" => modifiers |= SHIFT,
            "ctrl" | "control" => modifiers |= CTRL,
            "alt" => modifiers |= ALT,
            "meta" | "super" | "win" => modifiers |= META,
            name => {
                let Some(trigger) = trigger(name) else {
                    bail!("unknown key \"{part}\" in hotkey \"{combo}\"")
                };
                if main.replace(trigger).is_some() {
                    bail!("hotkey \"{combo}\" has more than one main key");
                }
            }
        }
    }
    match main {
        Some(trigger) => Ok((modifiers, trigger)),
        None => bail!("hotkey \"{combo}\" needs a key besides modifiers, for example {LOGO}+Space"),
    }
}

/// `name` is in lower case.
fn trigger(name: &str) -> Option<Trigger> {
    if let Some(n) = name.strip_prefix("button").and_then(|n| n.parse().ok()) {
        // Windows knows five buttons.
        let last = if cfg!(windows) { 5 } else { 27 };
        return (3..=last).contains(&n).then_some(Trigger::Button(n));
    }
    if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<i32>().ok()) {
        return (1..=35)
            .contains(&n)
            .then_some(Trigger::Key(0x0100_0030 + n - 1));
    }
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next())
        && !c.is_control()
        && !c.is_whitespace()
    {
        return Some(Trigger::Key(upper(c) as i32));
    }
    let name = match name {
        "escape" => "esc",
        "return" => "enter",
        "pgup" => "pageup",
        "pgdown" => "pagedown",
        other => other,
    };
    let key = KEYS
        .iter()
        .find(|(known, ..)| known.eq_ignore_ascii_case(name))?;
    Some(Trigger::Key(key.1))
}

pub fn upper(c: char) -> char {
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

/// The name in `KEYS` of a Qt key code.
#[cfg(windows)]
pub fn known(code: i32) -> Option<&'static str> {
    let mut keys = KEYS.iter();
    keys.find(|(_, known, _)| *known == code)
        .map(|(name, ..)| *name)
}

/// The name of a key that was pressed, or `None` when KDE cannot use it.
#[cfg(target_os = "linux")]
pub fn name_of(keysym: u32) -> Option<String> {
    if let Some((name, ..)) = KEYS.iter().find(|(.., sym)| *sym == keysym) {
        return Some(name.to_string());
    }
    if (0xffbe..=0xffe0).contains(&keysym) {
        return Some(format!("F{}", keysym - 0xffbe + 1));
    }
    let c = match keysym {
        0x21..=0x7e | 0xa1..=0xff => char::from_u32(keysym)?,
        _ => xkbcommon::xkb::keysym_to_utf32(keysym.into())
            .try_into()
            .ok()?,
    };
    (!c.is_control() && !c.is_whitespace()).then(|| upper(c).to_string())
}

/// The X keysym of a Qt key code.
#[cfg(target_os = "linux")]
pub fn keysym(code: i32) -> u32 {
    if let Some((.., sym)) = KEYS.iter().find(|(_, known, _)| *known == code) {
        return *sym;
    }
    match code {
        0x0100_0030..=0x0100_0052 => (code - 0x0100_0030) as u32 + 0xffbe,
        _ => xkbcommon::xkb::utf32_to_keysym(code as u32).raw(),
    }
}

/// Put modifiers in front of a name, always in the same order.
pub fn combine(modifiers: i32, name: &str) -> String {
    let held = MODIFIERS.iter().filter(|(_, flag)| modifiers & flag != 0);
    held.map(|(name, _)| *name)
        .chain([name])
        .collect::<Vec<_>>()
        .join("+")
}

/// For people: "Meta + Space", "Mouse button 5".
pub fn label(combo: &str) -> Vec<String> {
    let nice = |part: &str| match part.to_lowercase().as_str() {
        "button3" => "Middle mouse button".to_string(),
        name if matches!(trigger(name), Some(Trigger::Button(_))) => {
            format!("Mouse button {}", &name[6..])
        }
        "plus" => "+".into(),
        "meta" | "super" if cfg!(windows) => LOGO.into(),
        _ => part.to_string(),
    };
    combo.split('+').map(str::trim).map(nice).collect()
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn pressed_keys_can_be_parsed_again() {
        let syms = KEYS.iter().map(|k| k.2);
        for sym in syms
            .chain(0x21..=0x7e)
            .chain(0xffbe..=0xffe0)
            .chain([0xf6, 0x6c1])
        {
            let name = name_of(sym).unwrap();
            assert!(parse(&combine(META | SHIFT, &name)).is_ok(), "{name}");
        }
        assert_eq!(name_of('e' as u32).unwrap(), "E");
        assert_eq!(combine(SHIFT | META, "E"), "Meta+Shift+E");
        assert_eq!(name_of(0x1008_ffa9), None);
        assert_eq!(label("Ctrl+Button5"), ["Ctrl", "Mouse button 5"]);
    }
}
