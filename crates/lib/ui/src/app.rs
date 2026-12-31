/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use devkit::device::DeviceId;
use devkit::device::display::Display;
use devkit::device::input::{self, Change, ChipAxis, Contact, Mapping, MappingAxis, Report, Subscription};
use devkit::executor::{join, timeout};
use devkit::heap::Caps;
use devkit::sync::{Mutex, OnceLock, Receiver, Semaphore, Sender, channel};
use devkit::thread;
use devkit::time::{Duration, Instant};
use devkit_gfx::{DisplayList, GlyphCache, MaskCache, Rect, Rotation};

use crate::component::{Component, Screen};
use crate::copies::Copies;
use crate::erased::Erased;
use crate::error::Result;
use crate::external::{ExternalSurface, Overlay, Picture, Policy, render_overlay};
use crate::keyboard::KeyboardMode;
use crate::node::NodeIndex;
use crate::paint::{BANDS, Shown};
use crate::plugin::{Plugin, PluginContext, PluginInit, Store, UiEvent};
use crate::presenter::{Config, Presenter, Stats, Strips};
use crate::text_buffer::TextInput;
use crate::theme::{ColorMode, Theme};
use crate::tree::Tree;

const MAX_CONTACTS: usize = 10;
const QUEUE_DEPTH: usize = 32;
const FRAME: Duration = Duration::from_millis(16);
const IDLE_WAIT: Duration = Duration::from_secs(3600);
const CARET_WAIT: Duration = Duration::from_millis(250);
const REPEAT_WAIT: Duration = Duration::from_millis(20);
const HOLE_WAIT: Duration = Duration::from_millis(100);
const SURFACE_WAIT: Duration = Duration::from_secs(1);
const TAP_HOLD: Duration = Duration::from_millis(40);
const DROP_LOG_EVERY: u32 = 256;

pub struct AppConfig {
    pub theme: &'static Theme,
    pub presenter: Config,
    pub glyph_cache_bytes: usize,
    pub glyph_cache_caps: Caps,
    /// For the masks of round corners, rings and shadows. What a frame needs is
    /// kept beyond it.
    pub mask_cache_bytes: usize,
    pub mask_cache_caps: Caps,
    pub keyboard: KeyboardMode,
    pub plugins: Vec<Box<dyn Plugin>>,
    /// The partition where `Store` keeps its keys; `None` for the first one for
    /// NVS.
    pub nvs_partition: Option<&'static str>,
    pub nvs_namespace: &'static str,
}

impl AppConfig {
    pub fn new(theme: &'static Theme) -> Self {
        Self {
            theme,
            presenter: Config::default(),
            glyph_cache_bytes: 128 * 1024,
            glyph_cache_caps: Caps::EXTERNAL,
            mask_cache_bytes: 256 * 1024,
            mask_cache_caps: Caps::EXTERNAL,
            keyboard: KeyboardMode::Auto,
            plugins: Vec::new(),
            nvs_partition: None,
            nvs_namespace: "devkit_ui",
        }
    }
}

enum Question {
    Stats,
    Tree,
    TapPoint(String),
    Invoke(String),
}

struct Exchange {
    question: Question,
    answer: Mutex<core::result::Result<String, String>>,
    done: Semaphore,
}

struct StripSwap {
    strips: Mutex<Option<core::result::Result<Strips, Strips>>>,
    lanes: usize,
    done: Semaphore,
}

/// A sample of a touch panel, in the coordinates of its chip.
struct Fingers {
    device: DeviceId,
    contacts: [Contact; MAX_CONTACTS],
    count: usize,
    sampled_ms: u32,
}

enum Event {
    Wake,
    SetRotation(Rotation),
    SetColorMode(ColorMode),
    Input(TextInput),
    KeyboardConnected(bool),
    SetKeyboardMode(KeyboardMode),
    SetStrips(Arc<StripSwap>),
    Touch(Fingers),
    /// A finger on the logical picture, or none.
    Press(Option<(i16, i16)>, u32),
    Post(u32, Erased),
    Ask(Arc<Exchange>),
}

/// Filled by `App::new`; handles can exist before that, for a first screen.
pub(crate) type Link = Arc<OnceLock<Arc<Shared>>>;

