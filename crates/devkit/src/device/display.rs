/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Displays that show layers of pixels from buffers in memory.
 */

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::alloc::{Allocator, Layout as MemoryLayout};
use core::any::Any;
use core::future::{Future, poll_fn};
use core::pin::Pin;
use core::ptr::NonNull;
use core::task::Poll;

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass, Error, Mount, Result};
use crate::cache;
use crate::heap::Caps;
use crate::sync::{Mutex, MutexGuard};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Size {
    pub width: u16,
    pub height: u16,
}

impl Size {
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}

impl Point {
    pub const fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Rect {
    pub origin: Point,
    pub size: Size,
}

impl Rect {
    pub const fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Self { origin: Point::new(x, y), size: Size::new(width, height) }
    }

    fn clip(self, size: Size) -> Self {
        let x = self.origin.x.min(size.width);
        let y = self.origin.y.min(size.height);
        let width = self.size.width.min(size.width - x);
        let height = self.size.height.min(size.height - y);
        Self::new(x, y, width, height)
    }
}

/// Byte formats are named in memory order, word formats by the bits of a
/// native-endian word.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Format {
    Rgb565,
    Rgb888,
    Bgr888,
    /// Not premultiplied.
    Argb8888,
    Yuyv,
    Uyvy,
}

impl Format {
    pub const fn bits(self) -> usize {
        match self {
            Self::Rgb565 | Self::Yuyv | Self::Uyvy => 16,
            Self::Rgb888 | Self::Bgr888 => 24,
            Self::Argb8888 => 32,
        }
    }

    pub const fn row_bytes(self, width: u16) -> usize {
        (width as usize * self.bits()).div_ceil(8)
    }

    pub const fn is_yuv(self) -> bool {
        matches!(self, Self::Yuyv | Self::Uyvy)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct Formats(u32);

impl Formats {
    pub const fn of(formats: &[Format]) -> Self {
        let mut bits = 0;
        let mut i = 0;
        while i < formats.len() {
            bits |= 1 << formats[i] as u32;
            i += 1;
        }
        Self(bits)
    }

    pub const fn contains(self, format: Format) -> bool {
        self.0 & 1 << format as u32 != 0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LayerInfo {
    pub formats: Formats,
    /// Whether it may be smaller than the screen, anywhere on it.
    pub placement: bool,
    /// Whether it may let those below show through.
    pub alpha: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Info {
    pub size: Size,
    pub ppi: u16,
    /// From the bottom one up. There is at least one.
    pub layers: Vec<LayerInfo>,
    /// Where the right (X) and the bottom (Y) of the picture before it is
    /// turned, and the way into the screen (Z), point. `None` if that is not
    /// known, as of a screen that is not part of the board.
    pub mount: Option<Mount>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LayerConfig {
    pub position: Point,
    /// 255 is opaque.
    pub alpha: u8,
}

impl Default for LayerConfig {
    fn default() -> Self {
        Self { position: Point::default(), alpha: 255 }
    }
}

/// What a buffer of a layer has to be.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Layout {
    pub format: Format,
    pub size: Size,
    /// Bytes from the start of a row to that of the next.
    pub pitch: usize,
    pub len: usize,
    pub align: usize,
    pub caps: Caps,
}

impl Layout {
    /// From memory that also has `caps`, such as `Caps::INTERNAL`.
    pub fn allocate(&self, caps: Caps) -> Result<Buffer> {
        let caps = self.caps | caps | Caps::CACHE_ALIGNED;
        let layout = MemoryLayout::from_size_align(self.len, self.align).map_err(|_| Error::InvalidArgument)?;
        let ptr = caps.allocate(layout).map_err(|_| Error::NoMemory)?;
        let memory = Arc::new(Memory { ptr: ptr.cast(), layout, caps });
        Ok(Buffer { view: View { memory, layout: *self } })
    }
}

struct Memory {
    ptr: NonNull<u8>,
    layout: MemoryLayout,
    caps: Caps,
}

unsafe impl Send for Memory {}
unsafe impl Sync for Memory {}

impl Drop for Memory {
    fn drop(&mut self) {
        unsafe { self.caps.deallocate(self.ptr, self.layout) };
    }
}

/// Pixels of a layer, which the display reads past the CPU's caches: what is
/// drawn has to be written back. It shares no cache line with other memory.
pub struct Buffer {
    view: View,
}

impl Buffer {
    pub fn layout(&self) -> &Layout {
        self.view.layout()
    }

    pub fn pixels(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.view.as_ptr().as_ptr(), self.layout().len) }
    }

    pub fn pixels_mut(&mut self) -> &mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.view.as_ptr().as_ptr(), self.layout().len) }
    }

