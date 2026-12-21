//! The overlay on Windows: a window that is only there while there is something to see. It lets
//! clicks through and never takes the keyboard.

use crate::icon::Picture;
use crate::overlay::{self, Frame, Pill, Show};
use anyhow::{Context, Result, ensure};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetMonitorInfoW,
    HBITMAP, HDC, HGDIOBJ, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow, SelectObject,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetForegroundWindow,
    HWND_TOPMOST, MSG, PM_REMOVE, PeekMessageW, RegisterClassW, SW_SHOWNOACTIVATE, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::w;

/// Windows may ask the window something at any time.
const ANSWER: Duration = Duration::from_millis(50);

pub fn run(rx: Receiver<Show>, mut pill: Pill) -> Result<()> {
    let class = WNDCLASSW {
        lpfnWndProc: Some(answer),
        lpszClassName: w!("LocalWhisper overlay"),
        ..Default::default()
    };
    // SAFETY: the name is constant, and the function lives as long as the program.
    unsafe { RegisterClassW(&class) };
    while let Ok(show) = rx.recv() {
        pill.set(show);
        if !pill.hidden() {
            // It may work the next time.
            if let Err(e) = appear(&rx, &mut pill) {
                eprintln!("overlay: {e:#}");
            }
        }
    }
    Ok(())
}

unsafe extern "system" fn answer(
    window: HWND,
    message: u32,
    a: windows::Win32::Foundation::WPARAM,
    b: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    // SAFETY: passes on what came in.
    unsafe { DefWindowProcW(window, message, a, b) }
}

/// Until it has faded out again.
fn appear(rx: &Receiver<Show>, pill: &mut Pill) -> Result<()> {
    let surface = Surface::open()?;
    pill.open();
    let mut on_screen = false;
    loop {
        match pill.frame(surface.scale) {
            Frame::Gone => return Ok(()),
            Frame::Same => {}
            Frame::New(picture) => {
                surface.draw(&picture)?;
                if !on_screen {
                    surface.show();
                    on_screen = true;
                }
            }
        }
        match rx.recv_timeout(pill.wait().min(ANSWER)) {
            Ok(show) => pill.set(show),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
        let mut message = MSG::default();
        // SAFETY: the pointer is valid.
        unsafe {
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&message);
            }
        }
    }
}

struct Surface {
    window: HWND,
    at: POINT,
    size: SIZE,
    scale: f32,
    canvas: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    /// Belongs to the bitmap: four bytes for each pixel.
    pixels: *mut u8,
}

impl Surface {
    /// At the bottom of the monitor with the window that will get the text.
    fn open() -> Result<Self> {
        // SAFETY: plain calls with pointers that are valid. What was made is freed by `drop`.
        unsafe {
            let monitor = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            ensure!(GetMonitorInfoW(monitor, &mut info).as_bool(), "no monitor");
            let (mut dpi, mut same) = (96, 96);
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same);
            let scale = dpi as f32 / 96.0;
            let (width, height) = overlay::size(scale);
            let size = SIZE {
                cx: width as i32,
                cy: height as i32,
            };
            // Without the taskbar.
            let area = info.rcWork;
            let at = POINT {
                x: (area.left + area.right - size.cx) / 2,
                y: area.bottom - size.cy - (28.0 * scale).round() as i32,
            };
            let window = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE,
                w!("LocalWhisper overlay"),
                w!("LocalWhisper"),
                WS_POPUP,
                at.x,
                at.y,
                size.cx,
                size.cy,
                None,
                None,
                None,
                None,
            )?;
            let mut this = Self {
                window,
                at,
                size,
                scale,
                canvas: CreateCompatibleDC(None),
                bitmap: HBITMAP::default(),
                before: HGDIOBJ::default(),
                pixels: std::ptr::null_mut(),
            };
            let look = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: size.cx,
                    // Negative: from the top down.
                    biHeight: -size.cy,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut pixels = std::ptr::null_mut();
            this.bitmap = CreateDIBSection(None, &look, DIB_RGB_COLORS, &mut pixels, None, 0)
                .context("no memory for the picture")?;
            this.pixels = pixels.cast();
            this.before = SelectObject(this.canvas, this.bitmap.into());
            Ok(this)
        }
    }

    fn draw(&self, picture: &Picture) -> Result<()> {
        let bgra: Vec<u8> = picture
            .data
            .chunks_exact(4)
            .flat_map(|p| [p[2], p[1], p[0], p[3]])
            .collect();
        let length = (self.size.cx * self.size.cy * 4) as usize;
        ensure!(bgra.len() == length, "the picture has the wrong size");
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // SAFETY: the bitmap has exactly this many bytes, and all pointers live until the call
        // returns.
        unsafe {
            self.pixels.copy_from_nonoverlapping(bgra.as_ptr(), length);
            UpdateLayeredWindow(
                self.window,
                None,
                Some(&self.at),
                Some(&self.size),
                Some(self.canvas),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )?;
        }
        Ok(())
    }

    fn show(&self) {
        // SAFETY: takes no pointers.
        unsafe {
            let _ = ShowWindow(self.window, SW_SHOWNOACTIVATE);
            let same = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            let _ = SetWindowPos(self.window, Some(HWND_TOPMOST), 0, 0, 0, 0, same);
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: all of it is ours, and freed only here.
        unsafe {
            let _ = DestroyWindow(self.window);
            SelectObject(self.canvas, self.before);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.canvas);
        }
    }
}
