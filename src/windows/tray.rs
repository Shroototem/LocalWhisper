//! The icon next to the clock, and notifications, which Windows ties to such an icon.

use crate::icon::{self, Look};
use crate::tray::{Action, View};
use anyhow::{Context, Result};
use std::cell::{Cell, RefCell};
use std::sync::Mutex;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_INFO, NIIF_NOSOUND, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NIN_SELECT, NOTIFYICON_VERSION_4, NOTIFYICONDATAW,
    NOTIFYICONDATAW_0, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIcon, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon,
    DestroyMenu, DispatchMessageW, EVENT_SYSTEM_FOREGROUND, FindWindowW, GetClassNameW,
    GetCursorPos, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, HICON, IsWindow,
    MF_SEPARATOR, MF_STRING, MSG, PM_REMOVE, PeekMessageW, PostMessageW, RegisterClassW,
    RegisterWindowMessageW, SM_CXSMICON, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, TrackPopupMenu, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_APP,
    WM_CONTEXTMENU, WM_DISPLAYCHANGE, WM_ENDSESSION, WM_NULL, WNDCLASSW, WS_POPUP,
};
use windows::core::{HSTRING, PCWSTR, w};

/// From the icon.
const CLICK: u32 = WM_APP;
/// There is a new view or a new notification.
const NEWS: u32 = WM_APP + 1;
/// The icon was chosen with the keyboard.
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;
/// How long a notification is shown, if its icon is only there for that.
const SHOWN: Duration = Duration::from_secs(6);

/// The window of the icon in this process, 0 if there is none.
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static VIEW: Mutex<Option<View>> = Mutex::new(None);
/// Title and text of the next notification.
static NOTICES: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
/// Notifications with an icon of their own that are still being shown.
static SHOWING: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
    /// The window the user was in last.
    static LAST: Cell<HWND> = Cell::new(HWND::default());
}

struct Tray {
    window: HWND,
    send: Box<dyn Fn(Action)>,
    icon: Cell<HICON>,
    /// Comes when the taskbar was started again and has forgotten all icons.
    created: u32,
}

pub struct Icon;

pub fn start(view: View, send: impl Fn(Action) + Send + 'static) -> Option<Icon> {
    *VIEW.lock().unwrap() = Some(view);
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let window = match window() {
            Ok(window) => window,
            Err(e) => {
                let _ = tx.send(Err(e));
                return;
            }
        };
        // SAFETY: the name is constant, and `changed` lives as long as the program.
        let created = unsafe {
            let _ = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(changed),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
            LAST.set(GetForegroundWindow());
            RegisterWindowMessageW(w!("TaskbarCreated"))
        };
        let tray = Tray {
            window,
            send: Box::new(send),
            icon: Cell::default(),
            created,
        };
        tray.add();
        TRAY.set(Some(tray));
        WINDOW.store(window.0 as isize, Ordering::SeqCst);
        let _ = tx.send(Ok(()));
        news();
        let mut message = MSG::default();
        // SAFETY: the pointer is valid.
        unsafe {
            while GetMessageW(&mut message, None, 0, 0).0 > 0 {
                DispatchMessageW(&message);
            }
        }
    });
    match rx.recv() {
        Ok(Ok(())) => Some(Icon),
        Ok(Err(e)) => {
            eprintln!("tray icon unavailable: {e:#}");
            None
        }
        Err(_) => None,
    }
}

impl Icon {
    pub fn show(&self, view: View) {
        *VIEW.lock().unwrap() = Some(view);
        news();
    }
}

/// Wake the thread of the icon. `false` if there is none.
fn news() -> bool {
    let window = HWND(WINDOW.load(Ordering::SeqCst) as *mut _);
    // SAFETY: takes no pointers.
    !window.is_invalid()
        && unsafe { PostMessageW(Some(window), NEWS, WPARAM(0), LPARAM(0)) }.is_ok()
}

pub fn notify(title: &str, body: &str) {
    NOTICES.lock().unwrap().push((title.into(), body.into()));
    if news() {
        return;
    }
    // The app has only just started or is about to end, or this is another process.
    SHOWING.fetch_add(1, Ordering::SeqCst);
    std::thread::spawn(|| {
        if let Err(e) = notify_alone() {
            eprintln!("notification: {e:#}");
        }
        SHOWING.fetch_sub(1, Ordering::SeqCst);
    });
}

