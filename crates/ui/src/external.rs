/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;

use devkit::device::display::View;
use devkit::heap::Caps;
use devkit::sync::Mutex;
use devkit_gfx::{
    Argb8888, ClipStore, DisplayList, GlyphCache, ImageBuf, ImageFormat, MaskCache, Pixel, Prepared, Rect, Rotation, Size, Surface,
    Target, draw_from,
};
use media_engine::{Blend, Placement, Slot, Transform, blend, transform};

use crate::error::{Error, Result};
use crate::presenter::{Frames, view_target};

const PIXEL_ALIGN: usize = 64;

/// How an `ExternalSurface` shares the panel with the UI.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Policy {
    /// The surface takes its rectangle. It writes the framebuffer on the panel
    /// until the UI lies over it, and then `end` lays the UI on and presents.
    #[default]
    Clip,
    /// `end` always lays the UI on and presents.
    Stamp,
    /// The UI stops drawing, the surface takes the whole panel, and `end`
    /// presents. Each frame must cover it.
    Exclusive,
}

struct Link {
    frames: Arc<Frames>,
    rotation: Rotation,
    wake: Arc<dyn Fn() + Send + Sync>,
}

/// UI to lay over a surface: `picture` with its top left at `rect`, which
/// may reach past the surface.
pub(crate) struct Overlay {
    pub(crate) picture: Arc<Picture>,
    pub(crate) rect: Rect,
}

/// UI drawn in ARGB, turned for the panel. Over `core` it is opaque, and
/// copied in the panel's format instead of blended.
pub(crate) struct Picture {
    pixels: ImageBuf<Caps>,
    /// Before it was turned.
    size: Size,
    rotation: Rotation,
    core: Option<Core>,
}

/// `rect` of a picture, from its top left.
struct Core {
    pixels: ImageBuf<Caps>,
    rect: Rect,
}

/// A finger held by a surface, in the coordinates of `ExternalFrame::area`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct TouchPoint {
    /// Stays the same while the finger touches.
    pub id: u8,
    pub x: i16,
    pub y: i16,
}

type TouchCallback = Box<dyn FnMut(&[TouchPoint], u32) + Send>;

#[derive(Default)]
struct State {
    link: Option<Link>,
    policy: Policy,
    rect: Option<Rect>,
    rect_changes: u32,
    composite: bool,
    overlay: Option<Arc<Overlay>>,
    /// UI the presenter writes over the surface, without compositing.
    over: Option<Rect>,
    /// What of `over` the surface has written since the UI last took it.
    overwritten: Rect,
    /// Changes whenever what a framebuffer holds under the overlay may no
    /// longer be what `stamped` says.
    generation: u32,
    /// Per framebuffer, the `generation` whose overlay it holds untouched.
    stamped: Vec<u32>,
    writing: bool,
    writing_changes: u32,
    notified: bool,
    pending: Rect,
    on_refresh: Option<Box<dyn FnMut(Rect) + Send>>,
    on_touch: Option<TouchCallback>,
}

struct Inner {
    state: Mutex<State>,
}

/// A rectangle of the panel written by someone else, on any thread, placed
/// with `Ui::external`. The UI never draws inside it.
#[derive(Clone)]
pub struct ExternalSurface(Arc<Inner>);

impl State {
    /// Whether frames go to the framebuffer of the next frame.
    fn off_screen(&self) -> bool {
        self.composite || self.policy == Policy::Exclusive
    }

    fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1).max(1);
    }
}

impl ExternalSurface {
    pub fn new() -> Result<Self> {
        Ok(Self(Arc::new(Inner { state: Mutex::new(State::default()) })))
    }

    pub fn set_policy(&self, policy: Policy) {
        let mut state = self.0.state.lock();
        state.policy = policy;
        let wake = state.link.as_ref().map(|l| l.wake.clone());
        drop(state);
        if let Some(wake) = wake {
            wake();
        }
    }

