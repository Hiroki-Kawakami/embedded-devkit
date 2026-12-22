/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;
use core::marker::PhantomData;
use core::pin::Pin;
use core::ptr::NonNull;
use core::task::{Context, Poll};

use devkit::executor;
use devkit_gfx::{Color, Image, ImageFormat, Rect, Rotation, Size, Target};

use crate::backend;
use crate::error::{Error, Result};
use crate::placement::{Placed, Placement, turn_further};

/// What is done to the alpha of the pixels that are read.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Alpha {
    #[default]
    Keep,
    Fixed(u8),
    /// Multiplied by `n / 256`.
    Scale(u8),
    Invert,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum YuvRange {
    #[default]
    Limited,
    Full,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum YuvStandard {
    #[default]
    Bt601,
    Bt709,
}

/// How YUV pixels convert to and from RGB. Ignored for other formats.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Yuv {
    pub range: YuvRange,
    pub standard: YuvStandard,
}

/// `image`, laid into the target by `placement`.
#[derive(Clone, Copy)]
pub struct Transform<'a> {
    pub image: Image<'a>,
    pub placement: Placement,
    /// Of `image`.
    pub yuv: Yuv,
    /// Exchanges red and blue.
    pub rgb_swap: bool,
    /// Reverses the bytes of each pixel, of `Argb8888` and `Rgb565` only.
    pub byte_swap: bool,
    pub alpha: Alpha,
}

impl<'a> Transform<'a> {
    pub fn new(image: Image<'a>, placement: Placement) -> Self {
        Self { image, placement, yuv: Yuv::default(), rgb_swap: false, byte_swap: false, alpha: Alpha::Keep }
    }
}

#[derive(Clone, Copy)]
pub enum Background<'a> {
    /// What the target holds there.
    Target,
    Image {
        image: Image<'a>,
        at: (i16, i16),
    },
}

/// `size` of `foreground` from `foreground_at`, laid over the background and
/// put at `at` of the target, which must not be rotated.
#[derive(Clone, Copy)]
pub struct Blend<'a> {
    pub background: Background<'a>,
    pub background_alpha: Alpha,
    pub foreground: Image<'a>,
    pub foreground_at: (i16, i16),
    pub foreground_alpha: Alpha,
    /// Of a foreground in `A8`. Its alpha is not used.
    pub color: Color,
    pub size: (i16, i16),
    pub at: (i16, i16),
}

impl<'a> Blend<'a> {
    /// All of `foreground` over what the target holds at `at`.
    pub fn new(foreground: Image<'a>, at: (i16, i16)) -> Self {
        Self {
            background: Background::Target,
            background_alpha: Alpha::Keep,
            foreground,
            foreground_at: (0, 0),
            foreground_alpha: Alpha::Keep,
            color: Color::rgb(0, 0, 0),
            size: (foreground.width() as i16, foreground.height() as i16),
            at,
        }
    }
}

/// `rect` of the logical picture of the target in `color`, whose alpha is
/// stored rather than blended.
#[derive(Clone, Copy)]
pub struct Fill {
    pub rect: Rect,
    pub color: Color,
}

/// `block` of a picture in memory, as it is stored.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Region {
    pub ptr: *const u8,
    pub stride: usize,
    pub height: u16,
    pub format: ImageFormat,
    pub yuv: Yuv,
    pub block: Rect,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Source {
    pub region: Region,
    pub rgb_swap: bool,
    pub byte_swap: bool,
    pub alpha: Alpha,
}

/// Checked, and in stored coordinates.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Operation {
    Transform {
        source: Source,
        target: Region,
        /// In sixteenths.
        scale_x: u32,
        scale_y: u32,
        rotation: Rotation,
        mirror_x: bool,
        mirror_y: bool,
    },
    Blend {
        background: Source,
        foreground: Source,
        color: Color,
        target: Region,
    },
    Fill {
        target: Region,
        color: Color,
    },
}

/// A `Target` that can be made again in interrupt context.
#[derive(Clone, Copy)]
pub(crate) struct RawTarget {
    ptr: NonNull<u8>,
    len: usize,
    format: ImageFormat,
    size: Size,
    stride: usize,
    rotation: Rotation,
    area: Rect,
}

unsafe impl Send for RawTarget {}

impl RawTarget {
    pub fn new(target: &mut Target<'_>) -> Option<Self> {
        Some(Self {
            ptr: NonNull::new(target.as_ptr())?,
            len: target.len(),
            format: target.format(),
            size: target.size(),
            stride: target.stride(),
            rotation: target.rotation(),
            area: target.area(),
        })
    }

