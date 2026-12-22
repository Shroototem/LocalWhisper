//! Puts text into whatever window has focus: fill the clipboard, press the paste keys, then put
//! the old clipboard back. Or type it letter by letter.

use crate::config::{Insert, Method};
use crate::keys::{self, ALT, CTRL, META, SHIFT, Trigger};
use crate::windows::{hook, keys as codes};
use anyhow::{Context, Result, bail};
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, GlobalFree, HANDLE, HGLOBAL, HWND,
};
use windows::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL,
    TOKEN_QUERY, TokenIntegrityLevel,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData,
    GetClipboardFormatNameW, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GetForegroundWindow, GetWindowThreadProcessId, HWND_MESSAGE,
};
use windows::core::{HSTRING, PCWSTR, w};

/// Clipboards bigger than this, or slower to get, are not worth holding up a paste for.
const MAX_SAVED: usize = 64 << 20;
const MAX_WAIT: Duration = Duration::from_millis(1500);
/// Between copying and pasting, and again before the old clipboard comes back.
const CLIPBOARD_WAIT: Duration = Duration::from_millis(250);

const TEXT: u32 = 1;
const OEM_TEXT: u32 = 7;
const DIB: u32 = 8;
const UNICODE_TEXT: u32 = 13;
const DIB_V5: u32 = 17;
/// Pictures and the like, which are not plain memory.
const NOT_MEMORY: [u32; 8] = [2, 3, 9, 14, 0x80, 0x82, 0x83, 0x8e];

pub struct Inserter {
    cfg: Insert,
    /// Modifiers and the main key to paste with. `None` if text is only copied.
    keys: Option<Vec<u32>>,
    /// What was dictated last, and the clipboard from before that.
    saved: Option<(String, Vec<Data>)>,
}

/// A clipboard format and its content.
type Data = (u32, Vec<u8>);

impl Inserter {
    pub fn new(cfg: &Insert) -> Result<Self> {
        let keys = match cfg.method {
            Method::Copy => None,
            Method::Paste | Method::Type => Some(parse_keys(&cfg.paste_keys)?),
        };
        Ok(Self {
            cfg: cfg.clone(),
            keys,
            saved: None,
        })
    }

    pub fn copy_only(cfg: &Insert) -> Self {
        Self {
            cfg: cfg.clone(),
            keys: None,
            saved: None,
        }
    }

    /// Follow up with [`Self::restore_clipboard`].
    pub fn insert(&mut self, text: &str) -> Result<()> {
        let Some(keys) = &self.keys else {
            return copy(text);
        };
        check_window()?;
        if self.cfg.method == Method::Type {
            let_go_of_modifiers()?;
            return write_out(text, Duration::from_millis(self.cfg.type_delay_ms))
                .context("typing the text");
        }
        let text = for_windows(text);
        if self.cfg.restore_clipboard {
            self.saved = read()
                .inspect_err(|e| eprintln!("reading the clipboard: {e:#}"))
                .ok()
                .map(|data| (text.clone(), data));
        }
        write(&[&[(UNICODE_TEXT, bytes(&text))], &hidden(true)[..]].concat())?;
        sleep(CLIPBOARD_WAIT);
        let_go_of_modifiers()?;
        let down = keys.iter().map(|key| (*key, true));
        let up = keys.iter().rev().map(|key| (*key, false));
        hook::press(&down.chain(up).collect::<Vec<_>>()).context("pressing the paste keys")
    }

    /// Leave the next text on the clipboard.
    pub fn forget_clipboard(&mut self) {
        self.saved = None;
    }

    /// Put back what was on the clipboard before the last paste.
    pub fn restore_clipboard(&mut self) {
        let Some((text, mut data)) = self.saved.take() else {
            return;
        };
        // Slow apps fetch the clipboard a little after the key press.
        sleep(CLIPBOARD_WAIT);
        let restore = || -> Result<()> {
            // Something else was copied meanwhile.
            if current_text()? != Some(text) {
                return Ok(());
            }
            if !data.is_empty() {
                data.extend(hidden(false));
            }
            write(&data)
        };
        if let Err(e) = restore() {
            eprintln!("restoring the clipboard: {e:#}");
        }
    }
}