    /// Asks for `area` of the logical picture to be written again. Called on
    /// the UI thread, when what the surface wrote is gone, and nothing waits for
    /// the answer. Playing is no reason to drop a request, as the next frame
    /// may be long in coming; a frame written first answers it. Requests made
    /// before the next `begin` count as one.
    pub fn set_on_refresh(&self, callback: impl FnMut(Rect) + Send + 'static) {
        self.0.state.lock().on_refresh = Some(Box::new(callback));
    }

    /// The fingers that landed on the surface rather than on UI over it, with
    /// every sample while one is down and once more with none after the last
    /// lifts, on the UI thread; with the ms since boot it was sampled at. A
    /// finger stays the surface's wherever it moves until it lifts. Under
    /// `Policy::Exclusive` every finger is the surface's.
    pub fn set_on_touch(&self, callback: impl FnMut(&[TouchPoint], u32) + Send + 'static) {
        self.0.state.lock().on_touch = Some(Box::new(callback));
    }

    pub(crate) fn touched(&self, points: &[TouchPoint], sampled_ms: u32) {
        let callback = self.0.state.lock().on_touch.take();
        if let Some(mut callback) = callback {
            callback(points, sampled_ms);
            let mut state = self.0.state.lock();
            if state.on_touch.is_none() {
                state.on_touch = Some(callback);
            }
        }
    }

    /// Where to write the next frame; `None` while no node shows the surface.
    /// Waits until the display is done with a framebuffer, if the frame goes
    /// to one that is not shown.
    pub async fn begin(&self) -> Option<ExternalFrame> {
        loop {
            let (frames, off_screen) = {
                let mut state = self.0.state.lock();
                state.notified = false;
                state.pending = Rect::default();
                (state.link.as_ref()?.frames.clone(), state.off_screen())
            };
            let (index, view) = if off_screen {
                frames.back().await.inspect_err(|err| devkit::error!("ui: surface: no framebuffer: {err:?}")).ok()?
            } else {
                frames.shown().await?
            };
            let mut state = self.0.state.lock();
            let link = state.link.as_ref()?;
            let (area, rotation) = (state.rect?, link.rotation);
            if off_screen != state.off_screen() || !Arc::ptr_eq(&frames, &link.frames) {
                continue;
            }
            state.writing = true;
            state.writing_changes = state.rect_changes;
            let written = Mutex::new(None);
            return Some(ExternalFrame { surface: self.clone(), view, off_screen, written, ended: false, index, area, rotation });
        }
    }

    pub(crate) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub(crate) fn attach(&self, frames: Arc<Frames>, rotation: Rotation, wake: Arc<dyn Fn() + Send + Sync>) {
        let mut state = self.0.state.lock();
        state.link = Some(Link { frames, rotation, wake });
        state.invalidate();
    }

    pub(crate) fn detach(&self) {
        let mut state = self.0.state.lock();
        (state.link, state.rect, state.overlay, state.composite) = (None, None, None, false);
        (state.over, state.overwritten) = (None, Rect::default());
        state.invalidate();
    }

    pub(crate) fn policy(&self) -> Policy {
        self.0.state.lock().policy
    }

    pub(crate) fn writing(&self) -> bool {
        self.0.state.lock().writing
    }

    /// Whether a frame started for an earlier rectangle is still being written.
    pub(crate) fn writing_outdated(&self) -> bool {
        let state = self.0.state.lock();
        state.writing && state.writing_changes != state.rect_changes
    }

    pub(crate) fn set_rect(&self, rect: Option<Rect>) {
        let mut state = self.0.state.lock();
        if state.rect != rect {
            state.rect = rect;
            state.rect_changes = state.rect_changes.wrapping_add(1);
            state.invalidate();
        }
    }

    pub(crate) fn set_rotation(&self, rotation: Rotation) {
        let mut state = self.0.state.lock();
        state.rect_changes = state.rect_changes.wrapping_add(1);
        state.invalidate();
        if let Some(link) = &mut state.link {
            link.rotation = rotation;
        }
    }

    pub(crate) fn set_composite(&self, composite: bool) {
        self.0.state.lock().composite = composite;
    }