    /// The target must be borrowed for as long.
    pub unsafe fn target(&self) -> Option<Target<'static>> {
        unsafe { Target::from_raw(self.ptr, self.len, self.format, self.size, self.stride) }?.rotated(self.rotation).crop(self.area)
    }
}

pub(crate) fn picture_rect(width: u16, height: u16) -> Result<Rect> {
    let size = |v: u16| i16::try_from(v).map_err(|_| Error::InvalidArgument);
    Ok(Rect::new(0, 0, size(width)?, size(height)?))
}

fn source_region(image: &Image<'_>, block: Rect, yuv: Yuv) -> Result<Region> {
    if block.is_empty() || !picture_rect(image.width(), image.height())?.contains(&block) {
        return Err(Error::InvalidArgument);
    }
    Ok(Region { ptr: image.pixels().as_ptr(), stride: image.stride(), height: image.height(), format: image.format(), yuv, block })
}

/// Of `rect` of the logical picture.
pub(crate) fn target_region(target: &mut Target<'_>, rect: Rect, yuv: Yuv) -> Result<Region> {
    let block = target.stored_rect(rect).ok_or(Error::InvalidArgument)?;
    Ok(Region { ptr: target.as_ptr(), stride: target.stride(), height: target.size().height, format: target.format(), yuv, block })
}

/// What of `source` lands in the area of the target, or `None` if nothing does.
/// Also in interrupt context, where floating point is not allowed.
pub(crate) fn plan_transform(
    source: &Transform<'_>,
    placed: &Placed,
    target_yuv: Yuv,
    target: &mut Target<'_>,
) -> Result<Option<Operation>> {
    let image = &source.image;
    let Some(placed) = placed.clip(target.area(), 1, image.format() == ImageFormat::Yuv420) else { return Ok(None) };
    // The target turns what is already mirrored.
    let turned = target.rotation().swaps_axes();
    let (mirror_x, mirror_y) = if turned { (placed.mirror_y, placed.mirror_x) } else { (placed.mirror_x, placed.mirror_y) };
    Ok(Some(Operation::Transform {
        source: Source {
            region: source_region(image, placed.src, source.yuv)?,
            rgb_swap: source.rgb_swap,
            byte_swap: source.byte_swap,
            alpha: source.alpha,
        },
        target: target_region(target, placed.landed(), target_yuv)?,
        scale_x: placed.scale_x,
        scale_y: placed.scale_y,
        rotation: turn_further(placed.rotation, target.rotation()),
        mirror_x,
        mirror_y,
    }))
}

fn plan_blend(op: &Blend<'_>, target: &mut Target<'_>) -> Result<Operation> {
    if target.rotation() != Rotation::R0 {
        return Err(Error::Unsupported);
    }
    let block = |(x, y): (i16, i16)| Rect::new(x, y, op.size.0, op.size.1);
    let plain = |region: Region, alpha: Alpha| Source { region, rgb_swap: false, byte_swap: false, alpha };
    let foreground = source_region(&op.foreground, block(op.foreground_at), Yuv::default())?;
    let target = target_region(target, block(op.at), Yuv::default())?;
    let background = match op.background {
        Background::Target => target,
        Background::Image { image, at } => source_region(&image, block(at), Yuv::default())?,
    };
    Ok(Operation::Blend {
        background: plain(background, op.background_alpha),
        foreground: plain(foreground, op.foreground_alpha),
        color: op.color,
        target,
    })
}

fn plan_fill(op: &Fill, target: &mut Target<'_>) -> Result<Operation> {
    Ok(Operation::Fill { target: target_region(target, op.rect, Yuv::default())?, color: op.color })
}

/// Where an operation waits for its turn, so that nothing is allocated. It
/// serves one job at a time.
pub struct Slot(backend::Slot);

impl Slot {
    pub const fn new() -> Self {
        Self(backend::Slot::new())
    }
}

impl Default for Slot {
    fn default() -> Self {
        Self::new()
    }
}

/// An operation that is queued or runs. Await it, or `wait` for it. Dropping it
/// blocks until the hardware is done with the pixels. It must not be leaked, as
/// by `mem::forget`: the hardware would go on with memory that is not its own.
#[must_use = "dropping a job waits for it and loses its result"]
pub struct Job<'a> {
    /// `None` if there is nothing to do.
    inner: Option<backend::Job>,
    _borrow: PhantomData<&'a mut ()>,
}

impl Job<'_> {
    /// Blocks the thread, for one that has no executor.
    pub fn wait(self) -> Result<()> {
        executor::block_on(self)
    }
}