    /// For several to draw in it at a time.
    pub fn view(&self) -> View {
        self.view.clone()
    }

    /// The same memory for `layout`, with undefined pixels. `InvalidArgument`,
    /// and the buffer is freed, if the memory is not what `layout` needs.
    pub fn relayout(self, layout: Layout) -> Result<Self> {
        let Memory { ptr, layout: have, caps } = &*self.view.memory;
        if layout.len > have.size() || !ptr.as_ptr().addr().is_multiple_of(layout.align) || !caps.contains(layout.caps) {
            return Err(Error::InvalidArgument);
        }
        Ok(Self { view: View { memory: self.view.memory, layout } })
    }

    /// For the display to show what the CPU drew in `rect`.
    pub fn writeback(&self, rect: Rect) {
        self.view.writeback(rect);
    }

    pub fn writeback_all(&self) {
        self.view.writeback_all();
    }

    /// For the CPU to read what hardware drew in `rect`. What the CPU wrote
    /// to the rows of `rect` and did not write back may be lost.
    pub fn invalidate(&mut self, rect: Rect) {
        unsafe { self.view.invalidate(rect) };
    }

    pub fn invalidate_all(&mut self) {
        unsafe { self.view.invalidate_all() };
    }

    fn scanout(&self) -> Scanout {
        let Layout { format, size, pitch, .. } = *self.layout();
        Scanout { address: self.view.address(), format, size, pitch }
    }
}

/// The memory of a buffer, also while the display shows it, which stays
/// allocated as long as there is a view.
///
/// Those that access it at a time have to stay out of each other's cache
/// lines, if one of them writes. That includes who has the `Buffer` and uses
/// its pixels.
#[derive(Clone)]
pub struct View {
    memory: Arc<Memory>,
    layout: Layout,
}

impl View {
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn as_ptr(&self) -> NonNull<u8> {
        self.memory.ptr
    }

    /// As `Buffer::writeback`.
    pub fn writeback(&self, rect: Rect) {
        self.spans(rect, cache::writeback);
    }

    pub fn writeback_all(&self) {
        cache::writeback(self.as_ptr().as_ptr(), self.layout.len);
    }

    /// As `Buffer::invalidate`.
    ///
    /// # Safety
    /// Nothing else may be writing to the rows of `rect` with the CPU.
    pub unsafe fn invalidate(&self, rect: Rect) {
        self.spans(rect, |start, len| unsafe { cache::invalidate(start, len) });
    }

    /// # Safety
    /// As for `invalidate`, in all rows.
    pub unsafe fn invalidate_all(&self) {
        unsafe { cache::invalidate(self.as_ptr().as_ptr(), self.layout.len) };
    }

    fn address(&self) -> usize {
        self.as_ptr().as_ptr().addr()
    }

    fn spans(&self, rect: Rect, mut f: impl FnMut(*const u8, usize)) {
        let Layout { format, size, pitch, .. } = self.layout;
        let rect = rect.clip(size);
        if rect.size.width == 0 || rect.size.height == 0 {
            return;
        }
        let row = format.row_bytes(rect.size.width);
        let first = usize::from(rect.origin.y) * pitch + format.row_bytes(rect.origin.x);
        let start = self.as_ptr().as_ptr().wrapping_add(first);
        if rect.size.width == size.width {
            f(start, (usize::from(rect.size.height) - 1) * pitch + row);
        } else {
            for y in 0..usize::from(rect.size.height) {
                f(start.wrapping_add(y * pitch), row);
            }
        }
    }
}

/// A buffer, as drivers get it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Scanout {
    pub address: usize,
    pub format: Format,
    pub size: Size,
    pub pitch: usize,
}

/// How bright a display is, from 0, off, to 100, the brightest, by how
/// bright it looks.
pub trait Brightness: Send + Sync + 'static {
    fn set(&self, level: u8) -> impl Future<Output = Result<()>> + Send;
}