    pub(crate) fn set_over(&self, over: Option<Rect>) {
        let mut state = self.0.state.lock();
        state.over = over;
        state.overwritten = Rect::default();
    }

    /// What the surface wrote over the UI in `over` since the last call.
    pub(crate) fn take_overwritten(&self) -> Rect {
        core::mem::take(&mut self.0.state.lock().overwritten)
    }

    pub(crate) fn set_overlay(&self, overlay: Option<Arc<Overlay>>) {
        let mut state = self.0.state.lock();
        state.overlay = overlay;
        state.invalidate();
    }

    fn stamp(&self, index: usize, generation: u32) {
        let mut state = self.0.state.lock();
        if state.stamped.len() <= index {
            state.stamped.resize(index + 1, 0);
        }
        state.stamped[index] = generation;
    }

    pub(crate) fn request_refresh(&self, area: Rect) {
        let mut state = self.0.state.lock();
        state.pending = state.pending.union(&area);
        if core::mem::replace(&mut state.notified, true) {
            return;
        }
        let (area, callback) = (state.pending, state.on_refresh.take());
        drop(state);
        if let Some(mut callback) = callback {
            callback(area);
            let mut state = self.0.state.lock();
            if state.on_refresh.is_none() {
                state.on_refresh = Some(callback);
            }
        }
    }

    async fn compose(&self, frame: &ExternalFrame) -> Result<()> {
        let written = frame.written.lock().unwrap_or(frame.area);
        let (frames, overlay, generation, stamped) = {
            let mut state = self.0.state.lock();
            let off_screen = state.off_screen();
            let Some(link) = &state.link else { return Ok(()) };
            let (frames, wake) = (link.frames.clone(), link.wake.clone());
            let covered = state.over.map_or(Rect::default(), |over| over.intersect(&written));
            if !off_screen && !covered.is_empty() {
                state.overwritten = state.overwritten.union(&covered);
                drop(state);
                wake();
                return Ok(());
            }
            if !off_screen || !frame.off_screen {
                return Ok(());
            }
            let overlay = state.overlay.clone().filter(|_| state.policy != Policy::Exclusive);
            (frames, overlay, state.generation, state.stamped.get(frame.index) == Some(&state.generation))
        };
        if let Some(overlay) = overlay {
            let dirty = if stamped { written } else { overlay.rect }.intersect(&overlay.rect).intersect(&frame.area);
            if !dirty.is_empty() {
                lay_over(&frame.view, frame.rotation, &overlay, dirty).await?;
            }
            self.stamp(frame.index, generation);
        }
        frames.present(frame.index).await
    }
}

/// A frame being written: `area` of the logical picture, in a framebuffer.
/// `end` when it is all there.
pub struct ExternalFrame {
    surface: ExternalSurface,
    view: View,
    off_screen: bool,
    written: Mutex<Option<Rect>>,
    ended: bool,
    index: usize,
    area: Rect,
    rotation: Rotation,
}

impl ExternalFrame {
    /// Of the framebuffer. Changes when the frame goes to another one, for
    /// writers that only send what changed.
    pub fn index(&self) -> usize {
        self.index
    }

    pub fn area(&self) -> Rect {
        self.area
    }

    /// How the logical picture is turned in the framebuffer.
    pub fn rotation(&self) -> Rotation {
        self.rotation
    }

    /// To write `area` with the 2D accelerator. What the CPU writes has to be
    /// written back with `view`.
    pub fn target(&mut self) -> Option<Target<'_>> {
        unsafe { view_target(&self.view) }?.rotated(self.rotation).crop(self.area)
    }

    /// All of the framebuffer, of which only `area` may be written.
    pub fn view(&self) -> &View {
        &self.view
    }

    /// Narrows what the frame is taken to have written, from all of `area` to
    /// the rectangles named, so that `end` lays the UI on again only there.
    pub fn wrote(&self, rect: Rect) {
        let mut written = self.written.lock();
        *written = Some(written.map_or(rect, |w| w.union(&rect)));
    }

    /// Lays the UI on and presents, where the policy and the UI call for it.
    pub async fn end(mut self) {
        if let Err(err) = self.surface.compose(&self).await {
            devkit::error!("ui: surface: {err:?}");
        }
        self.ended = true;
    }
}