pub(crate) struct Shared {
    events: Sender<Event>,
    pending: AtomicU32,
    dropped: AtomicU32,
    busy: AtomicBool,
}

impl Shared {
    fn send(&self, event: Event) -> bool {
        self.pending.fetch_add(1, Ordering::AcqRel);
        if self.events.try_send(event).is_err() {
            self.pending.fetch_sub(1, Ordering::AcqRel);
            return false;
        }
        true
    }

    fn touched(&self, report: &Report<'_>) {
        let Change::Contacts(touching) = report.change else { return };
        let count = touching.len().min(MAX_CONTACTS);
        let mut contacts = [Contact::default(); MAX_CONTACTS];
        contacts[..count].copy_from_slice(&touching[..count]);
        let fingers = Fingers { device: report.device, contacts, count, sampled_ms: millis(report.time) };
        if !self.send(Event::Touch(fingers)) {
            let dropped = self.dropped.fetch_add(1, Ordering::Relaxed);
            if dropped.is_multiple_of(DROP_LOG_EVERY) {
                devkit::error!("ui: input queue full, {} samples dropped", dropped + 1);
            }
        }
    }
}

fn millis(time: Instant) -> u32 {
    time.since_boot().as_millis() as u32
}

/// The pixel of an axis `length` long that the chip's `at` is on.
fn along(axis: &MappingAxis, contact: &Contact, length: u16) -> i16 {
    let at = match axis.from {
        ChipAxis::X => contact.x,
        ChipAxis::Y => contact.y,
    };
    let (from, to) = (i32::from(axis.edges.0), i32::from(axis.edges.1));
    // Of the middle of the chip's coordinate.
    let twice = (2 * (i32::from(at) - from) + 1) * (to - from).signum();
    (twice * i32::from(length)).div_euclid(2 * (to - from).abs()).clamp(0, i32::from(length) - 1) as i16
}

/// Where a finger is on a picture turned by `rotation`, whose panel is `width`
/// by `height`.
pub(crate) fn locate(
    (x, y): (&MappingAxis, &MappingAxis),
    contact: &Contact,
    (width, height): (u16, u16),
    rotation: Rotation,
) -> (i16, i16) {
    let (x, y) = (along(x, contact, width), along(y, contact, height));
    let (w, h) = (width as i16, height as i16);
    match rotation {
        Rotation::R0 => (x, y),
        Rotation::R90 => (h - 1 - y, x),
        Rotation::R180 => (w - 1 - x, h - 1 - y),
        Rotation::R270 => (y, w - 1 - x),
    }
}

pub(crate) fn post(link: &Link, id: u32, msg: Erased) -> bool {
    link.get().is_some_and(|shared| shared.send(Event::Post(id, msg)))
}

/// Ends the UI thread's wait. From any thread or interrupt.
pub(crate) fn wake(link: &Link) {
    if let Some(shared) = link.get() {
        shared.send(Event::Wake);
    }
}

/// Posts messages to a component from any thread.
pub struct Handle<M> {
    link: Link,
    id: u32,
    _msg: PhantomData<fn(M)>,
}

impl<M> Clone for Handle<M> {
    fn clone(&self) -> Self {
        Self { link: self.link.clone(), id: self.id, _msg: PhantomData }
    }
}

impl<M> Handle<M> {
    pub(crate) fn new(link: Link, id: u32) -> Self {
        Self { link, id, _msg: PhantomData }
    }

    pub(crate) fn id(&self) -> u32 {
        self.id
    }
}

impl<M: Copy> Handle<M> {
    /// `false` when the queue is full, or before `App::new` has returned. A
    /// message for a component that has gone is dropped.
    pub fn post(&self, msg: M) -> bool {
        post(&self.link, self.id, Erased::new(msg))
    }

    /// Draws in `strips` with `lanes` lanes from the next frame on, and returns
    /// the memory used so far. Blocks for the running frame, so it cannot be
    /// called from the UI thread; on `Err` the strips come back.
    pub fn set_strips(&self, strips: Strips, lanes: usize) -> core::result::Result<Strips, Strips> {
        let Some(shared) = self.link.get() else { return Err(strips) };
        let swap = Arc::new(StripSwap { strips: Mutex::new(Some(Ok(strips))), lanes, done: Semaphore::new(0, 1) });
        while !shared.send(Event::SetStrips(swap.clone())) {
            thread::sleep(FRAME);
        }
        swap.done.take();
        swap.strips.lock().take().expect("answered")
    }
}

