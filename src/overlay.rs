//! The small pill at the bottom of the screen: live waveform while recording, dots while working.

use crate::audio::Level;
use crate::x11;
use anyhow::{Context, Result, anyhow};
use smithay_client_toolkit::compositor::{
    CompositorHandler, CompositorState, FrameCallbackData, Region,
};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::reexports::calloop::EventLoop;
use smithay_client_toolkit::reexports::calloop::channel::{self, Event, Sender};
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::reexports::client::globals::registry_queue_init;
use smithay_client_toolkit::reexports::client::protocol::{
    wl_output::{Transform, WlOutput},
    wl_shm,
    wl_surface::WlSurface,
};
use smithay_client_toolkit::reexports::client::{Connection, QueueHandle};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
    LayerSurfaceConfigure,
};
use smithay_client_toolkit::shm::{Shm, ShmHandler, slot::SlotPool};
use smithay_client_toolkit::{delegate_registry, registry_handlers};
use std::time::{Duration, Instant};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform as Tf};

pub const WIDTH: u32 = 176;
pub const HEIGHT: u32 = 44;
const BARS: usize = 25;
const FADE: f32 = 0.12;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Show {
    Hidden,
    Recording,
    /// Recording hands-free.
    Locked,
    Busy,
    /// A short red flash that hides itself.
    Error,
}

pub struct Overlay {
    /// Filled the first time the overlay is wanted.
    tx: Option<Sender<Show>>,
    enabled: bool,
    level: Level,
}

impl Overlay {
    pub fn start(enabled: bool, level: Level) -> Self {
        let mut this = Self {
            tx: None,
            enabled: false,
            level,
        };
        this.enable(enabled);
        this
    }

    pub fn enable(&mut self, on: bool) {
        if !on {
            self.show(Show::Hidden);
        } else if self.tx.is_none() {
            let (tx, rx) = channel::channel();
            let level = self.level.clone();
            std::thread::spawn(move || {
                let pill = Pill::new(level);
                let result = match x11::active() {
                    true => x11::overlay::run(rx, pill),
                    false => run(rx, pill),
                };
                if let Err(e) = result {
                    eprintln!("overlay unavailable: {e:#}");
                }
            });
            self.tx = Some(tx);
        }
        self.enabled = on;
    }

    pub fn show(&self, what: Show) {
        if self.enabled
            && let Some(tx) = &self.tx
        {
            let _ = tx.send(what);
        }
    }
}

/// What the overlay shows, and how it moves.
pub struct Pill {
    show: Show,
    since: Instant,
    level: Level,
    levels: [f32; BARS],
    last_shift: Instant,
    opacity: f32,
    last_frame: Instant,
}

impl Pill {
    fn new(level: Level) -> Self {
        let now = Instant::now();
        Self {
            show: Show::Hidden,
            since: now,
            level,
            levels: [0.0; BARS],
            last_shift: now,
            opacity: 0.0,
            last_frame: now,
        }
    }

    pub fn set(&mut self, show: Show) {
        if show == Show::Recording {
            self.levels = [0.0; BARS];
        }
        self.show = show;
        self.since = Instant::now();
    }

    pub fn hidden(&self) -> bool {
        self.show == Show::Hidden
    }

    /// Fade in from here.
    pub fn open(&mut self) {
        self.opacity = 0.0;
        self.last_frame = Instant::now();
    }

    /// `None` when it has faded out.
    pub fn frame(&mut self, scale: u32) -> Option<Pixmap> {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        if self.show == Show::Error && self.since.elapsed() > Duration::from_millis(900) {
            self.show = Show::Hidden;
        }
        let visible = !self.hidden();
        self.opacity = (self.opacity + if visible { dt } else { -dt } / FADE).clamp(0.0, 1.0);
        if !visible && self.opacity == 0.0 {
            return None;
        }
        if now - self.last_shift > Duration::from_millis(45) {
            self.last_shift = now;
            self.levels.rotate_left(1);
            self.levels[BARS - 1] = self.level.get();
        }
        Some(paint(
            self.show,
            &self.levels,
            self.since.elapsed().as_secs_f32(),
            self.opacity,
            scale,
        ))
    }
}