fn write_out(text: &str, delay: Duration) -> Result<()> {
    const SHIFT_KEY: u32 = 0xa0;
    const ENTER: u32 = 0x0d;
    for c in text.chars() {
        match c {
            // Enter alone sends the message in many chats.
            '\n' => hook::press(&[
                (SHIFT_KEY, true),
                (ENTER, true),
                (ENTER, false),
                (SHIFT_KEY, false),
            ])?,
            _ => hook::write(c)?,
        }
        // Programs lose letters that come faster than this.
        sleep(delay.max(Duration::from_millis(1)));
    }
    Ok(())
}

/// Plain copy that stays on the clipboard.
pub fn copy(text: &str) -> Result<()> {
    write(&[(UNICODE_TEXT, bytes(&for_windows(text)))]).context("setting the clipboard")
}

/// Whether these settings can work.
pub fn check(cfg: &Insert) -> Result<()> {
    parse_keys(&cfg.paste_keys).map(drop)
}

/// Before the process ends: no key stays down, because all are pressed and let go in one go.
pub fn let_go() {}

fn parse_keys(combo: &str) -> Result<Vec<u32>> {
    let (modifiers, trigger) =
        keys::parse(combo).with_context(|| format!("bad paste_keys \"{combo}\""))?;
    let Trigger::Key(main) = trigger else {
        bail!("paste_keys cannot be a mouse button");
    };
    // The left ones.
    let all = [(META, 0x5b), (CTRL, 0xa2), (ALT, 0xa4), (SHIFT, 0xa0)];
    let held = all.iter().filter(|(flag, _)| modifiers & flag != 0);
    let mut keys: Vec<u32> = held.map(|(_, code)| *code).collect();
    keys.push(codes::find(main)?);
    Ok(keys)
}

/// The paste keys would turn into some other shortcut with the ones that are still held down.
fn let_go_of_modifiers() -> Result<()> {
    let start = Instant::now();
    while codes::modifiers() != 0 {
        if start.elapsed() > Duration::from_secs(5) {
            let first = [(codes::NOTHING, true), (codes::NOTHING, false)];
            let held = codes::held().map(|(code, _)| (code, false));
            return hook::press(&first.into_iter().chain(held).collect::<Vec<_>>());
        }
        sleep(Duration::from_millis(10));
    }
    Ok(())
}

/// Windows drops what a normal program types into the window of an administrator's program, without
/// saying so.
fn check_window() -> Result<()> {
    // SAFETY: plain calls with pointers that are valid. Every handle is closed once.
    unsafe {
        let mut process = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut process));
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) else {
            return Ok(());
        };
        let theirs = level(process);
        let _ = CloseHandle(process);
        let above = match (theirs, level(GetCurrentProcess())) {
            (Ok(theirs), Ok(ours)) => theirs > ours,
            (Err(e), _) => e.code() == ERROR_ACCESS_DENIED.to_hresult(),
            _ => false,
        };
        if above {
            bail!("that window runs as administrator, and Windows keeps other programs out of it");
        }
    }
    Ok(())
}

/// How much Windows trusts a process.
unsafe fn level(process: HANDLE) -> windows::core::Result<u32> {
    // SAFETY: the buffer is as long as said, and Windows fills it with a label that points into it.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(process, TOKEN_QUERY, &mut token)?;
        let mut label = [0u64; 32];
        let size = size_of_val(&label) as u32;
        let to = Some(label.as_mut_ptr().cast());
        let result = GetTokenInformation(token, TokenIntegrityLevel, to, size, &mut 0);
        let _ = CloseHandle(token);
        result?;
        let sid = (*label.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let last = u32::from(*GetSidSubAuthorityCount(sid)) - 1;
        Ok(*GetSidSubAuthority(sid, last))
    }
}

