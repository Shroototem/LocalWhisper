//! Types text key by key. A keyboard only sends which key is down, so this looks up where the
//! current layout has each letter.

use anyhow::{Context, Result};
use evdev::uinput::VirtualDevice;
use evdev::{EventType, InputEvent, KeyCode};
use std::collections::HashMap;
use std::thread::sleep;
use std::time::Duration;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_keyboard, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use xkbcommon::xkb;

const ENTER: u16 = 28;
const SHIFT: u16 = 42;
const ALT_GR: u16 = 100;
/// From Esc to F12, with all letters. The number pad is among them, but not used.
const KEYS: std::ops::RangeInclusive<u16> = 1..=88;
/// What the Wayland and X11 numbers of keys are ahead.
const AHEAD: u32 = 8;

/// Everything the virtual keyboard has to have.
pub fn keys() -> impl Iterator<Item = KeyCode> {
    KEYS.chain([ALT_GR]).map(KeyCode::new)
}

/// The keys to hold down together for each letter, the modifiers first. `None` if the keyboard
/// lacks one of the letters.
pub fn strokes(text: &str, spot: impl Fn(char) -> Option<Vec<u16>>) -> Option<Vec<Vec<u16>>> {
    let mut all = Vec::new();
    for c in text.chars() {
        match spot(c) {
            Some(keys) => all.push(keys),
            None => {
                for c in plain(c)?.chars() {
                    all.push(spot(c)?);
                }
            }
        }
    }
    Some(all)
}

/// What people type instead of a character that few keyboards have.
fn plain(c: char) -> Option<&'static str> {
    Some(match c {
        '‘' | '’' => "'",
        '“' | '”' => "\"",
        '–' | '—' => "-",
        '…' => "...",
        '\t' | '\u{a0}' | '\u{202f}' => " ",
        _ => return None,
    })
}

/// `press` holds down some keys for that long and lets go of them.
pub fn run(
    strokes: &[Vec<u16>],
    delay: Duration,
    mut press: impl FnMut(&[u16], Duration) -> Result<()>,
) -> Result<()> {
    // Programs lose keys that come faster than this. A key that is held for long repeats.
    let least = Duration::from_millis(1);
    let hold = (delay / 2).clamp(least, Duration::from_millis(30));
    for keys in strokes {
        press(keys, hold)?;
        sleep(delay.saturating_sub(hold).max(least));
    }
    Ok(())
}

/// Says whether it typed the text. Without some letter on the keyboard, it types nothing.
pub fn write(device: &mut VirtualDevice, text: &str, delay: Duration) -> Result<bool> {
    let keymap = keymap()?;
    let spots = spots(&keymap, layout(&keymap), caps_lock());
    let Some(strokes) = strokes(text, |c| spots.get(&c).cloned()) else {
        return Ok(false);
    };
    run(&strokes, delay, |keys, hold| {
        let mut send =
            |key: u16, value| device.emit(&[InputEvent::new(EventType::KEY.0, key, value)]);
        for key in keys {
            send(*key, 1)?;
        }
        sleep(hold);
        for key in keys.iter().rev() {
            send(*key, 0)?;
        }
        Ok(())
    })
    .context("typing the text")?;
    Ok(true)
}

