//! What the app needs on X11 desktops, where nothing depends on the kind of desktop: the dictation
//! key, recording a new one, pressing the paste keys, the clipboard and the overlay.

pub mod capture;
pub mod clipboard;
pub mod hotkey;
pub mod keyboard;
pub mod overlay;

use crate::keys::{self, ALT, CTRL, META, SHIFT};
use anyhow::{Context, Result};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::xkb::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{ConnectionExt as _, ModMask, Window};
use x11rb::rust_connection::RustConnection;

/// Whether this is an X11 session. The settings window decides it the same way.
pub fn active() -> bool {
    let set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    !set("WAYLAND_DISPLAY") && !set("WAYLAND_SOCKET") && set("DISPLAY")
}

fn connect() -> Result<(RustConnection, Window)> {
    let (conn, screen) = x11rb::connect(None).context("no X11 display")?;
    let root = conn.setup().roots[screen].root;
    // A key that is held down otherwise looks as if it was let go and pressed again and again.
    if conn
        .extension_information(xkb::X11_EXTENSION_NAME)?
        .is_some()
    {
        conn.xkb_use_extension(1, 0)?.reply()?;
        let flag = xkb::PerClientFlag::DETECTABLE_AUTO_REPEAT;
        let none = xkb::BoolCtrl::default();
        conn.xkb_per_client_flags(xkb::ID::USE_CORE_KBD.into(), flag, flag, none, none, none)?
            .reply()?;
    }
    Ok((conn, root))
}

const SHIFT_MASK: u16 = 1;
const LOCK_MASK: u16 = 2;
const CTRL_MASK: u16 = 4;

/// What the keys of the keyboard mean.
struct Layout {
    first: u8,
    /// Meanings per key: two each of the first and the second layout, then AltGr of the first, and
    /// AltGr of the second.
    width: usize,
    syms: Vec<u32>,
    alt: u16,
    meta: u16,
    num_lock: u16,
    alt_gr: u16,
}

impl Layout {
    fn load(conn: &RustConnection) -> Result<Self> {
        let setup = conn.setup();
        let (first, last) = (setup.min_keycode, setup.max_keycode);
        let map = conn
            .get_keyboard_mapping(first, last - first + 1)?
            .reply()?;
        let modifiers = conn.get_modifier_mapping()?.reply()?;
        let mut this = Self {
            first,
            width: map.keysyms_per_keycode.into(),
            syms: map.keysyms,
            alt: 0,
            meta: 0,
            num_lock: 0,
            alt_gr: 0,
        };
        let per = usize::from(modifiers.keycodes_per_modifier());
        // The first modifier that has one of these keys. Shift, Lock and Ctrl are always the same.
        let find = |wanted: &[u32]| {
            let has = |codes: &[u8]| {
                let mut syms = codes.iter().flat_map(|&code| this.meanings(code));
                syms.any(|sym| wanted.contains(sym))
            };
            let mut rest = modifiers.keycodes.chunks(per.max(1)).enumerate().skip(3);
            rest.find(|(_, codes)| has(codes))
                .map_or(0, |(i, _)| 1 << i)
        };
        let or = |mask: u16, usual: ModMask| if mask == 0 { usual.into() } else { mask };
        let alt = or(find(&[0xffe9, 0xffea]), ModMask::M1);
        let meta = or(find(&[0xffeb, 0xffec]), ModMask::M4);
        let num_lock = find(&[0xff7f]);
        let alt_gr = find(&[0xfe03]);
        (this.alt, this.meta, this.num_lock, this.alt_gr) = (alt, meta, num_lock, alt_gr);
        Ok(this)
    }

    fn meanings(&self, code: u8) -> &[u32] {
        let row = usize::from(code.saturating_sub(self.first));
        let all = self.syms.chunks(self.width.max(1)).nth(row);
        // Key 0 stands for "none" in the list of modifiers.
        all.filter(|_| code >= self.first).unwrap_or_default()
    }