/// Feeds text input from another thread, as a physical keyboard does.
#[derive(Clone)]
pub struct Input {
    shared: Arc<Shared>,
}

impl Input {
    /// To the focused input. `false` when the queue is full.
    pub fn send(&self, input: TextInput) -> bool {
        self.shared.send(Event::Input(input))
    }

    /// With `KeyboardMode::Auto` the on-screen keyboard steps aside while a
    /// physical one is connected.
    pub fn set_keyboard_connected(&self, connected: bool) -> bool {
        self.shared.send(Event::KeyboardConnected(connected))
    }

    /// Turns the UI, as far as the screen in front allows; it comes back when
    /// another screen does.
    pub fn set_rotation(&self, rotation: Rotation) -> bool {
        self.shared.send(Event::SetRotation(rotation))
    }

    /// A theme without dark colors stays light.
    pub fn set_color_mode(&self, mode: ColorMode) -> bool {
        self.shared.send(Event::SetColorMode(mode))
    }

    pub fn set_keyboard_mode(&self, mode: KeyboardMode) -> bool {
        self.shared.send(Event::SetKeyboardMode(mode))
    }
}

/// Inspects and drives the UI from another thread, for test harnesses.
#[derive(Clone)]
pub struct Probe {
    pub(crate) shared: Arc<Shared>,
}

impl Probe {
    fn ask(&self, question: Question) -> core::result::Result<String, String> {
        let exchange = Arc::new(Exchange {
            question,
            answer: Mutex::new(Err("no answer".to_string())),
            done: Semaphore::new(0, 1),
        });
        if !self.shared.send(Event::Ask(exchange.clone())) {
            return Err("queue full".to_string());
        }
        exchange.done.take();
        exchange.answer.lock().clone()
    }

    pub fn idle(&self) -> bool {
        self.shared.pending.load(Ordering::Acquire) == 0 && !self.shared.busy.load(Ordering::Acquire)
    }

    /// `id role x y w h "text"`, entries separated by `; `.
    pub fn tree(&self) -> core::result::Result<String, String> {
        self.ask(Question::Tree)
    }

    /// Slowest and last times of the frame stages, in microseconds, and the
    /// node count.
    pub fn stats(&self) -> core::result::Result<String, String> {
        self.ask(Question::Stats)
    }

    /// Presses and releases the node as a finger does.
    pub fn tap(&self, id: &str) -> core::result::Result<(), String> {
        let answer = self.ask(Question::TapPoint(id.to_string()))?;
        let (x, y) = answer.split_once(' ').ok_or("bad point")?;
        let x: i16 = x.parse().map_err(|_| "bad point")?;
        let y: i16 = y.parse().map_err(|_| "bad point")?;
        for at in [Some((x, y)), None] {
            if !self.shared.send(Event::Press(at, millis(Instant::now()))) {
                return Err("queue full".to_string());
            }
            if at.is_some() {
                thread::sleep(TAP_HOLD);
            }
        }
        Ok(())
    }

    /// Fires the node's handler directly.
    pub fn invoke(&self, id: &str) -> core::result::Result<(), String> {
        self.ask(Question::Invoke(id.to_string())).map(|_| ())
    }
}

#[derive(Default)]
struct Timing {
    frames: u32,
    update: (u32, u32),
    paint: (u32, u32),
    render: (u32, u32),
    /// Of the last frame.
    stages: Stats,
}

impl Timing {
    fn describe(&self, nodes: usize) -> String {
        let (update, paint, render) = (self.update, self.paint, self.render);
        let Stats { prepare_us, draw_us, flip_us, raster_us, stall_us, strips, glyphs_decoded, .. } = self.stages;
        alloc::format!(
            "frames={} nodes={nodes} update={}/{} paint={}/{} render={}/{} prepare={prepare_us} draw={draw_us} flip={flip_us} \
             raster={raster_us} stall={stall_us} strips={strips} decoded={glyphs_decoded}",
            self.frames, update.0, update.1, paint.0, paint.1, render.0, render.1
        )
    }
}