/// Handles check what they pass against `info` and `layout`, and call one at a
/// time, except for `scanning` and `wait_frame`, which they call at any time.
pub trait Driver: Send + Sync + 'static {
    fn info(&self) -> &Info;

    fn layout(&self, layer: usize, format: Format, size: Size) -> Result<Layout>;

    /// Shows the layers. Layer 0 has a buffer.
    fn start(&self) -> impl Future<Output = Result<()>> + Send;

    fn stop(&self) -> impl Future<Output = Result<()>> + Send;

    /// Shows `scanout` in `layer`, from a frame that starts after this on, or
    /// from `start` while stopped. The display must not read it after an error.
    fn configure(&self, layer: usize, config: &LayerConfig, scanout: &Scanout) -> impl Future<Output = Result<()>> + Send;

    /// As `configure`, for a buffer of the format and size of the last one.
    fn present(&self, layer: usize, scanout: &Scanout) -> impl Future<Output = Result<()>> + Send;

    /// The address of the buffer that `layer` reads, and only that; `None`
    /// while it reads none.
    fn scanning(&self, layer: usize) -> Option<usize>;

    /// Returns once a frame has started after the first poll, which shows what
    /// was configured and presented before, and no longer reads what it
    /// replaced. Several may wait at a time. Fails if the display stops.
    fn wait_frame(&self) -> impl Future<Output = Result<()>> + Send;

    /// `level` is at most 100.
    fn set_brightness(&self, level: u8) -> impl Future<Output = Result<()>> + Send {
        let _ = level;
        async { Err(Error::Unsupported) }
    }
}

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait DynDriver: Send + Sync {
    fn info(&self) -> &Info;

    fn as_any(&self) -> &dyn Any;

    fn layout(&self, layer: usize, format: Format, size: Size) -> Result<Layout>;

    fn start(&self) -> BoxFuture<'_, Result<()>>;

    fn stop(&self) -> BoxFuture<'_, Result<()>>;

    fn configure<'a>(&'a self, layer: usize, config: &'a LayerConfig, scanout: &'a Scanout) -> BoxFuture<'a, Result<()>>;

    fn present<'a>(&'a self, layer: usize, scanout: &'a Scanout) -> BoxFuture<'a, Result<()>>;

    fn scanning(&self, layer: usize) -> Option<usize>;

    fn wait_frame(&self) -> BoxFuture<'_, Result<()>>;

    fn set_brightness(&self, level: u8) -> BoxFuture<'_, Result<()>>;

    fn state(&self) -> &Mutex<State>;
}

pub struct State {
    started: bool,
    layers: Vec<Held>,
}

/// The buffers that a layer has.
#[derive(Default)]
struct Held {
    /// The one given last.
    shown: Option<Buffer>,
    /// The one before, until the display is known not to read it.
    replaced: Option<Buffer>,
    free: VecDeque<Buffer>,
}

impl Held {
    /// Returns the address of `replaced` if the display still reads it.
    fn settle(&mut self, scanning: Option<usize>) -> Option<usize> {
        let address = self.replaced.as_ref()?.view.address();
        if scanning == Some(address) {
            return Some(address);
        }
        self.free.extend(self.replaced.take());
        None
    }

    fn take(&mut self) -> impl Iterator<Item = Buffer> {
        let Self { shown, replaced, free } = core::mem::take(self);
        shown.into_iter().chain(replaced).chain(free)
    }
}

struct Bound<T> {
    driver: T,
    state: Mutex<State>,
}

impl<T: Driver> DynDriver for Bound<T> {
    fn info(&self) -> &Info {
        self.driver.info()
    }

    fn as_any(&self) -> &dyn Any {
        &self.driver
    }

    fn layout(&self, layer: usize, format: Format, size: Size) -> Result<Layout> {
        self.driver.layout(layer, format, size)
    }

    fn start(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(self.driver.start())
    }

    fn stop(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(self.driver.stop())
    }

    fn configure<'a>(&'a self, layer: usize, config: &'a LayerConfig, scanout: &'a Scanout) -> BoxFuture<'a, Result<()>> {
        Box::pin(self.driver.configure(layer, config, scanout))
    }

    fn present<'a>(&'a self, layer: usize, scanout: &'a Scanout) -> BoxFuture<'a, Result<()>> {
        Box::pin(self.driver.present(layer, scanout))
    }

    fn scanning(&self, layer: usize) -> Option<usize> {
        self.driver.scanning(layer)
    }

    fn wait_frame(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(self.driver.wait_frame())
    }

    fn set_brightness(&self, level: u8) -> BoxFuture<'_, Result<()>> {
        Box::pin(self.driver.set_brightness(level))
    }

    fn state(&self) -> &Mutex<State> {
        &self.state
    }
}

pub enum DisplayClass {}

impl DeviceClass for DisplayClass {
    type Dyn = dyn DynDriver;
    type Info<'a> = &'a Info;

    fn info(driver: &Self::Dyn) -> &Info {
        driver.info()
    }

    fn as_any(driver: &Self::Dyn) -> &dyn Any {
        driver.as_any()
    }
}