/// Where each letter is.
fn spots(keymap: &xkb::Keymap, layout: u32, caps_lock: bool) -> HashMap<char, Vec<u16>> {
    let code = |key: u16| xkb::Keycode::new(u32::from(key) + AHEAD);
    let bit = |name: &str| match keymap.mod_get_index(name) {
        xkb::MOD_INVALID => 0,
        index => 1 << index,
    };
    let shift = bit(xkb::MOD_NAME_SHIFT);
    let locked = if caps_lock {
        bit(xkb::MOD_NAME_CAPS)
    } else {
        0
    };
    // What AltGr does, if this layout has it.
    let mut state = xkb::State::new(keymap);
    state.update_mask(0, 0, 0, 0, 0, layout);
    let alt_gr = (state.key_get_one_sym(code(ALT_GR)).raw() == 0xfe03).then(|| {
        state.update_key(code(ALT_GR), xkb::KeyDirection::Down);
        state.serialize_mods(xkb::STATE_MODS_DEPRESSED)
    });
    let mut held = vec![(0, vec![]), (shift, vec![SHIFT])];
    if let Some(alt_gr) = alt_gr {
        held.push((alt_gr, vec![ALT_GR]));
        held.push((alt_gr | shift, vec![SHIFT, ALT_GR]));
    }

    let mut spots = HashMap::from([
        // Enter alone sends the message in many chats.
        ('\n', vec![SHIFT, ENTER]),
    ]);
    let mut state = xkb::State::new(keymap);
    for (mask, modifiers) in held {
        state.update_mask(mask, 0, locked, 0, 0, layout);
        for key in KEYS {
            let sym = state.key_get_one_sym(code(key));
            let is_keypad = (0xff80..=0xffbf).contains(&sym.raw());
            let letter = char::from_u32(xkb::keysym_to_utf32(sym));
            if let Some(c) = letter.filter(|c| !c.is_control() && !is_keypad) {
                spots
                    .entry(c)
                    .or_insert_with(|| [modifiers.as_slice(), &[key]].concat());
            }
        }
    }
    spots
}

fn caps_lock() -> bool {
    let lights = std::fs::read_dir("/sys/class/leds");
    lights.into_iter().flatten().flatten().any(|light| {
        light.file_name().to_string_lossy().ends_with("::capslock")
            && std::fs::read_to_string(light.path().join("brightness"))
                .is_ok_and(|on| on.trim() != "0")
    })
}

/// Which of several layouts is in use. Only KDE says so.
fn layout(keymap: &xkb::Keymap) -> u32 {
    let ask = || -> Result<u32> {
        let reply = zbus::blocking::Connection::session()?.call_method(
            Some("org.kde.keyboard"),
            "/Layouts",
            Some("org.kde.KeyboardLayouts"),
            "getLayout",
            &(),
        )?;
        Ok(reply.body().deserialize()?)
    };
    match keymap.num_layouts() {
        0 | 1 => 0,
        _ => ask().unwrap_or(0),
    }
}

/// Every program gets the layout of the keyboard from the desktop.
fn keymap() -> Result<xkb::Keymap> {
    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<State>(&conn)?;
    let qh = queue.handle();
    let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=5, ()).context("no keyboard")?;
    let _keyboard = seat.get_keyboard(&qh, ());
    let mut state = State(None);
    queue.roundtrip(&mut state)?;
    state
        .0
        .context("the desktop does not say what the keyboard layout is")
}

struct State(Option<xkb::Keymap>);

impl Dispatch<wl_keyboard::WlKeyboard, ()> for State {
    fn event(
        this: &mut Self,
        _: &wl_keyboard::WlKeyboard,
        event: wl_keyboard::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_keyboard::Event::Keymap { fd, size, .. } = event {
            let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
            // SAFETY: the compositor hands out a valid keymap file.
            let keymap = unsafe {
                xkb::Keymap::new_from_fd(
                    &context,
                    fd,
                    size as usize,
                    xkb::KEYMAP_FORMAT_TEXT_V1,
                    xkb::KEYMAP_COMPILE_NO_FLAGS,
                )
            };
            this.0 = keymap.ok().flatten();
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

#[cfg(test)]
#[test]
fn finds_letters_on_any_keyboard() {
    let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let flags = xkb::KEYMAP_COMPILE_NO_FLAGS;
    let keymap = xkb::Keymap::new_from_names(&context, "", "", "us,de", "", None, flags).unwrap();
    let find = |text: &str, layout, caps_lock| {
        let spots = spots(&keymap, layout, caps_lock);
        strokes(text, |c| spots.get(&c).cloned())
    };
    assert_eq!(
        find("yY*", 0, false).unwrap(),
        [vec![21], vec![42, 21], vec![42, 9]]
    );
    assert_eq!(
        find("yY1", 0, true).unwrap(),
        [vec![42, 21], vec![21], vec![2]]
    );
    assert_eq!(
        find("yö@", 1, false).unwrap(),
        [vec![44], vec![39], vec![100, 16]]
    );
    assert_eq!(find("’…\n", 0, false).unwrap().len(), 5);
    assert_eq!(find("ö", 0, false), None);
}