fn note(stage: &mut (u32, u32), from: Instant) -> Instant {
    let now = Instant::now();
    let micros = now.duration_since(from).as_micros() as u32;
    *stage = (micros, stage.1.max(micros));
    now
}

pub struct AppState<C: Screen> {
    display: Display,
    shared: Arc<Shared>,
    receiver: Receiver<Event>,
    _touch: Subscription,
    /// Of the touch panels that were touched.
    mappings: Vec<(DeviceId, Mapping)>,
    tree: Tree,
    presenter: Presenter,
    copies: Copies<BANDS>,
    glyphs: GlyphCache<Caps>,
    masks: MaskCache<Caps>,
    data_caps: Caps,
    timing: Timing,
    surface: Option<ExternalSurface>,
    hole: Option<Rect>,
    overlay: Option<Rect>,
    /// The picture of a node sliding over the surface: the node, where it
    /// shows unmoved, and the area the picture covers there.
    slide: Option<(NodeIndex, Rect, Rect, Arc<Picture>)>,
    exclusive: bool,
    waiting: Option<Instant>,
    switching: Option<Instant>,
    requested: Rotation,
    rotation: Rotation,
    rotated: bool,
    plugins: Vec<Box<dyn Plugin>>,
    context: PluginContext,
    _root: PhantomData<fn(C)>,
}

/// Runs a component tree on the display.
pub struct App<C: Screen>(Box<AppState<C>>);

impl<C: Screen> Deref for App<C> {
    type Target = AppState<C>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<C: Screen> DerefMut for App<C> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<C: Screen> App<C> {
    /// Fails with `Graphics(Unsupported)` where there is no 2D accelerator.
    /// Nothing is shown until `run`. The touch panels on the display control
    /// it, also those that are found later.
    pub async fn new(display: Display, root: C, config: AppConfig) -> Result<Self> {
        Ok(Self(Box::pin(AppState::new(display, root, config)).await?))
    }

    /// Never returns. The thread is the UI's: other futures on it wait while
    /// the UI updates.
    pub async fn run(mut self) -> ! {
        let store = self.0.context.store.clone();
        join!(self.0.run(), store.save());
        unreachable!("the UI's loop has no end")
    }
}

impl<C: Screen> AppState<C> {
    async fn new(display: Display, root: C, mut config: AppConfig) -> Result<Box<Self>> {
        let store = Store::open(config.nvs_partition, config.nvs_namespace).await;
        let mut init = PluginInit { store: &store, rotation: config.presenter.rotation, color_mode: ColorMode::Light };
        for plugin in &mut config.plugins {
            plugin.init(&mut init);
        }
        let (rotation, color_mode) = (init.rotation, init.color_mode);
        config.presenter.rotation = rotation;
        let data_caps = config.presenter.data_caps;
        let presenter = Presenter::new(display.clone(), config.presenter).await?;
        let (events, receiver) = channel(QUEUE_DEPTH);
        let shared = Arc::new(Shared { events, pending: AtomicU32::new(0), dropped: AtomicU32::new(0), busy: AtomicBool::new(true) });
        let touch = {
            let (id, shared) = (display.id(), shared.clone());
            input::Input::subscribe(
                move |info| info.surface.and_then(|surface| surface.display).is_some_and(|m| m.display == id),
                move |report| shared.touched(report),
            )
        };
        let area = presenter.area();
        let context = PluginContext { store, input: Input { shared: shared.clone() }, display: display.clone() };
        let mut app = Box::new(Self {
            shared,
            receiver,
            _touch: touch,
            mappings: Vec::new(),
            tree: {
                let mut tree = Tree::new(root, area, data_caps, config.theme);
                tree.add_keyboard(config.keyboard);
                tree.color_mode = color_mode;
                tree.set_pixel_format(presenter.format());
                tree.set_ppi(display.info().ppi);
                tree
            },
            display,
            presenter,
            copies: Copies::new(),
            glyphs: GlyphCache::new_in(config.glyph_cache_bytes, config.glyph_cache_caps),
            masks: MaskCache::new_in(config.mask_cache_bytes, config.mask_cache_caps),
            data_caps,
            timing: Timing::default(),
            surface: None,
            hole: None,
            overlay: None,
            slide: None,
            exclusive: false,
            waiting: None,
            switching: None,
            requested: rotation,
            rotation,
            rotated: false,
            plugins: config.plugins,
            context,
            _root: PhantomData,
        });
        let _ = app.tree.link.set(app.shared.clone());
        #[cfg(devkit_console_format = "packet")]
        crate::settle::add_command(&app.shared);
        for plugin in &mut app.plugins {
            plugin.start(&app.context);
        }
        Ok(app)
    }