fn for_windows(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

fn bytes(text: &str) -> Vec<u8> {
    let units = text.encode_utf16().chain([0]);
    units.flat_map(u16::to_le_bytes).collect()
}

/// Keeps the text out of the clipboard history (Win+V) and the clipboard of other devices, and with
/// `all` also away from other programs that watch the clipboard.
fn hidden(all: bool) -> Vec<Data> {
    let names = [
        w!("CanIncludeInClipboardHistory"),
        w!("CanUploadToCloudClipboard"),
        w!("ExcludeClipboardContentFromMonitorProcessing"),
    ];
    let names = &names[..if all { 3 } else { 2 }];
    // SAFETY: the names are constant.
    let format = |name: &PCWSTR| unsafe { RegisterClipboardFormatW(*name) };
    names
        .iter()
        .map(|name| (format(name), vec![0; 4]))
        .collect()
}

/// The open clipboard. Other programs cannot use it meanwhile.
struct Clipboard(HWND);

impl Clipboard {
    fn open() -> Result<Self> {
        // SAFETY: plain calls. The window belongs to this thread and is destroyed on it.
        unsafe {
            // What is put on the clipboard needs an owner. It is gone again right after, because
            // Windows would send it messages, and nobody here would answer.
            let owner = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                &HSTRING::new(),
                Default::default(),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )?;
            for _ in 0..50 {
                if OpenClipboard(Some(owner)).is_ok() {
                    return Ok(Self(owner));
                }
                sleep(Duration::from_millis(20));
            }
            let _ = DestroyWindow(owner);
        }
        bail!("another program is holding the clipboard")
    }

    fn formats(&self) -> Vec<u32> {
        let mut last = 0;
        std::iter::from_fn(|| {
            // SAFETY: takes no pointers.
            last = unsafe { EnumClipboardFormats(last) };
            (last != 0).then_some(last)
        })
        .collect()
    }

    fn get(&self, format: u32) -> Option<Vec<u8>> {
        // SAFETY: the memory belongs to the clipboard, stays while it is open, and is as long as
        // Windows says.
        unsafe {
            let memory = HGLOBAL(GetClipboardData(format).ok()?.0);
            let size = GlobalSize(memory);
            let from = GlobalLock(memory);
            if from.is_null() {
                return None;
            }
            let data = std::slice::from_raw_parts(from.cast::<u8>(), size).to_vec();
            let _ = GlobalUnlock(memory);
            Some(data)
        }
    }

    fn put(&self, format: u32, data: &[u8]) -> Result<()> {
        // SAFETY: the new memory is as long as the data. It belongs to the clipboard afterwards,
        // unless that failed.
        unsafe {
            let memory = GlobalAlloc(GMEM_MOVEABLE, data.len().max(1))?;
            let to = GlobalLock(memory);
            if !to.is_null() {
                to.cast::<u8>()
                    .copy_from_nonoverlapping(data.as_ptr(), data.len());
                let _ = GlobalUnlock(memory);
            }
            if let Err(e) = SetClipboardData(format, Some(HANDLE(memory.0))) {
                let _ = GlobalFree(Some(memory));
                return Err(e.into());
            }
        }
        Ok(())
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        // SAFETY: both are open, and on this thread.
        unsafe {
            let _ = CloseClipboard();
            let _ = DestroyWindow(self.0);
        }
    }
}

fn current_text() -> Result<Option<String>> {
    let Some(data) = Clipboard::open()?.get(UNICODE_TEXT) else {
        return Ok(None);
    };
    let units = data.as_chunks().0.iter().map(|b| u16::from_le_bytes(*b));
    let units: Vec<u16> = units.take_while(|unit| *unit != 0).collect();
    Ok(Some(String::from_utf16_lossy(&units)))
}

/// Everything on the clipboard that can be put back.
fn read() -> Result<Vec<Data>> {
    let clipboard = Clipboard::open()?;
    let start = Instant::now();
    let mut left = MAX_SAVED;
    let mut out: Vec<Data> = Vec::new();
    for format in clipboard.formats() {
        // Windows makes these from others by itself.
        let has = |other| out.iter().any(|(format, _)| *format == other);
        let made = match format {
            TEXT | OEM_TEXT => has(UNICODE_TEXT),
            DIB => has(DIB_V5),
            DIB_V5 => has(DIB),
            _ => false,
        };
        // The last ranges are the private ones of single programs.
        if made || NOT_MEMORY.contains(&format) || (0x200..0x400).contains(&format) || ole(format) {
            continue;
        }
        if start.elapsed() > MAX_WAIT {
            break;
        }
        if let Some(data) = clipboard.get(format).filter(|data| data.len() <= left) {
            left -= data.len();
            out.push((format, data));
        }
    }
    Ok(out)
}

/// These point to the program that filled the clipboard, so they are worthless without it.
fn ole(format: u32) -> bool {
    let mut name = [0; 32];
    // SAFETY: the length comes with the buffer.
    let length = unsafe { GetClipboardFormatNameW(format, &mut name) };
    let name = String::from_utf16_lossy(&name[..length.max(0) as usize]);
    ["DataObject", "Ole Private Data"].contains(&name.as_str())
}

fn write(data: &[Data]) -> Result<()> {
    let clipboard = Clipboard::open()?;
    // SAFETY: takes no pointers. The clipboard is open.
    unsafe { EmptyClipboard()? };
    for (format, data) in data {
        clipboard.put(*format, data)?;
    }
    Ok(())
}