impl Drop for ExternalFrame {
    fn drop(&mut self) {
        let mut state = self.surface.0.state.lock();
        if !self.ended
            && let Some(stamped) = state.stamped.get_mut(self.index)
        {
            *stamped = 0;
        }
        state.writing = false;
        let wake = state.link.as_ref().map(|l| l.wake.clone());
        drop(state);
        if let Some(wake) = wake {
            wake();
        }
    }
}

/// `clip` of `overlay`, both in the logical picture, onto a framebuffer.
async fn lay_over(view: &View, rotation: Rotation, overlay: &Overlay, clip: Rect) -> Result<()> {
    let picture = &*overlay.picture;
    let whole = Rect::new(overlay.rect.x, overlay.rect.y, picture.size.width as i16, picture.size.height as i16);
    let core = picture.core.as_ref().map_or(Rect::default(), |c| c.rect.offset(whole.x, whole.y));
    let mut target = unsafe { view_target(view) }.ok_or(Error::InvalidArgument)?;
    let screen = target.size();
    let screen = if rotation.swaps_axes() { Size::new(screen.height, screen.width) } else { screen };
    let mut slot = Slot::new();
    for part in whole.subtract(&core).map(|r| r.intersect(&clip)).filter(|r| !r.is_empty()) {
        let src = turned_rect(part.offset(-whole.x, -whole.y), picture.size, picture.rotation);
        let dst = turned_rect(part, screen, rotation);
        let op = Blend { foreground_at: (src.x, src.y), size: (src.w, src.h), ..Blend::new(picture.pixels.image(), (dst.x, dst.y)) };
        blend(&op, &mut target, &mut slot)?.await?;
    }
    let Some(opaque) = &picture.core else { return Ok(()) };
    let part = core.intersect(&clip);
    if part.is_empty() {
        return Ok(());
    }
    let size = Size::new(opaque.rect.w as u16, opaque.rect.h as u16);
    let src = turned_rect(part.offset(-core.x, -core.y), size, picture.rotation);
    let dst = turned_rect(part, screen, rotation);
    let placement = Placement { src_rect: Some(src), ..Placement::at(dst.x, dst.y) };
    transform(&Transform::new(opaque.pixels.image(), placement), &mut target, &mut slot)?.await?;
    Ok(())
}

/// Where `rect` of a picture of `size` is once the picture is turned.
pub(crate) fn turned_rect(rect: Rect, size: Size, rotation: Rotation) -> Rect {
    let (width, height) = (size.width as i16, size.height as i16);
    let Rect { x, y, w, h } = rect;
    match rotation {
        Rotation::R0 => rect,
        Rotation::R90 => Rect::new(y, width - x - w, h, w),
        Rotation::R180 => Rect::new(width - x - w, height - y - h, w, h),
        Rotation::R270 => Rect::new(height - y - h, x, h, w),
    }
}

fn allocate_pixels(format: ImageFormat, size: Size) -> Result<ImageBuf<Caps>> {
    let caps = Caps::EXTERNAL | Caps::CACHE_ALIGNED;
    Ok(ImageBuf::new_in(format, size.width, size.height, usize::from(size.width), PIXEL_ALIGN, caps)?)
}

fn target_of(pixels: &mut ImageBuf<Caps>) -> Result<Target<'_>> {
    let (format, stride) = (pixels.format(), pixels.stride());
    let size = Size::new(pixels.width(), pixels.height());
    Target::new(pixels.pixels_mut(), format, size, stride).ok_or(Error::InvalidArgument)
}