    fn notify(&mut self, event: UiEvent) {
        for plugin in &mut self.plugins {
            plugin.on_event(event, &self.context);
        }
    }

    /// Adds a component along the top above the screens that stays across
    /// navigation. How tall it comes out is the top inset of the screens.
    pub fn chrome<B: Component>(&mut self, component: B) -> Handle<B::Msg> {
        let slot = self.tree.add_chrome(component);
        Handle::new(self.tree.link.clone(), self.tree.host_id(slot))
    }

    /// As `Handle::set_strips`, before `run`.
    pub fn set_strips(&mut self, strips: Strips, lanes: usize) -> core::result::Result<Strips, Strips> {
        self.presenter.set_strips(strips, lanes)
    }

    pub fn handle(&self) -> Handle<C::Msg> {
        Handle::new(self.tree.link.clone(), self.tree.root_id)
    }

    pub fn input(&self) -> Input {
        Input { shared: self.shared.clone() }
    }

    pub fn probe(&self) -> Probe {
        Probe { shared: self.shared.clone() }
    }

    fn handle_event(&mut self, event: Event) {
        match event {
            Event::Wake => {}
            Event::SetRotation(rotation) => self.requested = rotation,
            Event::SetColorMode(mode) => {
                if mode != self.tree.color_mode {
                    self.tree.set_color_mode(mode);
                    self.presenter.invalidate_all();
                    self.notify(UiEvent::ColorMode(mode));
                }
            }
            Event::Input(input) => self.tree.input(input),
            Event::KeyboardConnected(connected) => self.tree.set_keyboard_connected(connected),
            Event::SetKeyboardMode(mode) => self.tree.set_keyboard_mode(mode),
            Event::SetStrips(swap) => {
                let mut slot = swap.strips.lock();
                if let Some(Ok(strips)) = slot.take() {
                    *slot = Some(self.presenter.set_strips(strips, swap.lanes));
                }
                drop(slot);
                swap.done.give();
            }
            Event::Touch(fingers) => self.touch(&fingers),
            Event::Press(Some(at), sampled_ms) => self.tree.touch(&[(0, at)], sampled_ms),
            Event::Press(None, sampled_ms) => self.tree.touch(&[], sampled_ms),
            Event::Post(id, msg) => self.tree.post(id, msg),
            Event::Ask(exchange) => {
                self.tree.update();
                let answer = match &exchange.question {
                    Question::Stats => Ok(self.timing.describe(self.tree.nodes.len())),
                    Question::Tree => Ok(self.tree.describe()),
                    Question::TapPoint(id) => self.tree.tap_point(id).map(|(x, y)| alloc::format!("{x} {y}")),
                    Question::Invoke(id) => self.tree.invoke(id).map(|()| String::new()),
                };
                *exchange.answer.lock() = answer;
                exchange.done.give();
            }
        }
        self.shared.pending.fetch_sub(1, Ordering::AcqRel);
    }

    fn touch(&mut self, fingers: &Fingers) {
        let known = self.mappings.iter().find(|(id, _)| *id == fingers.device).map(|(_, mapping)| *mapping);
        let mapping = known.or_else(|| {
            let mapping = input::Input::find(|_| true).find(|i| i.id() == fingers.device)?.info().surface?.display?;
            self.mappings.push((fingers.device, mapping));
            Some(mapping)
        });
        let Some(mapping) = mapping else { return };
        let size = self.display.info().size;
        let mut points = [(0, (0, 0)); MAX_CONTACTS];
        for (point, contact) in points.iter_mut().zip(&fingers.contacts[..fingers.count]) {
            *point = (contact.id, locate((&mapping.x, &mapping.y), contact, (size.width, size.height), self.rotation));
        }
        self.tree.touch(&points[..fingers.count], fingers.sampled_ms);
    }

