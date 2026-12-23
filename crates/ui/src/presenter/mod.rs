/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Puts display lists on a display: damaged rows are drawn in strips of fast
 * memory and copied to a framebuffer, turned as needed, by the 2D accelerator.
 */

mod frames;
mod lanes;
mod strips;

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use devkit::device::display::{Display, View};
use devkit::heap::Caps;
use devkit::time::Instant;
use devkit_gfx::{Color, Damage, DisplayList, GlyphCache, ImageFormat, MaskCache, Rect, Rotation, Size};
use media_engine::{Fill, Slot, fill};

pub use frames::FrameBuffers;
pub(crate) use frames::{Frames, view_image, view_target};
use lanes::Lanes;
pub use strips::Strips;
pub(crate) use strips::{Grid, cut};

use crate::copies::packed_target;
use crate::error::{Error, Result};

pub(crate) const MAX_LANES: usize = 2;
pub(crate) const STRIPS_PER_LANE: usize = 2;
const MAX_REGIONS: usize = 8;
// The cost of copies goes in steps of 16 rows, and accelerators may hang on
// short turned ones.
const ROW_GRID: i16 = 16;
const GRID: Grid = Grid { columns: 1, rows: ROW_GRID };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PresentMode {
    /// Draw off screen and flip at a frame boundary: no tearing. With three
    /// framebuffers drawing never waits for the boundary to start.
    Swap,
    /// Overwrite the framebuffer on the panel: the fastest response, and rows
    /// tear while they scroll.
    InPlace,
}

pub struct Config {
    pub mode: PresentMode,
    /// `Rgb565` or `Bgr888`; `None` for the first of them that the display has.
    pub format: Option<ImageFormat>,
    /// With only one, frames are drawn as with `PresentMode::InPlace`.
    pub frame_buffers: FrameBuffers,
    pub rotation: Rotation,
    /// Threads drawing strips, the first `lanes` of `lane_cores`.
    pub lanes: usize,
    /// The core of each lane.
    pub lane_cores: [u32; MAX_LANES],
    pub priority: u32,
    /// Shared out evenly, two buffers per lane.
    pub strips: StripSource,
    /// The presenter's own lists. Memory that may stay on one heap for the whole
    /// UI.
    pub data_caps: Caps,
    pub lane_stack_caps: Caps,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: PresentMode::Swap,
            format: None,
            frame_buffers: FrameBuffers::Allocate { count: 3, caps: Caps::EXTERNAL },
            rotation: Rotation::R0,
            lanes: MAX_LANES,
            lane_cores: core::array::from_fn(|lane| lane as u32),
            priority: 10,
            strips: StripSource::Allocate { count: MAX_LANES * STRIPS_PER_LANE, bytes: 64 * 1024, caps: Caps::DMA | Caps::INTERNAL },
            data_caps: Caps::EXTERNAL,
            lane_stack_caps: Caps::INTERNAL,
        }
    }
}

pub enum StripSource {
    /// `count` blocks of `bytes` each.
    Allocate { count: usize, bytes: usize, caps: Caps },
    Given(Strips),
}

/// One `render`, in microseconds; lane times are summed over the lanes.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Stats {
    pub prepare_us: u32,
    pub draw_us: u32,
    pub flip_us: u32,
    pub raster_us: u32,
    pub stall_us: u32,
    pub strips: u32,
    pub glyphs_decoded: u32,
    pub missing: u32,
}

pub(crate) struct Presenter {
    frames: Arc<Frames>,
    lanes: Lanes,
    lane_count: usize,
    format: ImageFormat,
    /// By the number of the framebuffer.
    damage: Vec<Damage<MAX_REGIONS>>,
    mode: PresentMode,
    rotation: Rotation,
    strips: Strips,
    buffer_bytes: usize,
    hole: Option<Rect>,
    hold: bool,
    over: Option<Rect>,
    /// The framebuffer of the next frame.
    target: Option<(usize, View)>,
    fresh: bool,
}

/// The size of the strip buffers, if they hold a block of the grid.
fn fit(strips: &Strips, lanes: usize, format: ImageFormat) -> Option<usize> {
    if !(1..=MAX_LANES).contains(&lanes) {
        return None;
    }
    let (_, bytes) = strips.buffers(lanes);
    if bytes < format.row_bytes(ROW_GRID as usize) * ROW_GRID as usize {
        devkit::error!("ui: strips of {bytes} bytes hold no 16x16 block of {format:?}");
        return None;
    }
    Some(bytes)
}