impl<T: Driver> Cast<Bound<T>> for DisplayClass {
    fn cast(entry: Arc<Entry<Self, Bound<T>>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(_: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async {})
    }
}

pub type Display = Device<DisplayClass>;

/// The buffers that a display shows, all at the same time.
pub struct Hold<'a> {
    state: MutexGuard<'a, State>,
}

impl Hold<'_> {
    /// The layers that show something, from the bottom one up, each with the
    /// buffer given last. None while the display is stopped.
    pub fn shown(&self) -> impl Iterator<Item = (usize, View)> {
        let layers = if self.state.started { &self.state.layers[..] } else { &[] };
        layers.iter().enumerate().filter_map(|(index, held)| Some((index, held.shown.as_ref()?.view())))
    }
}

/// A layer of a display. Those that the display does not have fail with
/// `InvalidArgument`.
pub struct Layer<'a> {
    display: &'a Display,
    index: usize,
}

impl Display {
    pub fn register<T: Driver>(driver: T) -> Self {
        let layers = driver.info().layers.iter().map(|_| Held::default()).collect();
        registry::register(Bound { driver, state: Mutex::new(State { started: false, layers }) }, |_| {})
    }

    /// What a buffer of `format` and `size` for `layer` has to be.
    /// `Unsupported` for a format the layer does not show, or a size other
    /// than the screen's for one without `placement`.
    pub fn layout(&self, layer: usize, format: Format, size: Size) -> Result<Layout> {
        let info = self.layer_info(layer)?;
        let screen = self.info().size;
        if size.width == 0 || size.height == 0 || size.width > screen.width || size.height > screen.height {
            return Err(Error::InvalidArgument);
        }
        if !info.formats.contains(format) || (!info.placement && size != screen) {
            return Err(Error::Unsupported);
        }
        self.driver().layout(layer, format, size)
    }

    pub fn layer(&self, index: usize) -> Layer<'_> {
        Layer { display: self, index }
    }

    /// Of layer 0.
    pub async fn configure(&self, config: &LayerConfig, buffer: Buffer) -> Result<Vec<Buffer>> {
        self.layer(0).configure(config, buffer).await
    }

    /// Of layer 0.
    pub async fn submit(&self, buffer: Buffer) -> Result<()> {
        self.layer(0).submit(buffer).await
    }

    /// Of layer 0.
    pub async fn reclaim(&self) -> Result<Buffer> {
        self.layer(0).reclaim().await
    }

    /// Of layer 0.
    pub async fn present(&self, buffer: Buffer) -> Result<Buffer> {
        self.layer(0).present(buffer).await
    }

    /// Of layer 0.
    pub async fn shown(&self) -> Option<View> {
        self.layer(0).shown().await
    }

    /// Keeps the buffers that are shown until the `Hold` is dropped. What would
    /// change them waits meanwhile.
    pub async fn hold(&self) -> Hold<'_> {
        Hold { state: self.state().await }
    }

    /// `InvalidArgument` until layer 0 has a buffer.
    pub async fn start(&self) -> Result<()> {
        let mut state = self.state().await;
        if state.started {
            return Ok(());
        }
        if state.layers.first().is_none_or(|held| held.shown.is_none()) {
            return Err(Error::InvalidArgument);
        }
        self.driver().start().await?;
        state.started = true;
        Ok(())
    }

    /// Returns all buffers of the layers, also those not reclaimed yet. To
    /// start again, layers need new ones.
    pub async fn stop(&self) -> Result<Vec<Buffer>> {
        let mut state = self.state().await;
        if state.started {
            self.driver().stop().await?;
            state.started = false;
        }
        Ok(state.layers.iter_mut().flat_map(Held::take).collect())
    }

    /// Returns once a frame has started after the call, or at once while
    /// stopped.
    pub async fn wait_frame(&self) -> Result<()> {
        if !self.state().await.started {
            return Ok(());
        }
        self.driver().wait_frame().await
    }

    /// From 0, off, to 100, the brightest, by how bright it looks.
    pub async fn set_brightness(&self, level: u8) -> Result<()> {
        if level > 100 {
            return Err(Error::InvalidArgument);
        }
        self.driver().set_brightness(level).await
    }

    fn layer_info(&self, layer: usize) -> Result<&LayerInfo> {
        self.info().layers.get(layer).ok_or(Error::InvalidArgument)
    }

    async fn state(&self) -> MutexGuard<'_, State> {
        self.driver().state().lock_async().await
    }
}

