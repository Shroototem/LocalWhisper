//! The window of the overlay on Wayland.

use super::{Frame, HEIGHT, Pill, Show, WIDTH};
use anyhow::{Context, Result, anyhow};
use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState, Region};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::reexports::calloop::channel::{self, Event};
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

pub fn run(rx: channel::Channel<Show>, pill: Pill) -> Result<()> {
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
        let picture = match self.pill.frame(scale as f32) {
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
