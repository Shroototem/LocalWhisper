//! The small pill at the bottom of the screen: live waveform while recording, dots while working.

use crate::audio::Level;
use crate::icon::Picture;
use crate::x11;
use anyhow::{Context, Result, anyhow};
use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState, Region};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::reexports::calloop::channel::{self, Event, Sender};
use smithay_client_toolkit::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay_client_toolkit::reexports::calloop::{EventLoop, LoopHandle};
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

pub const WIDTH: u32 = 176;
pub const HEIGHT: u32 = 44;
const BARS: usize = 25;
const FADE: f32 = 0.12;
/// The wave moves on by one bar this often.
const SHIFT: Duration = Duration::from_millis(45);
/// How often a fade is drawn, and the dots while working.
const FADING: Duration = Duration::from_millis(16);
const DOTS: Duration = Duration::from_millis(33);
/// How long an error stays.
const ERROR: Duration = Duration::from_millis(900);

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
    /// The scale of the picture on screen, 0 if it is out of date.
    drawn: u32,
}

pub enum Frame {
    /// It has faded out.
    Gone,
    /// The one on screen is still right.
    Same,
    New(Picture),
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
            drawn: 0,
        }
    }

    pub fn set(&mut self, show: Show) {
        if show == Show::Recording {
            self.levels = [0.0; BARS];
        }
        self.show = show;
        self.since = Instant::now();
        self.drawn = 0;
    }

    pub fn hidden(&self) -> bool {
        self.show == Show::Hidden
    }

    /// Fade in from here.
    pub fn open(&mut self) {
        self.opacity = 0.0;
        self.last_frame = Instant::now();
        self.drawn = 0;
    }

    /// A new picture only when it differs from the last one.
    pub fn frame(&mut self, scale: u32) -> Frame {
        let now = Instant::now();
        let step = (now - self.last_frame).as_secs_f32().min(0.1) / FADE;
        self.last_frame = now;
        if self.show == Show::Error && self.since.elapsed() > ERROR {
            self.set(Show::Hidden);
        }
        let visible = !self.hidden();
        let opacity = self.opacity + if visible { step } else { -step };
        let opacity = opacity.clamp(0.0, 1.0);
        let mut changed = opacity != self.opacity || self.drawn != scale;
        self.opacity = opacity;
        if !visible && opacity == 0.0 {
            return Frame::Gone;
        }
        let wave = matches!(self.show, Show::Recording | Show::Locked);
        if wave && now - self.last_shift >= SHIFT {
            let before = self.levels;
            self.last_shift = now;
            self.levels.rotate_left(1);
            self.levels[BARS - 1] = self.level.get();
            changed |= self.levels != before;
        }
        // The dots never stand still.
        changed |= matches!(self.show, Show::Busy | Show::Hidden);
        if !changed {
            return Frame::Same;
        }
        self.drawn = scale;
        let time = self.since.elapsed().as_secs_f32();
        Frame::New(paint(self.show, &self.levels, time, opacity, scale))
    }

    /// How long the picture stays as it is.
    pub fn wait(&self) -> Duration {
        let fading = if self.hidden() {
            self.opacity > 0.0
        } else {
            self.opacity < 1.0
        };
        match self.show {
            _ if fading => FADING,
            Show::Recording | Show::Locked => {
                (self.last_shift + SHIFT).saturating_duration_since(Instant::now())
            }
            Show::Error => (self.since + ERROR).saturating_duration_since(Instant::now()),
            Show::Busy | Show::Hidden => DOTS,
        }
    }
}

struct App {
    handle: LoopHandle<'static, App>,
    /// Whether the timer that draws is running.
    ticking: bool,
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
    let mut events: EventLoop<App> = EventLoop::try_new()?;
    let handle = events.handle();
    let mut app = App {
        handle: handle.clone(),
        ticking: false,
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

    /// Draw what changed since the last time, and say when to look again.
    fn draw(&mut self) -> TimeoutAction {
        let scale = self.scale.max(1) as u32;
        let picture = match self.pill.frame(scale) {
            Frame::Gone => {
                self.surface = None;
                self.ticking = false;
                return TimeoutAction::Drop;
            }
            Frame::Same => None,
            Frame::New(picture) => Some(picture),
        };
        if let (Some(picture), Some(layer), true) = (picture, &self.surface, self.configured) {
            let (w, h) = (WIDTH * scale, HEIGHT * scale);
            let format = wl_shm::Format::Argb8888;
            if let Ok((buffer, canvas)) =
                self.pool
                    .create_buffer(w as i32, h as i32, w as i32 * 4, format)
            {
                for (to, from) in canvas.chunks_exact_mut(4).zip(picture.data.chunks_exact(4)) {
                    to.copy_from_slice(&[from[2], from[1], from[0], from[3]]);
                }
                let surface = layer.wl_surface();
                surface.set_buffer_scale(scale as i32);
                surface.damage_buffer(0, 0, w as i32, h as i32);
                if buffer.attach_to(surface).is_ok() {
                    layer.commit();
                }
            }
        }
        TimeoutAction::ToDuration(self.pill.wait())
    }

    /// Start drawing, once the desktop has placed the surface.
    fn start(&mut self) {
        if !self.ticking {
            let timer = self
                .handle
                .insert_source(Timer::immediate(), |_, _, app| app.draw());
            self.ticking = timer.is_ok();
        }
    }
}

fn paint(show: Show, levels: &[f32], time: f32, opacity: f32, scale: u32) -> Picture {
    let (w, h) = (WIDTH as f32, HEIGHT as f32);
    let mut pix = Picture::new(WIDTH * scale, HEIGHT * scale);
    let scale = scale as f32;
    // A rectangle with fully rounded ends.
    let mut pill = |x: f32, y: f32, w: f32, h: f32, line: Option<f32>, [r, g, b, a]: [f32; 4]| {
        let rect = [x, y, w, h].map(|v| v * scale);
        let color = [r, g, b, (a * opacity).clamp(0.0, 1.0)];
        pix.rounded(
            rect,
            w.min(h) / 2.0 * scale,
            line.map(|l| l * scale),
            |_, _| color,
        );
    };
    pill(0.0, 0.0, w, h, None, [0.07, 0.07, 0.09, 0.94]);
    pill(0.5, 0.5, w - 1.0, h - 1.0, Some(1.0), [1.0, 1.0, 1.0, 0.14]);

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
                let x = left + i as f32 * step - 1.5;
                pill(x, (h - tall) / 2.0, 3.0, tall, None, c);
            }
        }
        Show::Busy | Show::Hidden => {
            for i in 0..3 {
                let wave = ((time * 6.0 - i as f32 * 0.9).sin() + 1.0) / 2.0;
                let size = 5.0 + wave * 2.5;
                let x = w / 2.0 + (i as f32 - 1.0) * 14.0;
                let c = [1.0, 1.0, 1.0, 0.35 + 0.6 * wave];
                pill(x - size / 2.0, (h - size) / 2.0, size, size, None, c);
            }
        }
        Show::Error => {
            let red = [1.0, 0.36, 0.36, 1.0];
            pill(w / 2.0 - 22.0, h / 2.0 - 1.5, 44.0, 3.0, None, red);
        }
    }
    pix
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
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: u32) {}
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
            self.start();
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

smithay_client_toolkit::delegate_compositor!(App);
smithay_client_toolkit::delegate_output!(App);
smithay_client_toolkit::delegate_shm!(App);
smithay_client_toolkit::delegate_layer!(App);
delegate_registry!(App);