async fn check_accelerator(strips: &Strips) -> Result<()> {
    let buffer = strips.buffers(1).0[0][0];
    let size = Size::new(ROW_GRID as u16, ROW_GRID as u16);
    let mut target = unsafe { packed_target(buffer, ImageFormat::Rgb565, size) }?;
    let op = Fill { rect: target.area(), color: Color::rgb(0, 0, 0) };
    let mut slot = Slot::new();
    Ok(fill(&op, &mut target, &mut slot)?.await?)
}

impl Presenter {
    pub(crate) async fn new(display: Display, mut config: Config) -> Result<Self> {
        let strips = core::mem::replace(&mut config.strips, StripSource::Allocate { count: 0, bytes: 0, caps: Caps::DEFAULT });
        let strips = match strips {
            StripSource::Allocate { count, bytes, caps } => Strips::allocate(count, bytes, caps)
                .inspect_err(|_| devkit::error!("ui: no memory for {count} strip buffers of {bytes} bytes with {caps:?}"))?,
            StripSource::Given(strips) => strips,
        };
        fit(&strips, config.lanes, ImageFormat::Rgb565).ok_or(Error::InvalidArgument)?;
        check_accelerator(&strips).await?;
        let buffers = core::mem::replace(&mut config.frame_buffers, FrameBuffers::Given(Vec::new()));
        let frames = Arc::new(Frames::new(display, config.format, buffers)?);
        let format = frames.format().await;
        let buffer_bytes = fit(&strips, config.lanes, format).ok_or(Error::InvalidArgument)?;
        let mut presenter = Self {
            frames,
            lanes: Lanes::new(&config)?,
            lane_count: config.lanes,
            format,
            damage: Vec::new(),
            mode: config.mode,
            rotation: config.rotation,
            strips,
            buffer_bytes,
            hole: None,
            hold: false,
            over: None,
            target: None,
            fresh: true,
        };
        presenter.reset();
        Ok(presenter)
    }

    fn reset(&mut self) {
        self.damage = vec![Damage::new(self.area()); self.frames.count()];
        self.invalidate_all();
        self.target = None;
        self.fresh = true;
    }

    fn in_place(&self) -> bool {
        let wanted = self.mode == PresentMode::InPlace || self.hole.is_some() || self.frames.count() < 2;
        wanted && !self.hold && self.frames.is_showing()
    }

    pub(crate) fn frames(&self) -> &Arc<Frames> {
        &self.frames
    }

    pub(crate) fn format(&self) -> ImageFormat {
        self.format
    }

    /// The logical picture.
    pub(crate) fn area(&self) -> Rect {
        self.frames.area(self.rotation)
    }

    /// What damage and external rectangles are kept to.
    pub(crate) fn grid(&self) -> Grid {
        GRID
    }

    /// Whether a frame is due without new damage: the first one, or one after
    /// a change of the display or the rotation.
    pub(crate) fn is_fresh(&self) -> bool {
        self.fresh
    }

    pub(crate) fn invalidate(&mut self, rect: Rect) {
        let aligned = GRID.around(rect);
        for damage in &mut self.damage {
            damage.add(aligned);
        }
    }

    pub(crate) fn invalidate_all(&mut self) {
        for damage in &mut self.damage {
            damage.add_full();
        }
    }

    /// Picks the framebuffer of the next frame, waiting if none is free. Read
    /// input and build the list after this, to show the freshest state.
    pub(crate) async fn acquire(&mut self) -> Result<()> {
        if self.target.is_none() {
            let shown = if self.in_place() { self.frames.shown().await } else { None };
            self.target = Some(match shown {
                Some(shown) => shown,
                None => self.frames.back().await?,
            });
        }
        Ok(())
    }

    /// What the next `render` repaints. May wait as `acquire` does.
    pub(crate) async fn regions(&mut self) -> Result<&[Rect]> {
        self.acquire().await?;
        Ok(self.target.as_ref().map_or(&[], |(number, _)| self.damage[*number].regions()))
    }