    /// The keys that give this, and what has to be held with them.
    fn find(&self, sym: u32) -> Vec<(u8, u16)> {
        // Keys have the small letter first.
        let letter = letter(sym).map(|c| c.to_lowercase().to_string());
        let gives = |&other: &u32| {
            let small = || self::letter(other).map(|c| c.to_string());
            other == sym || letter.is_some() && small() == letter
        };
        let is_keypad = (0xff80..=0xffbd).contains(&sym);
        let shift = if is_keypad { 0 } else { SHIFT_MASK };
        let columns = [
            (0, 0),
            (1, shift),
            (2, 0),
            (3, shift),
            (4, self.alt_gr),
            (5, self.alt_gr | shift),
            (6, self.alt_gr),
            (7, self.alt_gr | shift),
        ];
        for (column, modifiers) in columns {
            let codes = self.syms.chunks(self.width.max(1)).enumerate();
            let found: Vec<_> = codes
                .filter(|(_, row)| row.get(column).is_some_and(gives))
                .map(|(i, _)| (self.first + i as u8, modifiers))
                .collect();
            if !found.is_empty() {
                return found;
            }
        }
        Vec::new()
    }

    /// The keys to hold down together to type this, the modifiers first. `second` for the second
    /// layout.
    fn spot(&self, c: char, second: bool, caps_lock: bool) -> Option<Vec<u16>> {
        const SHIFT_KEY: u32 = 0xffe1;
        const ALT_GR_KEY: u32 = 0xfe03;
        let key = |sym| self.find(sym).first().map(|(code, _)| u16::from(*code));
        if c == '\n' {
            // Enter alone sends the message in many chats.
            return Some(vec![key(SHIFT_KEY)?, key(0xff0d)?]);
        }
        let gives = |&sym: &u32| {
            !(0xff80..=0xffbf).contains(&sym)
                && xkbcommon::xkb::keysym_to_utf32(sym.into()) == c as u32
        };
        let (plain, level3) = if second { (2, 6) } else { (0, 4) };
        let columns = [
            (plain, false, false),
            (plain + 1, true, false),
            (level3, false, true),
            (level3 + 1, true, true),
        ];
        columns.into_iter().find_map(|(column, shift, alt_gr)| {
            let mut rows = self.syms.chunks(self.width.max(1));
            let row = rows.position(|row| row.get(column).is_some_and(gives))?;
            let mut keys = Vec::new();
            // Caps Lock turns Shift around, but only for letters.
            if shift != (caps_lock && c.is_alphabetic()) {
                keys.push(key(SHIFT_KEY)?);
            }
            if alt_gr {
                keys.push(key(ALT_GR_KEY)?);
            }
            keys.push(u16::from(self.first) + row as u16);
            Some(keys)
        })
    }

    /// What a key that was just pressed gives, and the modifiers that count with it.
    fn pressed(&self, code: u8, state: u16) -> (u32, i32) {
        let row = self.meanings(code);
        let at = |column: usize| row.get(column).copied().filter(|&sym| sym != 0);
        let second = state >> 13 & 3 == 1 && at(2).is_some();
        let base = if second { 2 } else { 0 };
        let level3 = if second { 6 } else { 4 };
        let base = match self.alt_gr != 0 && state & self.alt_gr != 0 && at(level3).is_some() {
            true => level3,
            false => base,
        };
        let shift = state & SHIFT_MASK != 0;
        let plain = at(base).unwrap_or(0);
        let shifted = at(base + 1).unwrap_or(plain);
        let mut modifiers = self.modifiers(state);
        if (0xff80..=0xffbd).contains(&shifted) {
            let digits = shift != (state & self.num_lock != 0);
            return (if digits { shifted } else { plain }, modifiers);
        }
        if !shift {
            return (plain, modifiers);
        }
        // Shift makes "!" out of "1", so it is part of the key then. Letters keep the Shift.
        if shifted != plain && letter(shifted).is_none() {
            modifiers &= !SHIFT;
        }
        (shifted, modifiers)
    }