/// Show all waiting notifications with an icon that is only there for that.
fn notify_alone() -> Result<()> {
    std::thread::sleep(Duration::from_millis(300));
    let notices = std::mem::take(&mut *NOTICES.lock().unwrap());
    if notices.is_empty() {
        return Ok(()); // The icon of the app came and has shown it.
    }
    let window = window()?;
    let image = image(window, Look::Ready)?;
    let mut data = data(window);
    data.uFlags = NIF_ICON | NIF_TIP | NIF_SHOWTIP;
    data.hIcon = image;
    write(&mut data.szTip, "LocalWhisper");
    tell(NIM_ADD, &data);
    tell(NIM_SETVERSION, &data);
    for (title, body) in notices {
        tell(NIM_MODIFY, &notice(window, &title, &body));
        let start = Instant::now();
        while start.elapsed() < SHOWN {
            let mut message = MSG::default();
            // SAFETY: the pointer is valid.
            unsafe {
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    tell(NIM_DELETE, &data);
    // SAFETY: made above.
    let _ = unsafe { DestroyIcon(image) };
    Ok(())
}

/// Before the process ends: take the icon away, or it stays until the mouse is on it. Notifications
/// with an icon of their own are shown to the end.
pub fn finish() {
    let window = HWND(WINDOW.swap(0, Ordering::SeqCst) as *mut _);
    if !window.is_invalid() {
        tell(NIM_DELETE, &data(window));
    }
    let start = Instant::now();
    while SHOWING.load(Ordering::SeqCst) > 0 && start.elapsed() < 3 * SHOWN {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Never shown. It gets what happens to the icon.
fn window() -> Result<HWND> {
    let class = WNDCLASSW {
        lpfnWndProc: Some(answer),
        lpszClassName: w!("LocalWhisper"),
        ..Default::default()
    };
    // SAFETY: the names are constant, and `answer` lives as long as the program.
    unsafe {
        // Fails if there is one already.
        RegisterClassW(&class);
        // Not one only for messages: those do not hear of a new taskbar, or of the end of Windows.
        CreateWindowExW(
            Default::default(),
            w!("LocalWhisper"),
            w!("LocalWhisper"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        )
        .context("no window for the icon")
    }
}

unsafe extern "system" fn answer(window: HWND, message: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    TRAY.with(|tray| {
        // Only borrowed for a moment by `start`. A menu lets messages in while it is open.
        let Ok(tray) = tray.try_borrow() else { return };
        let Some(tray) = tray.as_ref().filter(|tray| tray.window == window) else {
            return;
        };
        match message {
            CLICK
                if [WM_CONTEXTMENU, NIN_SELECT, NIN_KEYSELECT].contains(&(b.0 as u32 & 0xffff)) =>
            {
                tray.menu()
            }
            NEWS => {
                tray.update();
                for (title, body) in std::mem::take(&mut *NOTICES.lock().unwrap()) {
                    tell(NIM_MODIFY, &notice(window, &title, &body));
                }
            }
            WM_DISPLAYCHANGE => tray.update(),
            // Logging out or shutting down.
            WM_ENDSESSION if a.0 != 0 => (tray.send)(Action::Quit),
            message if message == tray.created => tray.add(),
            _ => {}
        }
    });
    // SAFETY: passes on what came in.
    unsafe { DefWindowProcW(window, message, a, b) }
}

impl Tray {
    fn add(&self) {
        let mut data = self.look();
        data.uFlags |= NIF_MESSAGE;
        data.uCallbackMessage = CLICK;
        // The taskbar may not be there yet when the app starts at login. Then it reports itself.
        tell(NIM_ADD, &data);
        tell(NIM_SETVERSION, &data);
    }

    fn update(&self) {
        tell(NIM_MODIFY, &self.look());
    }

    fn look(&self) -> NOTIFYICONDATAW {
        let view = VIEW.lock().unwrap().clone().unwrap_or_default();
        let mut data = data(self.window);
        data.uFlags = NIF_TIP | NIF_SHOWTIP;
        write(&mut data.szTip, &format!("LocalWhisper\n{}", view.tip()));
        match image(self.window, view.look()) {
            Ok(icon) => {
                data.uFlags |= NIF_ICON;
                data.hIcon = icon;
                let old = self.icon.replace(icon);
                // SAFETY: it was made here. The taskbar has a copy of its own.
                let _ = unsafe { DestroyIcon(old) };
            }
            Err(e) => eprintln!("tray icon: {e:#}"),
        }
        data
    }

    fn menu(&self) {
        let view = VIEW.lock().unwrap().clone().unwrap_or_default();
        let entries = view.menu();
        // SAFETY: plain calls with pointers that are valid. The menu is destroyed at the end.
        let chosen = unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };
            for (i, entry) in entries.iter().enumerate() {
                let _ = match entry {
                    Some((label, _)) => AppendMenuW(menu, MF_STRING, i + 1, &HSTRING::from(*label)),
                    None => AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()),
                };
            }
            let mut at = POINT::default();
            let _ = GetCursorPos(&mut at);
            // Without this the menu would not close when something else is clicked.
            let _ = SetForegroundWindow(self.window);
            let how = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
            let chosen = TrackPopupMenu(menu, how, at.x, at.y, None, self.window, None).0;
            let _ = PostMessageW(Some(self.window), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(menu);
            chosen
        };
        let entry = entries.into_iter().nth((chosen - 1).max(0) as usize);
        let action = entry.flatten().map(|(_, action)| action);
        let action = action.filter(|_| chosen > 0);
        // Back to where the text is meant to go.
        let back = LAST.get();
        // SAFETY: takes no pointers.
        unsafe {
            if !matches!(action, Some(Action::Settings(_))) && IsWindow(Some(back)).as_bool() {
                let _ = SetForegroundWindow(back);
            }
        }
        if let Some(action) = action {
            (self.send)(action);
        }
    }
}

/// The user went to another window.
unsafe extern "system" fn changed(
    _: HWINEVENTHOOK,
    _: u32,
    window: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let mut process = 0;
    // SAFETY: the pointer is valid.
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    // The window of the icon can be reported in spite of WINEVENT_SKIPOWNPROCESS.
    if process != std::process::id() && !of_the_taskbar(window) {
        LAST.set(window);
    }
}

/// Whether it belongs to the desktop itself, like the taskbar and the menus around it. The windows
/// that show folders belong to the same program.
fn of_the_taskbar(window: HWND) -> bool {
    // SAFETY: plain calls with pointers that are valid.
    unsafe {
        let process = |window| {
            let mut process = 0;
            GetWindowThreadProcessId(window, Some(&mut process));
            process
        };
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), None).unwrap_or_default();
        if process(window) != process(taskbar) {
            return false;
        }
        let mut class = [0; 32];
        let length = GetClassNameW(window, &mut class);
        String::from_utf16_lossy(&class[..length.max(0) as usize]) != "CabinetWClass"
    }
}

fn data(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        Anonymous: NOTIFYICONDATAW_0 {
            uVersion: NOTIFYICON_VERSION_4,
        },
        ..Default::default()
    }
}

fn notice(window: HWND, title: &str, body: &str) -> NOTIFYICONDATAW {
    let mut data = data(window);
    data.uFlags = NIF_INFO;
    data.dwInfoFlags = NIIF_INFO | NIIF_NOSOUND;
    write(&mut data.szInfoTitle, title);
    // Without a text there would be no notification.
    write(&mut data.szInfo, if body.is_empty() { " " } else { body });
    data
}

fn tell(what: windows::Win32::UI::Shell::NOTIFY_ICON_MESSAGE, data: &NOTIFYICONDATAW) {
    // SAFETY: the pointer is valid, and the data says how long it is.
    let _ = unsafe { Shell_NotifyIconW(what, data) };
}

/// As much of it as fits, with a zero at the end.
fn write(to: &mut [u16], text: &str) {
    let mut at = 0;
    for c in text.chars() {
        if at + c.len_utf16() >= to.len() {
            break;
        }
        at += c.encode_utf16(&mut to[at..]).len();
    }
    to[at] = 0;
}

/// In the size that the taskbar wants.
fn image(window: HWND, look: Look) -> Result<HICON> {
    // SAFETY: the pixels are as many as the size says.
    unsafe {
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), None).unwrap_or(window);
        let dpi = GetDpiForWindow(taskbar).max(96);
        let size = GetSystemMetricsForDpi(SM_CXSMICON, dpi).clamp(16, 256);
        let pixels = icon::draw(size as u32, look);
        let bgra: Vec<u8> = pixels
            .straight()
            .flat_map(|[r, g, b, a]| [b, g, r, a])
            .collect();
        // Which pixels stay clear is in the colours. One bit each here, in whole pairs of bytes.
        let mask = vec![0; ((size + 15) / 16 * 2 * size) as usize];
        let icon = CreateIcon(None, size, size, 1, 32, mask.as_ptr(), bgra.as_ptr());
        icon.context("no memory for the icon")
    }
}