    /// Draws what was invalidated and shows it, from the next frame boundary
    /// on if it is drawn off screen.
    pub(crate) async fn render(&mut self, list: &DisplayList<'_, Caps>, glyphs: &mut GlyphCache<Caps>, masks: &mut MaskCache<Caps>) -> Result<Stats> {
        self.acquire().await?;
        self.fresh = false;
        let mut stats = Stats::default();
        let Some((number, view)) = self.target.take() else { return Ok(stats) };
        if self.damage[number].is_empty() {
            return Ok(stats);
        }
        let start = Instant::now();
        let work = self.lanes.work();
        let decoded = glyphs.decoded();
        work.prepared.prepare(list, self.damage[number].regions(), glyphs, masks);
        stats.glyphs_decoded = glyphs.decoded() - decoded;
        stats.missing = work.prepared.missing();
        if list.skipped() > 0 {
            devkit::warn!("ui: {} images in a format that cannot be drawn were left out", list.skipped());
        }
        let prepared = Instant::now();

        work.list = core::ptr::from_ref(list).cast();
        work.view = Some(view);
        work.format = self.format;
        work.rotation = self.rotation;
        work.buffers = self.strips.buffers(self.lane_count).0;
        work.strips.clear();
        let hole = self.hole.unwrap_or_default();
        let over = self.over.filter(|_| !self.hold).unwrap_or_default();
        for region in self.damage[number].regions() {
            for area in region.subtract(&hole).chain([region.intersect(&over)]) {
                cut(area, self.format, self.buffer_bytes, GRID, &mut work.strips)?;
            }
        }
        stats.strips = work.strips.len() as u32;
        (stats.raster_us, stats.stall_us) = unsafe { self.lanes.run(self.lane_count) }.await;
        // Views keep the memory of a framebuffer allocated.
        self.lanes.work().view = None;
        self.damage[number].clear();
        let drawn = Instant::now();

        if !self.in_place() && !self.hold {
            self.frames.present(number).await?;
        }
        stats.prepare_us = prepared.duration_since(start).as_micros() as u32;
        stats.draw_us = drawn.duration_since(prepared).as_micros() as u32;
        stats.flip_us = drawn.elapsed().as_micros() as u32;
        Ok(stats)
    }

    /// Turns the picture from the next frame on, which repaints everything.
    pub(crate) fn set_rotation(&mut self, rotation: Rotation) {
        self.rotation = rotation;
        self.reset();
    }

    /// Draws in `strips` from the next frame on, with `lanes` lanes, and returns
    /// the memory used so far: nothing draws in it any more. Refused, handing
    /// `strips` back, when they do not fit.
    pub(crate) fn set_strips(&mut self, strips: Strips, lanes: usize) -> core::result::Result<Strips, Strips> {
        let Some(bytes) = fit(&strips, lanes, self.format) else { return Err(strips) };
        (self.lane_count, self.buffer_bytes) = (lanes, bytes);
        Ok(core::mem::replace(&mut self.strips, strips))
    }

    pub(crate) fn changes_display(&self, format: Option<ImageFormat>, frame_buffers: Option<usize>) -> bool {
        format.is_some_and(|f| f != self.format) || frame_buffers.is_some_and(|n| n != self.frames.count())
    }

    pub(crate) fn fits_display(&self, format: Option<ImageFormat>, strips: &Strips, lanes: usize) -> bool {
        fit(strips, lanes, format.unwrap_or(self.format)).is_some()
    }

    /// Changes the framebuffers and does `set_strips`, and everything is
    /// repainted. No surface may be attached.
    pub(crate) async fn set_display(
        &mut self,
        format: Option<ImageFormat>,
        frame_buffers: Option<usize>,
        strips: Strips,
        lanes: usize,
    ) -> core::result::Result<Strips, Strips> {
        let format = format.unwrap_or(self.format);
        let Some(bytes) = fit(&strips, lanes, format) else { return Err(strips) };
        (self.hole, self.hold, self.over, self.target) = (None, false, None, None);
        let changed = self.frames.change(format, frame_buffers.unwrap_or(self.frames.count())).await;
        self.reset();
        if let Err(err) = changed {
            devkit::error!("ui: framebuffers: {err:?}");
            return Err(strips);
        }
        (self.format, self.lane_count, self.buffer_bytes) = (format, lanes, bytes);
        Ok(core::mem::replace(&mut self.strips, strips))
    }

    /// Leaves `hole` undrawn but for `over`, the UI written over what a
    /// surface wrote. With `hold`, frames go to the back framebuffer and the
    /// surface presents them; otherwise a hole draws in place. `true` when the
    /// next frame goes elsewhere than `regions` said.
    pub(crate) async fn set_external(&mut self, hole: Option<Rect>, hold: bool, over: Option<Rect>) -> bool {
        let moved = hold != self.hold || hole.is_some() != self.hole.is_some();
        (self.hole, self.hold, self.over) = (hole, hold, over);
        if !moved && !hold {
            return false;
        }
        let before = self.target.take().map(|(number, _)| number);
        self.acquire_logged().await;
        before != self.target.as_ref().map(|(number, _)| *number)
    }

    /// While a surface presents: whether the framebuffer it takes next lacks
    /// something the ones before it were given.
    pub(crate) async fn is_behind(&mut self) -> bool {
        if !self.hold {
            return false;
        }
        self.target = None;
        self.acquire_logged().await;
        self.target.as_ref().is_some_and(|(number, _)| !self.damage[*number].is_empty())
    }

    async fn acquire_logged(&mut self) {
        if let Err(err) = self.acquire().await {
            devkit::error!("ui: no framebuffer: {err:?}");
        }
    }
}
