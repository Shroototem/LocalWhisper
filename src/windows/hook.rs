//! Sees every key and mouse button before any program does, and can keep it from them.

use super::keys;
use anyhow::{Context, Result};
use std::cell::RefCell;
use std::sync::mpsc::channel;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::{
    GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HHOOK, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, MSG, MSLLHOOKSTRUCT,
    PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SetTimer, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MBUTTONDOWN, WM_MBUTTONUP, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_TIMER,
    WM_XBUTTONDOWN, WM_XBUTTONUP,
};

/// Marks the key presses of LocalWhisper itself.
const OURS: usize = 0x4c57_5350;
/// Windows drops a hook without a word once it was too slow, for example while the computer woke
/// up. So it is set again now and then, in milliseconds.
const RENEW: u32 = 60_000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Input {
    /// See keys.rs.
    Key(u32),
    /// Counted like in crate::keys: 1 left, 2 right, 3 middle, 4 back, 5 forward.
    Button(u32),
}

/// Gets what was pressed or let go, and says whether to keep it from all other programs.
type Handler = Box<dyn FnMut(Input, bool) -> bool>;

thread_local! {
    static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
}

/// Ends when dropped.
pub struct Hook(u32);

impl Hook {
    /// With `mouse`, mouse buttons too. The handler has to be quick: everything typed waits for it.
    pub fn start(
        mouse: bool,
        handler: impl FnMut(Input, bool) -> bool + Send + 'static,
    ) -> Result<Self> {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            HANDLER.set(Some(Box::new(handler)));
            // SAFETY: plain calls with pointers that are valid for their length.
            unsafe {
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
                let mut message = MSG::default();
                // From here on the thread can be sent messages.
                let _ = PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE);
                let mut hooks = match set(mouse) {
                    Ok(hooks) => hooks,
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        return;
                    }
                };
                let _ = tx.send(Ok(GetCurrentThreadId()));
                SetTimer(None, 0, RENEW, None);
                while GetMessageW(&mut message, None, 0, 0).0 > 0 {
                    if message.message == WM_TIMER
                        && let Ok(new) = set(mouse)
                    {
                        free(&std::mem::replace(&mut hooks, new));
                    }
                }
                free(&hooks);
            }
        });
        let thread = rx.recv().context("the keyboard thread ended")??;
        Ok(Self(thread))
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        // SAFETY: takes no pointers.
        let _ = unsafe { PostThreadMessageW(self.0, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

fn set(mouse: bool) -> Result<Vec<HHOOK>> {
    // SAFETY: both functions have the signature that Windows wants, and live as long as the program.
    unsafe {
        let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0)
            .context("Windows does not let LocalWhisper see the keyboard")?;
        let mut hooks = vec![keyboard];
        if mouse {
            match SetWindowsHookExW(WH_MOUSE_LL, Some(on_button), None, 0) {
                Ok(hook) => hooks.push(hook),
                Err(e) => {
                    free(&hooks);
                    return Err(e).context("Windows does not let LocalWhisper see the mouse");
                }
            }
        }
        Ok(hooks)
    }
}

fn free(hooks: &[HHOOK]) {
    for hook in hooks {
        // SAFETY: takes no pointers.
        let _ = unsafe { UnhookWindowsHookEx(*hook) };
    }
}

unsafe extern "system" fn on_key(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    if code >= 0 {
        // SAFETY: Windows passes this for every key.
        let key = unsafe { *(data.0 as *const KBDLLHOOKSTRUCT) };
        let down = [WM_KEYDOWN, WM_SYSKEYDOWN].contains(&(message.0 as u32));
        let number = keys::code(key.vkCode, key.flags.contains(LLKHF_EXTENDED));
        if key.dwExtraInfo != OURS && handle(Input::Key(number), down) {
            return LRESULT(1);
        }
    }
    // SAFETY: passes on what came in.
    unsafe { CallNextHookEx(None, code, message, data) }
}

unsafe extern "system" fn on_button(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    let (button, down) = match message.0 as u32 {
        WM_LBUTTONDOWN => (1, true),
        WM_LBUTTONUP => (1, false),
        WM_RBUTTONDOWN => (2, true),
        WM_RBUTTONUP => (2, false),
        WM_MBUTTONDOWN => (3, true),
        WM_MBUTTONUP => (3, false),
        WM_XBUTTONDOWN => (4, true),
        WM_XBUTTONUP => (4, false),
        _ => (0, false),
    };
    if code >= 0 && button != 0 {
        // SAFETY: Windows passes this for every movement and click.
        let mouse = unsafe { *(data.0 as *const MSLLHOOKSTRUCT) };
        let button = match button {
            // Which of the two is in the upper half, from 1.
            4 => 3 + (mouse.mouseData >> 16),
            button => button,
        };
        if handle(Input::Button(button), down) {
            return LRESULT(1);
        }
    }
    // SAFETY: passes on what came in.
    unsafe { CallNextHookEx(None, code, message, data) }
}

fn handle(input: Input, down: bool) -> bool {
    HANDLER.with(|handler| match handler.try_borrow_mut() {
        Ok(mut handler) => handler.as_mut().is_some_and(|handle| handle(input, down)),
        Err(_) => false,
    })
}

/// Press and let go of keys, all in one go so that nothing the user types gets in between.
pub fn press(steps: &[(u32, bool)]) -> Result<()> {
    let inputs: Vec<INPUT> = steps
        .iter()
        .map(|&(code, down)| {
            let (number, extended) = keys::number(code);
            let mut flags = Default::default();
            if extended {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            if !down {
                flags |= KEYEVENTF_KEYUP;
            }
            // SAFETY: takes no pointers.
            let scan = unsafe { MapVirtualKeyW(number.into(), MAPVK_VK_TO_VSC) };
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(number),
                        wScan: scan as u16,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: OURS,
                    },
                },
            }
        })
        .collect();
    send(&inputs)
}

/// Type a letter, whether the keyboard has it or not.
pub fn write(c: char) -> Result<()> {
    let mut units = [0; 2];
    let units = c.encode_utf16(&mut units).iter();
    let inputs: Vec<INPUT> = units
        .flat_map(|unit| [Default::default(), KEYEVENTF_KEYUP].map(|flags| (*unit, flags)))
        .map(|(unit, flags)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE | flags,
                    time: 0,
                    dwExtraInfo: OURS,
                },
            },
        })
        .collect();
    send(&inputs)
}

fn send(inputs: &[INPUT]) -> Result<()> {
    // SAFETY: the inputs are complete, and their size is right.
    let sent = unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        return Err(windows::core::Error::from_thread()).context("Windows blocked the key press");
    }
    Ok(())
}