/// Draws what `list` paints from `first` on inside `rect` into a picture to
/// lay over a surface, turned by `rotation` for framebuffers in `format`. Runs
/// on this thread; it is only redone when that UI changes.
pub(crate) async fn render_overlay(
    list: &DisplayList<'_, Caps>,
    first: usize,
    rect: Rect,
    glyphs: &mut GlyphCache<Caps>,
    masks: &mut MaskCache<Caps>,
    rotation: Rotation,
    format: ImageFormat,
) -> Result<Picture> {
    let size = Size::new(rect.w as u16, rect.h as u16);
    let mut drawn = allocate_pixels(ImageFormat::Argb8888, size)?;
    let mut prepared = Prepared::new_in(Caps::EXTERNAL);
    prepared.prepare(list, &[rect], glyphs, masks);
    let surface = unsafe { Surface::new(drawn.pixels_mut().as_mut_ptr(), rect.w as usize * Argb8888::BYTES, rect) };
    draw_from::<Argb8888, _, _, _>(list, first, &prepared, &mut ClipStore::new_in(Caps::EXTERNAL), &surface);
    let opaque = opaque_core(drawn.pixels(), size).filter(|c| c.area() * 2 >= rect.area());
    let pixels = if rotation == Rotation::R0 {
        drawn
    } else {
        let turned_size = if rotation.swaps_axes() { Size::new(size.height, size.width) } else { size };
        let mut turned = allocate_pixels(ImageFormat::Argb8888, turned_size)?;
        let op = Transform::new(drawn.image(), Placement { rotation, ..Placement::default() });
        transform(&op, &mut target_of(&mut turned)?, &mut Slot::new())?.await?;
        turned
    };
    let core = match opaque {
        Some(rect) => match copy_core(&pixels, turned_rect(rect, size, rotation), format).await {
            Ok(pixels) => Some(Core { pixels, rect }),
            Err(err) => {
                devkit::error!("ui: overlay core: {err:?}");
                None
            }
        },
        None => None,
    };
    Ok(Picture { pixels, size, rotation, core })
}

async fn copy_core(pixels: &ImageBuf<Caps>, src: Rect, format: ImageFormat) -> Result<ImageBuf<Caps>> {
    let mut core = allocate_pixels(format, Size::new(src.w as u16, src.h as u16))?;
    let op = Transform::new(pixels.image(), Placement { src_rect: Some(src), ..Placement::default() });
    transform(&op, &mut target_of(&mut core)?, &mut Slot::new())?.await?;
    Ok(core)
}

/// The largest rectangle of opaque pixels in ARGB `pixels` of `size`.
pub(crate) fn opaque_core(pixels: &[u8], size: Size) -> Option<Rect> {
    let (width, height) = (usize::from(size.width), usize::from(size.height));
    let runs: Vec<(usize, usize)> = (0..height)
        .map(|y| {
            let row = &pixels[y * width * Argb8888::BYTES..][..width * Argb8888::BYTES];
            let (mut best, mut start) = ((0, 0), None);
            for (x, pixel) in row.as_chunks::<{ Argb8888::BYTES }>().0.iter().enumerate() {
                match (pixel[3] == 0xff, start) {
                    (true, None) => start = Some(x),
                    (false, Some(from)) => {
                        if x - from > best.1 - best.0 {
                            best = (from, x);
                        }
                        start = None;
                    }
                    _ => {}
                }
            }
            if let Some(from) = start
                && width - from > best.1 - best.0
            {
                best = (from, width);
            }
            best
        })
        .collect();
    let mut best: Option<(usize, Rect)> = None;
    for top in 0..height {
        let (mut left, mut right) = runs[top];
        if (right - left) * (height - top) <= best.map_or(0, |b| b.0) {
            continue;
        }
        for (bottom, &(l, r)) in runs.iter().enumerate().skip(top) {
            (left, right) = (left.max(l), right.min(r));
            if right <= left {
                break;
            }
            let area = (right - left) * (bottom + 1 - top);
            if area > best.map_or(0, |b| b.0) {
                best = Some((area, Rect::new(left as i16, top as i16, (right - left) as i16, (bottom + 1 - top) as i16)));
            }
        }
    }
    best.map(|b| b.1)
}
