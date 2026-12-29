/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The framebuffers of a display, which the UI and the surfaces it shows hand
 * over between them.
 */

use alloc::vec::Vec;
use core::slice;
use core::sync::atomic::{AtomicUsize, Ordering};

use devkit::device::display::{Buffer, Display, Format, LayerConfig, Layout, View};
use devkit::heap::Caps;
use devkit::sync::Mutex;
use devkit_gfx::{Image, ImageFormat, Rect, Rotation, Size, Target};

use crate::error::{Error, Result};

const FORMATS: [ImageFormat; 2] = [ImageFormat::Rgb565, ImageFormat::Bgr888];
const NONE: usize = usize::MAX;

pub enum FrameBuffers {
    /// `count` of them, from memory that also has `caps`.
    Allocate { count: usize, caps: Caps },
    /// For the display and of the size of its screen. In another format than
    /// that of the UI, they are used if they are large enough.
    Given(Vec<Buffer>),
}

/// Each has a number below `count` for as long as the format stays.
pub(crate) struct Frames {
    display: Display,
    state: Mutex<State>,
    count: AtomicUsize,
    /// The number of the one given to the display last. `NONE` while the next
    /// one has to configure it.
    latest: AtomicUsize,
}

struct State {
    layout: Layout,
    caps: Caps,
    views: Vec<View>,
    /// The one for the next frame.
    back: Option<Buffer>,
    spare: Vec<Buffer>,
}

fn display_format(format: ImageFormat) -> Option<Format> {
    match format {
        ImageFormat::Rgb565 => Some(Format::Rgb565),
        ImageFormat::Bgr888 => Some(Format::Bgr888),
        _ => None,
    }
}

fn image_format(format: Format) -> ImageFormat {
    match format {
        Format::Rgb565 => ImageFormat::Rgb565,
        Format::Rgb888 => ImageFormat::Rgb888,
        Format::Bgr888 => ImageFormat::Bgr888,
        Format::Argb8888 => ImageFormat::Argb8888,
        Format::Yuyv => ImageFormat::Yuyv,
        Format::Uyvy => ImageFormat::Uyvy,
    }
}

fn picture_of(view: &View) -> (ImageFormat, Size, usize) {
    let Layout { format, size, pitch, .. } = *view.layout();
    (image_format(format), Size::new(size.width, size.height), pitch * 8 / format.bits())
}

/// The whole buffer as it is stored, to draw in.
///
/// # Safety
/// The view has to outlive it, and others stay out of what is drawn.
pub(crate) unsafe fn view_target(view: &View) -> Option<Target<'static>> {
    let (format, size, stride) = picture_of(view);
    unsafe { Target::from_raw(view.as_ptr(), view.layout().len, format, size, stride) }
}

/// As `view_target`, to read.
///
/// # Safety
/// The view has to outlive it.
pub(crate) unsafe fn view_image(view: &View) -> Option<Image<'static>> {
    let (format, size, stride) = picture_of(view);
    let len = view.layout().len;
    if stride * format.bits() % 8 != 0 || format.row_bytes(stride) * usize::from(size.height) > len {
        return None;
    }
    let pixels = unsafe { slice::from_raw_parts(view.as_ptr().as_ptr(), len) };
    Some(Image::from_pixels(format, size.width, size.height, stride, pixels))
}

impl State {
    fn number(&self, view: &View) -> usize {
        self.views.iter().position(|v| v.as_ptr() == view.as_ptr()).unwrap_or(0)
    }

    fn add(&mut self, buffer: Buffer) {
        self.views.push(buffer.view());
        self.spare.push(buffer);
    }

    /// Adds `buffer`, or a new one if it does not suit the layout.
    fn reuse(&mut self, buffer: Buffer) -> Result<()> {
        let buffer = match buffer.relayout(self.layout) {
            Ok(buffer) => buffer,
            Err(_) => self.layout.allocate(self.caps)?,
        };
        self.add(buffer);
        Ok(())
    }

    /// Makes `count` of `buffers` and of new ones. At least one is there, or it
    /// fails.
    fn fill(&mut self, buffers: Vec<Buffer>, count: usize) -> Result<()> {
        let mut buffers = buffers.into_iter();
        while self.views.len() < count {
            let added = match buffers.next() {
                Some(buffer) => self.reuse(buffer),
                None => self.layout.allocate(self.caps).map(|buffer| self.add(buffer)).map_err(Error::from),
            };
            if let Err(err) = added {
                if self.views.is_empty() {
                    return Err(err);
                }
                devkit::error!("ui: only {} of {count} framebuffers: {err:?}", self.views.len());
                break;
            }
        }
        Ok(())
    }
}