    fn modifiers(&self, state: u16) -> i32 {
        let all = self.masks().into_iter();
        all.filter(|(mask, _)| state & mask != 0)
            .fold(0, |all, (_, flag)| all | flag)
    }

    /// From the flags in `keys` to those of the X server.
    fn mask(&self, modifiers: i32) -> u16 {
        let all = self.masks().into_iter();
        all.filter(|(_, flag)| modifiers & flag != 0)
            .fold(0, |all, (mask, _)| all | mask)
    }

    fn masks(&self) -> [(u16, i32); 4] {
        [
            (SHIFT_MASK, SHIFT),
            (CTRL_MASK, CTRL),
            (self.alt, ALT),
            (self.meta, META),
        ]
    }

    /// Nothing, Caps Lock, Num Lock, and both. They count as held keys for the X server.
    fn locks(&self) -> [u16; 4] {
        [0, LOCK_MASK, self.num_lock, LOCK_MASK | self.num_lock]
    }

    /// Everything that is held on purpose, so not Caps Lock and Num Lock.
    fn held(&self, state: u16) -> u16 {
        state & (SHIFT_MASK | CTRL_MASK | self.alt | self.meta | self.alt_gr)
    }

    /// Where a key from the settings is on this keyboard.
    fn locate(&self, modifiers: i32, code: i32, name: &str) -> Result<Vec<(u8, u16)>> {
        let mut found = self.find(keys::keysym(code));
        for (_, held) in &mut found {
            *held |= self.mask(modifiers);
        }
        anyhow::ensure!(!found.is_empty(), "this keyboard has no key for {name}");
        Ok(found)
    }
}

fn letter(sym: u32) -> Option<char> {
    let c = char::from_u32(xkbcommon::xkb::keysym_to_utf32(sym.into()))?;
    c.is_alphabetic().then_some(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A German keyboard with a Russian second layout.
    fn layout() -> Layout {
        let rows = [
            [0x31, 0x21, 0x31, 0x21, 0xb9, 0xa1],             // 1 !
            [0x71, 0x51, 0x6ca, 0x6ea, 0x40, 0x7d9],          // q Q й Й @
            [0xf6, 0xd6, 0x6d6, 0x6f6, 0, 0],                 // ö Ö ж Ж
            [0xff9c, 0xffb1, 0xff9c, 0xffb1, 0, 0],           // Num1
            [0xffc6, 0xffc6, 0xffc6, 0xffc6, 0xffc6, 0xffc6], // F9
        ];
        Layout {
            first: 8,
            width: 6,
            syms: rows.concat(),
            alt: 8,
            meta: 64,
            num_lock: 16,
            alt_gr: 128,
        }
    }

    #[test]
    fn recorded_keys_are_found_again() {
        let layout = layout();
        for (code, state, name) in [
            (8, 0, "1"),
            (8, 1, "!"),
            (9, 64, "Meta+Q"),
            (9, 1 | 4, "Ctrl+Shift+Q"),
            (9, 128, "@"),
            (9, 64 | 1 << 13, "Meta+Й"),
            (10, 8, "Alt+Ö"),
            (11, 16, "Num1"),
            (12, 1, "Shift+F9"),
        ] {
            let (sym, modifiers) = layout.pressed(code, state);
            let pressed = keys::combine(modifiers, &keys::name_of(sym).unwrap());
            assert_eq!(pressed, name);
            let (modifiers, keys::Trigger::Key(key)) = keys::parse(name).unwrap() else {
                panic!("{name} is a key");
            };
            let found = layout.locate(modifiers, key, name).unwrap();
            assert_eq!(found, [(code, layout.held(state))], "{name}");
        }
    }
}