    fn drain(&mut self) {
        while let Some(event) = self.receiver.try_recv() {
            self.handle_event(event);
        }
    }

    async fn apply_render_mode(&mut self) {
        let Some((slot, request)) = self.tree.render_request.take() else { return };
        if !self.presenter.changes_display(request.format, request.frame_buffers) {
            let given_up = match self.presenter.set_strips(request.strips, request.lanes) {
                Ok(old) => old,
                Err(same) => same,
            };
            self.tree.render_done(slot, request.reply, given_up);
            return;
        }
        if !self.presenter.fits_display(request.format, &request.strips, request.lanes) {
            self.tree.render_done(slot, request.reply, request.strips);
            return;
        }
        if self.tree.transiting() {
            self.tree.render_request = Some((slot, request));
            return;
        }
        if let Some(surface) = &self.surface {
            surface.detach();
            if surface.writing() {
                let since = *self.switching.get_or_insert_with(Instant::now);
                if since.elapsed() < SURFACE_WAIT {
                    self.tree.render_request = Some((slot, request));
                    return;
                }
                devkit::error!("ui: render mode: a surface kept writing its frame");
                self.switching = None;
                self.release_surface().await;
                self.tree.render_done(slot, request.reply, request.strips);
                return;
            }
        }
        self.switching = None;
        self.release_surface().await;
        self.exclusive = false;
        let given_up = match self.presenter.set_display(request.format, request.frame_buffers, request.strips, request.lanes).await {
            Ok(old) => old,
            Err(same) => same,
        };
        self.tree.set_pixel_format(self.presenter.format());
        self.tree.render_done(slot, request.reply, given_up);
    }

    /// Whether UI over a surface is laid on before the frame shows, rather
    /// than written over it after.
    fn composites(&self) -> bool {
        self.presenter.frames().count() >= 2
    }

    async fn release_surface(&mut self) {
        if let Some(old) = self.surface.take() {
            old.detach();
            self.presenter.set_external(None, false, None).await;
            (self.hole, self.overlay, self.slide) = (None, None, None);
        }
    }

    fn follow_rotation(&mut self) {
        if self.tree.transiting() {
            return;
        }
        let size = self.display.info().size;
        let panel = (size.width as i16, size.height as i16);
        let next = self.tree.screen_style.rotations.pick(self.requested, self.rotation, panel);
        if next == self.rotation {
            return;
        }
        self.presenter.set_rotation(next);
        self.rotation = next;
        self.tree.set_area(self.presenter.area());
        self.rotated = true;
        (self.overlay, self.slide) = (None, None);
        self.notify(UiEvent::Rotated(next));
        if let Some(surface) = &self.surface {
            surface.set_rotation(next);
            surface.set_overlay(None);
        }
        self.tree.update();
    }

    async fn attach_surface(&mut self) -> Option<(ExternalSurface, Option<Rect>)> {
        let shown = self.tree.external(self.presenter.grid()).map(|(surface, hole)| (surface.clone(), hole));
        let attached = self.surface.as_ref();
        if attached.is_none_or(|a| shown.as_ref().is_none_or(|s| !s.0.same(a))) {
            self.release_surface().await;
            if let Some((surface, _)) = &shown {
                let shared = self.shared.clone();
                let wake = Arc::new(move || {
                    shared.send(Event::Wake);
                });
                surface.attach(self.presenter.frames().clone(), self.rotation, wake);
                self.surface = shown.as_ref().map(|s| s.0.clone());
            }
        }
        shown
    }

    /// `true` when the frame must wait: a surface still writing where the UI
    /// would draw next would paint over it.
    fn move_hole(&mut self, surface: &ExternalSurface, hole: Option<Rect>) -> bool {
        if hole == self.hole {
            self.waiting = None;
            return false;
        }
        surface.set_rect(hole);
        let old = self.hole.unwrap_or_default();
        let vacated = hole.is_none_or(|new| old.subtract(&new).next().is_some()) && !old.is_empty();
        if vacated && surface.writing_outdated() {
            let since = *self.waiting.get_or_insert_with(Instant::now);
            if since.elapsed() < HOLE_WAIT {
                return true;
            }
            devkit::error!("ui: a surface kept writing where its rectangle was");
        }
        self.waiting = None;
        if let Some(new) = hole {
            new.subtract(&old).for_each(|exposed| surface.request_refresh(exposed));
        }
        self.hole = hole;
        false
    }

