//! What Windows calls the keys. Its "virtual key" numbers are used here, with one bit more for
//! Enter on the number pad, which otherwise has the same number as the big one.

use crate::keys;
use anyhow::{Context, Result};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyboardLayout, MAPVK_VK_TO_CHAR, MapVirtualKeyExW, VkKeyScanExW,
};

pub const ESC: u32 = 0x1b;
pub const BACKSPACE: u32 = 0x08;
/// Belongs to no key and does nothing. Pressed while Win or Alt is down, it keeps the Start menu or
/// the menu bar from opening when that is let go.
pub const NOTHING: u32 = 0xe8;
/// Added to the number of a key that exists twice.
const SECOND: u32 = 0x100;
const PLUS: i32 = '+' as i32;

/// Both of each, left and right.
pub const MODIFIERS: [(u32, i32); 8] = [
    (0xa0, keys::SHIFT),
    (0xa1, keys::SHIFT),
    (0xa2, keys::CTRL),
    (0xa3, keys::CTRL),
    (0xa4, keys::ALT),
    (0xa5, keys::ALT),
    (0x5b, keys::META),
    (0x5c, keys::META),
];

/// By their names in keys.rs. Letters, digits and function keys are worked out instead, and other
/// characters depend on the keyboard layout.
const CODES: &[(&str, u32)] = &[
    ("Space", 0x20),
    ("Esc", ESC),
    ("Tab", 0x09),
    ("Backtab", 0x09),
    ("Backspace", BACKSPACE),
    ("Enter", 0x0d),
    ("Insert", 0x2d),
    ("Delete", 0x2e),
    ("Pause", 0x13),
    ("Print", 0x2c),
    ("Home", 0x24),
    ("End", 0x23),
    ("Left", 0x25),
    ("Up", 0x26),
    ("Right", 0x27),
    ("Down", 0x28),
    ("PageUp", 0x21),
    ("PageDown", 0x22),
    ("CapsLock", 0x14),
    ("NumLock", 0x90),
    ("ScrollLock", 0x91),
    ("Menu", 0x5d),
    ("Back", 0xa6),
    ("Forward", 0xa7),
    ("VolumeDown", 0xae),
    ("VolumeMute", 0xad),
    ("VolumeUp", 0xaf),
    ("MediaStop", 0xb2),
    ("MediaPrevious", 0xb1),
    ("MediaNext", 0xb0),
    ("MediaPlayPause", 0xb3),
    ("HomePage", 0xac),
    ("Search", 0xaa),
    ("Mail", 0xb4),
    ("Calculator", 0xb7),
    ("Tools", 0xb5),
    ("NumEnter", SECOND | 0x0d),
    ("NumPlus", 0x6b),
    ("NumMinus", 0x6d),
    ("NumTimes", 0x6a),
    ("NumDivide", 0x6f),
    ("NumDot", 0x6e),
    ("Num0", 0x60),
    ("Num1", 0x61),
    ("Num2", 0x62),
    ("Num3", 0x63),
    ("Num4", 0x64),
    ("Num5", 0x65),
    ("Num6", 0x66),
    ("Num7", 0x67),
    ("Num8", 0x68),
    ("Num9", 0x69),
];

/// The number pad without Num Lock, in the order of its digits, and the dot.
const PAD_OFF: [u32; 11] = [
    0x2d, 0x23, 0x28, 0x22, 0x25, 0x0c, 0x27, 0x24, 0x26, 0x21, 0x2e,
];

/// A key as Windows reports it. `extended` tells apart keys that exist twice.
pub fn code(number: u32, extended: bool) -> u32 {
    if number == 0x0d && extended {
        return SECOND | number;
    }
    // The keys of the number pad stay the same whatever Num Lock says.
    match PAD_OFF.iter().position(|&off| off == number) {
        Some(10) if !extended => 0x6e,
        Some(digit) if !extended => 0x60 + digit as u32,
        _ => number,
    }
}

/// The number for Windows, and whether it is the second of two.
pub fn number(code: u32) -> (u16, bool) {
    let twice = [0x5b, 0x5c, 0x5d, 0x6f, 0x90, 0xa3, 0xa5];
    let extended = code & SECOND != 0 || (0x21..=0x2e).contains(&code) || twice.contains(&code);
    (code as u16, extended)
}

/// The key of a Qt key code, see keys.rs.
pub fn find(qt: i32) -> Result<u32> {
    if let 0x0100_0030..=0x0100_0047 = qt {
        return Ok((qt - 0x0100_0030) as u32 + 0x70);
    }
    if let Some(name) = keys::known(qt).filter(|_| qt != PLUS) {
        let code = CODES.iter().find(|(known, _)| *known == name);
        return code
            .map(|(_, code)| *code)
            .with_context(|| format!("Windows has no key called {name}"));
    }
    let c = u32::try_from(qt).ok().and_then(char::from_u32);
    let c = c.context("Windows has no such key")?;
    if c.is_ascii_uppercase() || c.is_ascii_digit() {
        return Ok(c as u32);
    }
    if let Some(code) = (0x01..=0xfe).find(|&code| printed(code) == Some(c)) {
        return Ok(code);
    }
    // One that needs Shift, like + on American keyboards.
    let mut utf16 = [0; 2];
    if c.encode_utf16(&mut utf16).len() == 1 {
        // SAFETY: takes no pointers.
        let found = unsafe { VkKeyScanExW(utf16[0], GetKeyboardLayout(0)) };
        if found != -1 {
            return Ok(found as u32 & 0xff);
        }
    }
    anyhow::bail!("this keyboard has no key for {c}")
}

/// The name for config.toml, or `None` when the key cannot be a shortcut.
pub fn name(code: u32) -> Option<String> {
    if let Some((name, _)) = CODES.iter().find(|(_, known)| *known == code) {
        return Some(name.to_string());
    }
    match code {
        0x70..=0x87 => Some(format!("F{}", code - 0x70 + 1)),
        0x30..=0x39 | 0x41..=0x5a => char::from_u32(code).map(String::from),
        _ => printed(code).map(|c| match c {
            '+' => "Plus".into(),
            c => c.to_string(),
        }),
    }
}

/// What a key types on the current layout, outside of the number pad.
fn printed(code: u32) -> Option<char> {
    if (0x60..=0x6f).contains(&code) || code > 0xff {
        return None;
    }
    // SAFETY: takes no pointers.
    let c = unsafe { MapVirtualKeyExW(code, MAPVK_VK_TO_CHAR, Some(GetKeyboardLayout(0))) };
    // The upper half says that it is an accent for the next letter.
    let c = char::from_u32(c & 0xffff)?;
    (!c.is_control() && !c.is_whitespace()).then(|| keys::upper(c))
}

fn down(code: u32) -> bool {
    // SAFETY: takes no pointers.
    unsafe { GetAsyncKeyState(code as i32) < 0 }
}

/// The modifiers that are down, one by one.
pub fn held() -> impl Iterator<Item = (u32, i32)> {
    MODIFIERS.into_iter().filter(|&(code, _)| down(code))
}

/// The modifiers that are down, as in keys.rs.
pub fn modifiers() -> i32 {
    held().fold(0, |all, (_, flag)| all | flag)
}