struct App {
    registry: RegistryState,
    outputs: OutputState,
    compositor: CompositorState,
    layers: LayerShell,
    shm: Shm,
    pool: SlotPool,
    qh: QueueHandle<App>,
    surface: Option<LayerSurface>,
    configured: bool,
    scale: i32,
    pill: Pill,
}

fn run(rx: channel::Channel<Show>, pill: Pill) -> Result<()> {
    let conn = Connection::connect_to_env().context("no Wayland display")?;
    let (globals, queue) = registry_queue_init(&conn)?;
    let qh: QueueHandle<App> = queue.handle();
    let shm = Shm::bind(&globals, &qh)?;
    let mut app = App {
        registry: RegistryState::new(&globals),
        outputs: OutputState::new(&globals, &qh),
        compositor: CompositorState::bind(&globals, &qh)?,
        layers: LayerShell::bind(&globals, &qh).context("this desktop has no layer-shell")?,
        pool: SlotPool::new((WIDTH * HEIGHT * 4 * 4) as usize, &shm)?,
        shm,
        qh,
        surface: None,
        configured: false,
        scale: 1,
        pill,
    };
    let mut events: EventLoop<App> = EventLoop::try_new()?;
    let handle = events.handle();
    WaylandSource::new(conn, queue)
        .insert(handle.clone())
        .map_err(|e| anyhow!("{e}"))?;
    handle
        .insert_source(rx, |event, _, app| {
            if let Event::Msg(show) = event {
                app.set(show);
            }
        })
        .map_err(|e| anyhow!("{e}"))?;
    loop {
        events.dispatch(None, &mut app)?;
    }
}

impl App {
    fn set(&mut self, show: Show) {
        self.pill.set(show);
        if show != Show::Hidden && self.surface.is_none() {
            self.open();
        }
    }

    fn open(&mut self) {
        let surface = self.compositor.create_surface(&self.qh);
        let layer = self.layers.create_layer_surface(
            &self.qh,
            surface,
            Layer::Overlay,
            Some("localwhisper"),
            None,
        );
        layer.set_anchor(Anchor::BOTTOM);
        layer.set_margin(0, 0, 28, 0);
        layer.set_size(WIDTH, HEIGHT);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        // Clicks pass straight through.
        if let Ok(empty) = Region::new(&self.compositor) {
            layer.set_input_region(Some(empty.wl_region()));
        }
        layer.commit();
        self.configured = false;
        self.pill.open();
        self.surface = Some(layer);
    }

    fn draw(&mut self) {
        let scale = self.scale.max(1) as u32;
        let Some(picture) = self.pill.frame(scale) else {
            self.surface = None;
            return;
        };
        let Some(layer) = &self.surface else { return };
        let (w, h) = (WIDTH * scale, HEIGHT * scale);
        let Ok((buffer, canvas)) =
            self.pool
                .create_buffer(w as i32, h as i32, w as i32 * 4, wl_shm::Format::Argb8888)
        else {
            return;
        };
        for (to, from) in canvas
            .chunks_exact_mut(4)
            .zip(picture.data().chunks_exact(4))
        {
            to.copy_from_slice(&[from[2], from[1], from[0], from[3]]);
        }
        let surface = layer.wl_surface();
        surface.set_buffer_scale(scale as i32);
        surface.damage_buffer(0, 0, w as i32, h as i32);
        surface.frame(&self.qh, FrameCallbackData(surface.clone()));
        if buffer.attach_to(surface).is_ok() {
            layer.commit();
        }
    }
}