    async fn frame(&mut self) {
        let start = Instant::now();
        self.tree.update();
        self.follow_rotation();
        self.apply_render_mode().await;
        if self.tree.capture_pending() {
            self.tree.capture_presences(&mut self.masks, &mut self.glyphs);
        }
        if self.tree.zoom_pending() {
            let shown = self.presenter.frames().shown().await;
            let shown = shown.as_ref().map(|(_, view)| Shown { view, rotation: self.rotation });
            self.tree.capture_zooms(&mut self.masks, &mut self.glyphs, Some(&mut self.copies), shown);
        }
        let mut update = (0, 0);
        let updated = note(&mut update, start);
        let mut damage = self.tree.take_damage();
        let shown = self.attach_surface().await;
        if let Some((surface, _)) = &shown {
            let overwritten = surface.take_overwritten();
            if !overwritten.is_empty() {
                damage.push(overwritten);
            }
        }
        let mut waited = self.waiting.is_some();
        if let Some((surface, hole)) = &shown {
            if surface.policy() == Policy::Exclusive {
                let whole = Some(self.presenter.area());
                self.presenter.set_external(whole, true, None).await;
                surface.set_rect(whole);
                self.hole = whole;
                if !core::mem::replace(&mut self.exclusive, true) || core::mem::take(&mut self.rotated) {
                    surface.request_refresh(self.presenter.area());
                }
                for rect in damage {
                    self.presenter.invalidate(rect);
                }
                return;
            }
            if core::mem::take(&mut self.exclusive) {
                self.presenter.invalidate_all();
                waited = true;
            }
            if self.move_hole(surface, *hole) {
                for rect in damage {
                    self.presenter.invalidate(rect);
                }
                return;
            }
            if let (true, Some(hole)) = (core::mem::take(&mut self.rotated), hole) {
                surface.request_refresh(*hole);
            }
        }
        if damage.is_empty() && !self.presenter.is_fresh() && !waited && !self.presenter.is_behind().await {
            return;
        }
        self.timing.frames += 1;
        self.timing.update = (update.0, self.timing.update.1.max(update.0));
        if self.presenter.is_fresh() {
            self.presenter.invalidate_all();
        }
        for rect in &damage {
            self.presenter.invalidate(*rect);
        }
        let was_showing = self.presenter.frames().is_showing();
        let mut list = DisplayList::new_in(self.data_caps);
        let regions = match self.presenter.regions().await {
            Ok(regions) => regions,
            Err(err) => {
                devkit::error!("ui: no framebuffer: {err:?}");
                return;
            }
        };
        self.tree.paint(regions, &mut list);
        let mut overlap = None;
        if let Some((surface, hole)) = &shown {
            let grid = self.presenter.grid();
            overlap = hole.and_then(|h| devkit_gfx::overlap(list.ops(), self.tree.external_split.get(), &h).map(|o| grid.around(o).intersect(&h)));
            let composite = (surface.policy() == Policy::Stamp || overlap.is_some()) && self.composites();
            let over = overlap.filter(|_| !self.composites());
            surface.set_composite(composite);
            surface.set_over(over);
            if self.presenter.set_external(*hole, composite, over).await {
                list.clear();
                if let Ok(regions) = self.presenter.regions().await {
                    self.tree.paint(regions, &mut list);
                }
            }
            if composite && let Some(hole) = hole {
                surface.request_refresh(*hole);
            }
        }
        let painted = note(&mut self.timing.paint, updated);
        match self.presenter.render(&list, &mut self.glyphs, &mut self.masks).await {
            Ok(stats) => {
                if stats.missing > 0 {
                    devkit::error!("ui: {} glyphs or masks did not fit their cache", stats.missing);
                }
                self.timing.stages = stats;
            }
            Err(err) => devkit::error!("ui: render: {err:?}"),
        }
        note(&mut self.timing.render, painted);
        if let Some((surface, hole)) = &shown {
            // A surface has nothing to write in place before the first frame.
            if !was_showing && let Some(hole) = hole {
                surface.request_refresh(*hole);
            }
            if !self.composites() {
                if overlap != self.overlay {
                    if let Some(left) = self.overlay {
                        surface.request_refresh(left);
                    }
                    self.overlay = overlap;
                }
                return;
            }
            let grid = self.presenter.grid();
            let slide = hole.and_then(|h| self.tree.sliding_over(h).map(|s| (h, s))).filter(|&(h, (_, home, (dx, dy)))| {
                overlap.is_none_or(|o| grid.around(home.offset(dx, dy)).intersect(&h).contains(&o))
            });
            if let Some((hole, (id, home, offset))) = slide {
                drop(list);
                self.lay_slide(surface, hole, id, home, offset).await;
                return;
            }
            self.slide = None;
            let changed = overlap != self.overlay || overlap.is_some_and(|o| damage.iter().any(|d| d.intersects(&o)));
            if changed {
                match overlap {
                    Some(rect) => {
                        let (first, format) = (self.tree.external_split.get(), self.presenter.format());
                        match render_overlay(&list, first, rect, &mut self.glyphs, &mut self.masks, self.rotation, format).await {
                            Ok(picture) => surface.set_overlay(Some(Arc::new(Overlay { picture: Arc::new(picture), rect }))),
                            Err(err) => devkit::error!("ui: overlay: {err:?}"),
                        }
                    }
                    None => surface.set_overlay(None),
                }
                if let Some(area) = overlap.or(self.overlay) {
                    surface.request_refresh(area);
                }
                self.overlay = overlap;
            }
        }
    }