impl Frames {
    /// `format` or, without it, the first one the display has.
    pub(crate) fn new(display: Display, format: Option<ImageFormat>, buffers: FrameBuffers) -> Result<Self> {
        let layout = match format {
            Some(format) => Self::layout_of(&display, format)?,
            None => FORMATS.iter().find_map(|&format| Self::layout_of(&display, format).ok()).ok_or(Error::Unsupported)?,
        };
        let (count, caps, given) = match buffers {
            FrameBuffers::Allocate { count, caps } => (count, caps, Vec::new()),
            FrameBuffers::Given(buffers) => (buffers.len(), Caps::EXTERNAL, buffers),
        };
        if count == 0 {
            return Err(Error::InvalidArgument);
        }
        let mut state = State { layout, caps, views: Vec::new(), back: None, spare: Vec::new() };
        state.fill(given, count)?;
        if state.views.len() < count {
            return Err(Error::NoMemory);
        }
        Ok(Self { display, state: Mutex::new(state), count: AtomicUsize::new(count), latest: AtomicUsize::new(NONE) })
    }

    fn layout_of(display: &Display, format: ImageFormat) -> Result<Layout> {
        let format = display_format(format).ok_or(Error::Unsupported)?;
        Ok(display.layout(0, format, display.info().size)?)
    }

    pub(crate) async fn format(&self) -> ImageFormat {
        image_format(self.state.lock_async().await.layout.format)
    }

    pub(crate) fn count(&self) -> usize {
        self.count.load(Ordering::Acquire)
    }

    /// Whether the display has one of the current format.
    pub(crate) fn is_showing(&self) -> bool {
        self.latest.load(Ordering::Acquire) != NONE
    }

    /// The logical picture.
    pub(crate) fn area(&self, rotation: Rotation) -> Rect {
        let size = self.display.info().size;
        let (width, height) = (size.width as i16, size.height as i16);
        if rotation.swaps_axes() { Rect::new(0, 0, height, width) } else { Rect::new(0, 0, width, height) }
    }

    /// The one shown, with its number.
    pub(crate) async fn shown(&self) -> Option<(usize, View)> {
        let state = self.state.lock_async().await;
        let latest = self.latest.load(Ordering::Acquire);
        state.views.get(latest).map(|view| (latest, view.clone()))
    }

    /// The one for the next frame, the same until that is presented. Waits
    /// until one is free.
    pub(crate) async fn back(&self) -> Result<(usize, View)> {
        let mut state = self.state.lock_async().await;
        if state.back.is_none() {
            let buffer = match state.spare.pop() {
                Some(buffer) => buffer,
                None => self.display.reclaim().await?,
            };
            state.back = Some(buffer);
        }
        let view = state.back.as_ref().map(Buffer::view).ok_or(Error::NoMemory)?;
        Ok((state.number(&view), view))
    }

    /// Shows the one from `back`, from the next frame of the display on. Does
    /// nothing if that is not `number` any more.
    pub(crate) async fn present(&self, number: usize) -> Result<()> {
        // Locked throughout, so that nobody takes a buffer meanwhile.
        let mut state = self.state.lock_async().await;
        let Some(buffer) = state.back.take() else { return Ok(()) };
        if state.number(&buffer.view()) != number {
            state.back = Some(buffer);
            return Ok(());
        }
        if self.is_showing() {
            self.display.submit(buffer).await?;
            self.latest.store(number, Ordering::Release);
            return Ok(());
        }
        let replaced = self.display.configure(&LayerConfig::default(), buffer).await?;
        self.display.start().await?;
        self.latest.store(number, Ordering::Release);
        state.fill(replaced, self.count())?;
        self.count.store(state.views.len(), Ordering::Release);
        Ok(())
    }

    /// Changes the format and how many there are. The display goes on with
    /// what it shows until the next frame, which has to be drawn whole; it
    /// stops until then if there was one and stays one. After an error, that
    /// frame has the format and the number as before.
    pub(crate) async fn change(&self, format: ImageFormat, count: usize) -> Result<()> {
        if count == 0 {
            return Err(Error::InvalidArgument);
        }
        let layout = Self::layout_of(&self.display, format)?;
        let mut state = self.state.lock_async().await;
        let mut free: Vec<Buffer> = state.back.take().into_iter().collect();
        free.append(&mut state.spare);
        if free.is_empty() && state.views.len() > 1 {
            free.push(self.display.reclaim().await?);
        }
        if free.is_empty() && count == 1 {
            free = self.display.stop().await?;
        }
        let before = (state.layout, self.count());
        // Those that the display still has are added once it returns them.
        let ready = if self.is_showing() { free.len().clamp(1, count) } else { count };
        self.latest.store(NONE, Ordering::Release);
        state.views.clear();
        state.layout = layout;
        let changed = state.fill(free, ready);
        if changed.is_err() {
            state.layout = before.0;
            state.fill(Vec::new(), 1)?;
        }
        self.count.store(if changed.is_ok() { count } else { before.1 }, Ordering::Release);
        changed
    }
}