impl Future for Job<'_> {
    type Output = Result<()>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        match &mut self.inner {
            Some(job) => Pin::new(job).poll(cx),
            None => Poll::Ready(Ok(())),
        }
    }
}

/// Lays a picture into `target`. If nothing of it lands there, the job is done
/// at once.
pub fn transform<'a>(op: &Transform<'a>, target: &'a mut Target<'_>, slot: &'a mut Slot) -> Result<Job<'a>> {
    let placed = Placed::new(&op.placement, picture_rect(op.image.width(), op.image.height())?)?;
    match plan_transform(op, &placed, op.placement.yuv, target)? {
        Some(operation) => submit(&operation, slot),
        None => Ok(Job { inner: None, _borrow: PhantomData }),
    }
}

pub fn blend<'a>(op: &Blend<'a>, target: &'a mut Target<'_>, slot: &'a mut Slot) -> Result<Job<'a>> {
    submit(&plan_blend(op, target)?, slot)
}

pub fn fill<'a>(op: &Fill, target: &'a mut Target<'_>, slot: &'a mut Slot) -> Result<Job<'a>> {
    submit(&plan_fill(op, target)?, slot)
}

fn submit<'a>(operation: &Operation, slot: &'a mut Slot) -> Result<Job<'a>> {
    Ok(Job { inner: Some(unsafe { backend::submit(operation, &mut slot.0) }?), _borrow: PhantomData })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn planned(placement: Placement, rotation: Rotation, area: Option<Rect>) -> Result<Option<Operation>> {
        let pixels = [0u8; 6 * 4 * 2];
        let mut out = [0u8; 10 * 8 * 2];
        let image = Image::from_pixels(ImageFormat::Rgb565, 6, 4, 6, &pixels);
        let mut target = Target::new(&mut out, ImageFormat::Rgb565, Size::new(10, 8), 10).unwrap().rotated(rotation);
        if let Some(area) = area {
            target = target.crop(area).unwrap();
        }
        let placed = Placed::new(&placement, picture_rect(6, 4)?)?;
        plan_transform(&Transform::new(image, placement), &placed, Yuv::default(), &mut target)
    }

    #[test]
    fn a_turned_target_turns_what_lands_on_it() {
        let placement = Placement { rotation: Rotation::R270, mirror_x: true, ..Placement::at(1, 2) };
        let Ok(Some(Operation::Transform { source, target, rotation, mirror_x, mirror_y, .. })) =
            planned(placement, Rotation::R90, None)
        else {
            panic!()
        };
        assert_eq!((rotation, mirror_x, mirror_y), (Rotation::R0, false, true));
        assert_eq!(source.region.block, Rect::new(0, 0, 6, 4));
        assert_eq!(target.block, Rect::new(2, 3, 6, 4));
    }

    #[test]
    fn what_leaves_the_area_is_cut_off() {
        let area = Some(Rect::new(4, 0, 4, 3));
        let Ok(Some(Operation::Transform { source, target, .. })) = planned(Placement::at(1, 1), Rotation::R0, area) else {
            panic!()
        };
        assert_eq!(source.region.block, Rect::new(3, 0, 3, 2));
        assert_eq!(target.block, Rect::new(4, 1, 3, 2));
        assert!(matches!(planned(Placement::at(-6, 0), Rotation::R0, None), Ok(None)));
    }

    #[test]
    fn blends_do_not_turn() {
        let mask = [0u8; 4];
        let mut out = [0u8; 4 * 2];
        let op = Blend::new(Image::from_pixels(ImageFormat::A8, 2, 2, 2, &mask), (0, 0));
        let mut target = Target::new(&mut out, ImageFormat::Rgb565, Size::new(2, 2), 2).unwrap();
        assert!(plan_blend(&op, &mut target).is_ok());
        let outside = Blend { at: (1, 0), ..op };
        assert_eq!(plan_blend(&outside, &mut target).err(), Some(Error::InvalidArgument));
        assert_eq!(plan_blend(&op, &mut target.rotated(Rotation::R180)).err(), Some(Error::Unsupported));
    }

    #[test]
    fn a_fill_covers_its_rect_on_a_turned_target() {
        let mut out = [0u8; 2 * 3 * 2];
        let mut target = Target::new(&mut out, ImageFormat::Rgb565, Size::new(2, 3), 2).unwrap().rotated(Rotation::R90);
        let op = Fill { rect: Rect::new(0, 0, 1, 2), color: Color::rgb(255, 255, 255) };
        let Ok(Operation::Fill { target, .. }) = plan_fill(&op, &mut target) else { panic!() };
        assert_eq!(target.block, Rect::new(0, 2, 2, 1));
    }
}