fn paint(show: Show, levels: &[f32], time: f32, opacity: f32, scale: u32) -> Pixmap {
    let (w, h) = (WIDTH as f32, HEIGHT as f32);
    let mut pix = Pixmap::new(WIDTH * scale, HEIGHT * scale).expect("size is not zero");
    let tf = Tf::from_scale(scale as f32, scale as f32);
    let fill = |pix: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]| {
        if let Some(path) = pill(x, y, w, h) {
            let mut paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            let [r, g, b, a] = c;
            paint.set_color(Color::from_rgba(r, g, b, (a * opacity).clamp(0.0, 1.0)).unwrap());
            pix.fill_path(&path, &paint, FillRule::Winding, tf, None);
        }
    };
    fill(&mut pix, 0.0, 0.0, w, h, [0.07, 0.07, 0.09, 0.94]);
    if let Some(path) = pill(0.5, 0.5, w - 1.0, h - 1.0) {
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        paint.set_color(Color::from_rgba(1.0, 1.0, 1.0, 0.14 * opacity).unwrap());
        pix.stroke_path(&path, &paint, &Stroke::default(), tf, None);
    }

    match show {
        Show::Recording | Show::Locked => {
            let color = match show {
                Show::Locked => [0.45, 0.80, 1.0, 1.0],
                _ => [1.0, 1.0, 1.0, 0.95],
            };
            let step = 5.0;
            let left = (w - (levels.len() as f32 - 1.0) * step) / 2.0;
            for (i, level) in levels.iter().enumerate() {
                // Taper both ends so the wave fades out towards the edge of the pill.
                let edge = (i.min(levels.len() - 1 - i) as f32 / 5.0).min(1.0);
                let tall = 3.0 + level.powf(1.3) * 25.0 * (0.35 + 0.65 * edge);
                let mut c = color;
                c[3] *= 0.35 + 0.65 * edge;
                fill(
                    &mut pix,
                    left + i as f32 * step - 1.5,
                    (h - tall) / 2.0,
                    3.0,
                    tall,
                    c,
                );
            }
        }
        Show::Busy | Show::Hidden => {
            for i in 0..3 {
                let wave = ((time * 6.0 - i as f32 * 0.9).sin() + 1.0) / 2.0;
                let size = 5.0 + wave * 2.5;
                let x = w / 2.0 + (i as f32 - 1.0) * 14.0;
                let c = [1.0, 1.0, 1.0, 0.35 + 0.6 * wave];
                fill(&mut pix, x - size / 2.0, (h - size) / 2.0, size, size, c);
            }
        }
        Show::Error => fill(
            &mut pix,
            w / 2.0 - 22.0,
            h / 2.0 - 1.5,
            44.0,
            3.0,
            [1.0, 0.36, 0.36, 1.0],
        ),
    }
    pix
}

/// A rectangle with fully rounded ends.
fn pill(x: f32, y: f32, w: f32, h: f32) -> Option<tiny_skia::Path> {
    let r = w.min(h) / 2.0;
    let k = r * 0.5523;
    let (right, bottom) = (x + w, y + h);
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(right - r, y);
    p.cubic_to(right - r + k, y, right, y + r - k, right, y + r);
    p.line_to(right, bottom - r);
    p.cubic_to(
        right,
        bottom - r + k,
        right - r + k,
        bottom,
        right - r,
        bottom,
    );
    p.line_to(x + r, bottom);
    p.cubic_to(x + r - k, bottom, x, bottom - r + k, x, bottom - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    p.close();
    p.finish()
}

impl CompositorHandler for App {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        scale: i32,
    ) {
        self.scale = scale;
    }
    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: Transform,
    ) {
    }
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, surface: &WlSurface, _: u32) {
        // Ignore callbacks from a surface that has since been replaced.
        if self
            .surface
            .as_ref()
            .is_some_and(|l| l.wl_surface() == surface)
        {
            self.draw();
        }
    }
    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: &WlOutput,
    ) {
    }
    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: &WlOutput,
    ) {
    }
}

impl LayerShellHandler for App {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {
        self.surface = None;
    }
    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &LayerSurface,
        _: LayerSurfaceConfigure,
        _: u32,
    ) {
        if !self.configured {
            self.configured = true;
            self.draw();
        }
    }
}

impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
}

impl ShmHandler for App {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState];
}

delegate_registry!(App);
smithay_client_toolkit::delegate_dispatch2!(App);
