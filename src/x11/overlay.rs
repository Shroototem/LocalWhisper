//! The window of the overlay on X11.

use crate::overlay::{Frame, HEIGHT, Pill, Show, WIDTH};
use anyhow::{Context, Result, ensure};
use smithay_client_toolkit::reexports::calloop::channel::Channel;
use std::time::Duration;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{
    AtomEnum, ClipOrdering, ColormapAlloc, ConfigureWindowAux, ConnectionExt as _, CreateGCAux,
    CreateWindowAux, Gcontext, ImageFormat, PropMode, Rectangle, StackMode, VisualClass, Window,
    WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

/// News from the app is looked for at least this often.
const NEWS: Duration = Duration::from_millis(25);

pub fn run(rx: Channel<Show>, mut pill: Pill) -> Result<()> {
    let (conn, screen) = x11rb::connect(None).context("no X11 display")?;
    let dpi = x11rb::resource_manager::new_from_default(&conn)?.get_value::<f32>("Xft.dpi", "");
    let scale = (dpi.ok().flatten().unwrap_or(96.0) / 96.0).round();
    let scale = scale.clamp(1.0, 4.0) as u32;
    let mut surface: Option<Surface> = None;
    loop {
        let mut news = match surface {
            Some(_) => rx.try_recv().ok(),
            None => Some(rx.recv()?),
        };
        while let Some(show) = news {
            pill.set(show);
            news = rx.try_recv().ok();
        }
        if surface.is_none() {
            if pill.hidden() {
                continue;
            }
            pill.open();
            surface = Some(Surface::open(&conn, screen, scale)?);
        }
        while conn.poll_for_event()?.is_some() {}
        match (pill.frame(scale as f32), &surface) {
            (Frame::New(picture), Some(surface)) => surface.draw(&conn, &picture.data)?,
            (Frame::Gone, _) => {
                if let Some(surface) = surface.take() {
                    conn.destroy_window(surface.window)?;
                    conn.free_gc(surface.gc)?;
                    conn.flush()?;
                }
            }
            _ => {}
        }
        std::thread::sleep(pill.wait().min(NEWS));
    }
}

struct Surface {
    window: Window,
    gc: Gcontext,
    size: (u16, u16),
    depth: u8,
}

impl Surface {
    fn open(conn: &RustConnection, screen: usize, scale: u32) -> Result<Self> {
        let name = format!("_NET_WM_CM_S{screen}");
        let screen = &conn.setup().roots[screen];
        // Without a compositor there is no transparency.
        let compositor = conn.intern_atom(false, name.as_bytes())?.reply()?.atom;
        let compositor = conn.get_selection_owner(compositor)?.reply()?.owner != x11rb::NONE;
        let deep = screen.allowed_depths.iter().find(|d| d.depth == 32);
        let deep = deep.and_then(|d| {
            let mut visuals = d.visuals.iter();
            visuals.find(|v| v.class == VisualClass::TRUE_COLOR)
        });
        let (depth, visual) = match deep.filter(|_| compositor) {
            Some(visual) => (32, visual.visual_id),
            None => (screen.root_depth, screen.root_visual),
        };
        ensure!(
            matches!(depth, 24 | 32),
            "the screen has {depth} bit colors"
        );

        // At the bottom of the monitor with the mouse.
        let mouse = conn.query_pointer(screen.root)?.reply()?;
        let mut area = (0, 0, screen.width_in_pixels, screen.height_in_pixels);
        if let Ok(reply) = conn.randr_get_monitors(screen.root, true)?.reply() {
            let mut monitors = reply.monitors.iter();
            let here = monitors.find(|m| {
                let (x, y) = (mouse.root_x - m.x, mouse.root_y - m.y);
                (0..m.width as i16).contains(&x) && (0..m.height as i16).contains(&y)
            });
            if let Some(m) = here {
                area = (m.x, m.y, m.width, m.height);
            }
        }
        let size = ((WIDTH * scale) as u16, (HEIGHT * scale) as u16);
        let x = area.0 + (area.2 as i16 - size.0 as i16) / 2;
        let y = area.1 + area.3 as i16 - size.1 as i16 - 28 * scale as i16;

        let colormap = conn.generate_id()?;
        conn.create_colormap(ColormapAlloc::NONE, colormap, screen.root, visual)?;
        let window = conn.generate_id()?;
        let look = CreateWindowAux::new()
            .background_pixel(0)
            .border_pixel(0)
            .override_redirect(1)
            .colormap(colormap);
        conn.create_window(
            depth,
            window,
            screen.root,
            x,
            y,
            size.0,
            size.1,
            0,
            WindowClass::INPUT_OUTPUT,
            visual,
            &look,
        )?
        .check()?;
        conn.free_colormap(colormap)?;
        let atom = |name: &str| -> Result<u32> {
            Ok(conn.intern_atom(false, name.as_bytes())?.reply()?.atom)
        };
        let kind = atom("_NET_WM_WINDOW_TYPE")?;
        let notification = [atom("_NET_WM_WINDOW_TYPE_NOTIFICATION")?];
        let replace = PropMode::REPLACE;
        conn.change_property32(replace, window, kind, AtomEnum::ATOM, &notification)?;
        let class = b"localwhisper\0localwhisper\0";
        conn.change_property8(replace, window, AtomEnum::WM_CLASS, AtomEnum::STRING, class)?;
        let shape = |kind, parts: &[Rectangle]| -> Result<()> {
            let (set, order) = (shape::SO::SET, ClipOrdering::UNSORTED);
            conn.shape_rectangles(set, kind, order, window, 0, 0, parts)?;
            Ok(())
        };
        // Clicks pass straight through.
        shape(shape::SK::INPUT, &[])?;
        if depth != 32 {
            shape(shape::SK::BOUNDING, &rounded(size))?;
        }
        let top = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
        conn.configure_window(window, &top)?;
        let gc = conn.generate_id()?;
        conn.create_gc(gc, window, &CreateGCAux::new())?;
        conn.map_window(window)?;
        Ok(Self {
            window,
            gc,
            size,
            depth,
        })
    }

    fn draw(&self, conn: &RustConnection, rgba: &[u8]) -> Result<()> {
        let pixels: Vec<u8> = rgba
            .chunks_exact(4)
            .flat_map(|p| [p[2], p[1], p[0], p[3]])
            .collect();
        let (w, h) = self.size;
        let format = ImageFormat::Z_PIXMAP;
        conn.put_image(
            format,
            self.window,
            self.gc,
            w,
            h,
            0,
            0,
            0,
            self.depth,
            &pixels,
        )?;
        Ok(conn.flush()?)
    }
}

/// The pill in lines of pixels.
fn rounded((w, h): (u16, u16)) -> Vec<Rectangle> {
    let r = f32::from(h) / 2.0;
    let line = |y: u16| {
        let from_middle = f32::from(y) + 0.5 - r;
        let inset = (r - (r * r - from_middle * from_middle).sqrt()).round() as u16;
        Rectangle {
            x: inset as i16,
            y: y as i16,
            width: w - 2 * inset,
            height: 1,
        }
    };
    (0..h).map(line).collect()
}