impl Layer<'_> {
    /// Shows `buffer`, placed by `config`, from a frame that starts after
    /// this on, or from `start`. Returns the buffer it replaces, once that is
    /// no longer read, and those not reclaimed yet.
    pub async fn configure(&self, config: &LayerConfig, buffer: Buffer) -> Result<Vec<Buffer>> {
        self.check(&buffer)?;
        let info = self.display.layer_info(self.index)?;
        let screen = self.display.info().size;
        let size = buffer.layout().size;
        if (!info.alpha && config.alpha != 255) || (!info.placement && config.position != Point::default()) {
            return Err(Error::Unsupported);
        }
        if u32::from(config.position.x) + u32::from(size.width) > u32::from(screen.width)
            || u32::from(config.position.y) + u32::from(size.height) > u32::from(screen.height)
        {
            return Err(Error::InvalidArgument);
        }
        let mut state = self.settled().await?;
        let scanout = buffer.scanout();
        self.replace(&mut state, buffer, self.display.driver().configure(self.index, config, &scanout)).await?;
        drop(state);
        let mut state = self.settled().await?;
        Ok(state.layers[self.index].free.drain(..).collect())
    }

    /// Shows `buffer` instead of the one shown, of the same layout, from a
    /// frame that starts after this on. Only waits for the one submitted
    /// before to be shown. `InvalidArgument` if the layer has none.
    pub async fn submit(&self, buffer: Buffer) -> Result<()> {
        self.check(&buffer)?;
        let mut state = self.settled().await?;
        let shown = state.layers[self.index].shown.as_ref().ok_or(Error::InvalidArgument)?;
        let (old, new) = (shown.layout(), buffer.layout());
        if (old.format, old.size, old.pitch) != (new.format, new.size, new.pitch) {
            return Err(Error::InvalidArgument);
        }
        let scanout = buffer.scanout();
        self.replace(&mut state, buffer, self.display.driver().present(self.index, &scanout)).await
    }

    /// Returns a buffer that was replaced, the oldest first, once the display
    /// no longer reads it. `InvalidArgument` if there is none.
    pub async fn reclaim(&self) -> Result<Buffer> {
        loop {
            let mut state = self.display.state().await;
            let held = state.layers.get_mut(self.index).ok_or(Error::InvalidArgument)?;
            let reading = held.settle(self.display.driver().scanning(self.index));
            if let Some(buffer) = held.free.pop_front() {
                return Ok(buffer);
            }
            let address = reading.ok_or(Error::InvalidArgument)?;
            drop(state);
            self.released(address).await?;
        }
    }

    /// `submit`, then `reclaim`.
    pub async fn present(&self, buffer: Buffer) -> Result<Buffer> {
        self.submit(buffer).await?;
        self.reclaim().await
    }

    /// The buffer given last, to draw in as it is shown. Another takes its
    /// place with the next `submit` or `configure`.
    pub async fn shown(&self) -> Option<View> {
        let state = self.display.state().await;
        state.layers.get(self.index)?.shown.as_ref().map(Buffer::view)
    }

    /// The state, once the display reads the buffer given last.
    async fn settled(&self) -> Result<MutexGuard<'_, State>> {
        loop {
            let mut state = self.display.state().await;
            let held = state.layers.get_mut(self.index).ok_or(Error::InvalidArgument)?;
            let Some(address) = held.settle(self.display.driver().scanning(self.index)) else {
                return Ok(state);
            };
            drop(state);
            self.released(address).await?;
        }
    }

    async fn replace(&self, state: &mut State, buffer: Buffer, give: BoxFuture<'_, Result<()>>) -> Result<()> {
        // Held before the driver gets it: this may be dropped while it waits.
        let held = &mut state.layers[self.index];
        held.replaced = held.shown.replace(buffer);
        let result = give.await;
        if result.is_err() {
            held.shown = held.replaced.take();
        }
        result
    }

    /// Returns once the display does not read `address`, or a frame started.
    async fn released(&self, address: usize) -> Result<()> {
        let driver = self.display.driver();
        let mut frame = driver.wait_frame();
        poll_fn(|cx| {
            // Polled first, for the wait to include a frame that starts now.
            let frame = frame.as_mut().poll(cx);
            if driver.scanning(self.index) != Some(address) { Poll::Ready(Ok(())) } else { frame }
        })
        .await
    }

    fn check(&self, buffer: &Buffer) -> Result<()> {
        let have = buffer.layout();
        let need = self.display.layout(self.index, have.format, have.size)?;
        if have.pitch != need.pitch
            || have.len < need.len
            || !buffer.view.address().is_multiple_of(need.align)
            || !buffer.view.memory.caps.contains(need.caps)
        {
            return Err(Error::InvalidArgument);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