    /// Moves the picture of a node sliding over the surface, drawn once where
    /// it shows unmoved; what changes inside it meanwhile shows when it stops.
    async fn lay_slide(&mut self, surface: &ExternalSurface, hole: Rect, id: NodeIndex, home: Rect, (dx, dy): (i16, i16)) {
        let reuse = self.slide.as_ref().filter(|s| s.0 == id && s.1 == home).map(|s| (s.2, s.3.clone()));
        let (area, picture) = match reuse {
            Some(found) => found,
            None => {
                let mut list = DisplayList::new_in(self.data_caps);
                let area = self.tree.paint_alone(id, home, &mut list);
                let format = self.presenter.format();
                let picture = match render_overlay(&list, 0, area, &mut self.glyphs, &mut self.masks, self.rotation, format).await {
                    Ok(picture) => Arc::new(picture),
                    Err(err) => {
                        devkit::error!("ui: overlay: {err:?}");
                        return;
                    }
                };
                self.slide = Some((id, home, area, picture.clone()));
                (area, picture)
            }
        };
        let rect = area.offset(dx, dy);
        let visible = Some(rect.intersect(&hole)).filter(|r| !r.is_empty());
        if visible == self.overlay {
            return;
        }
        surface.set_overlay(Some(Arc::new(Overlay { picture, rect })));
        for area in [visible, self.overlay].into_iter().flatten() {
            surface.request_refresh(area);
        }
        self.overlay = visible;
    }

    async fn run(&mut self) {
        let mut last = Instant::now();
        loop {
            let timer = self.tree.run_tasks();
            self.frame().await;
            self.shared.busy.store(!self.tree.idle(), Ordering::Release);
            // While animating, waiting for a framebuffer paces the frames.
            let wait = if self.tree.has_queued() {
                Duration::ZERO
            } else if self.tree.timed() || self.waiting.is_some() || self.switching.is_some() {
                REPEAT_WAIT
            } else if self.tree.has_caret() {
                CARET_WAIT
            } else {
                IDLE_WAIT
            };
            let wait = timer.map_or(wait, |at| wait.min(at.duration_since(Instant::now())));
            if !self.tree.animating()
                && let Ok(Some(event)) = timeout(wait, self.receiver.recv_async()).await
            {
                self.shared.busy.store(true, Ordering::Release);
                self.handle_event(event);
            }
            if let Err(err) = self.presenter.acquire().await {
                devkit::error!("ui: no framebuffer: {err:?}");
            }
            self.drain();
            // The rest of a millisecond stays in `last`: frames shorter than one
            // would otherwise never add up, and what moves by itself would stop.
            let elapsed = last.elapsed().as_millis() as u32;
            self.tree.tick(elapsed);
            last += Duration::from_millis(u64::from(elapsed));
        }
    }
}
