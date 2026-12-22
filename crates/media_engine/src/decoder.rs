/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use core::future::Future;
use core::pin::Pin;
use core::slice;
use core::task::{Context, Poll};

use devkit::executor;
use devkit::heap::{self, Caps};
use devkit::time::Duration;
use devkit_gfx::{Image, ImageFormat, Rect, Rotation, Target};

use crate::backend;
use crate::error::{Error, Result};
use crate::header::{self, Header, Sampling, Tables};
use crate::operation::{Operation, RawTarget, Transform, Yuv, picture_rect, plan_transform, target_region};
use crate::placement::{Placed, Placement};

/// Of the memory that is decoded into.
pub const BUFFER_ALIGN: usize = 64;
const DEFAULT_TIMEOUT: Duration = Duration::from_millis(200);
/// The most rows of an MCU.
const STRIP_ROWS: usize = 16;
pub(crate) const MAX_BUFFERS: usize = 2;

/// Decodes baseline JPEG files.
pub struct Decoder {
    format: ImageFormat,
    yuv: Yuv,
    timeout: Duration,
    tables: Box<Tables, Caps>,
}

#[derive(Clone, Copy)]
pub(crate) struct StripLayout {
    pub buffers: [*mut u8; MAX_BUFFERS],
    pub count: usize,
    pub rows: u16,
    pub strip_count: u16,
}

unsafe impl Send for StripLayout {}

impl StripLayout {
    /// Shares the picture out between the buffers, of `usable` bytes each.
    fn new(header: &Header, row_bytes: usize, buffers: &mut [&mut [u8]]) -> Result<Self> {
        let aligned = buffers.iter().all(|b| b.as_ptr().addr().is_multiple_of(BUFFER_ALIGN));
        if buffers.is_empty() || buffers.len() > MAX_BUFFERS || !aligned {
            return Err(Error::InvalidArgument);
        }
        let height = usize::from(header.padded_height);
        let usable = buffers.iter().map(|b| b.len()).min().unwrap_or(0);
        let share = height.div_ceil(buffers.len()).next_multiple_of(STRIP_ROWS);
        let rows = (usable / row_bytes / STRIP_ROWS * STRIP_ROWS).min(share);
        if rows == 0 {
            return Err(Error::InvalidArgument);
        }
        let count = buffers.len();
        let mut pointers = [core::ptr::null_mut(); MAX_BUFFERS];
        for (pointer, buffer) in pointers.iter_mut().zip(buffers) {
            *pointer = buffer.as_mut_ptr();
        }
        Ok(Self { buffers: pointers, count, rows: rows as u16, strip_count: height.div_ceil(rows) as u16 })
    }

    pub fn buffer(&self, index: u16) -> *mut u8 {
        self.buffers[usize::from(index) % self.count]
    }

    /// The first row of a strip, and how many are written.
    pub fn rows_of(&self, index: u16, header: &Header) -> (u16, u16) {
        let y = index * self.rows;
        (y, self.rows.min(header.padded_height - y))
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Output {
    Whole(*mut u8),
    Strips(StripLayout),
}

pub(crate) struct Frame<'a> {
    pub header: Header,
    pub tables: &'a Tables,
    pub data: &'a [&'a [u8]],
    pub format: ImageFormat,
    pub yuv: Yuv,
    pub timeout: Duration,
    pub output: Output,
}

unsafe impl Send for Frame<'_> {}

/// Makes an operation of each strip, also in interrupt context.
#[derive(Clone, Copy)]
pub(crate) struct Laying {
    pub header: Header,
    pub layout: StripLayout,
    format: ImageFormat,
    placed: Placed,
    yuv: Yuv,
    target: RawTarget,
}

impl Laying {
    /// `None` if nothing of the strip lands in the target.
    pub fn plan(&self, index: u16) -> Result<Option<Operation>> {
        let (y, rows) = self.layout.rows_of(index, &self.header);
        let src = self.placed.src;
        let (top, bottom) = ((y as i16).max(src.y), ((y + rows) as i16).min(src.bottom()));
        if bottom <= top {
            return Ok(None);
        }
        let part = self.placed.part(Rect::new(src.x, top, src.w, bottom - top));
        let part = Placed { src: part.src.offset(0, -(y as i16)), ..part };
        let width = self.header.padded_width;
        let len = self.format.row_bytes(usize::from(width)) * usize::from(rows);
        let pixels = unsafe { slice::from_raw_parts(self.layout.buffer(index), len) };
        let image = Image::from_pixels(self.format, width, rows, usize::from(width), pixels);
        let mut target = unsafe { self.target.target() }.ok_or(Error::InvalidArgument)?;
        plan_transform(&Transform::new(image, Placement::default()), &part, self.yuv, &mut target)
    }
}

impl Decoder {
    /// Pictures in color decode to `Rgb565`, `Rgb888` or `Bgr888`, gray ones to
    /// `L8`. `yuv` is what the files hold: in full range and `Bt601`, by the
    /// JFIF standard.
    pub fn new(format: ImageFormat, yuv: Yuv) -> Result<Self> {
        if !matches!(format, ImageFormat::Rgb565 | ImageFormat::Rgb888 | ImageFormat::Bgr888 | ImageFormat::L8) {
            return Err(Error::Unsupported);
        }
        backend::init_decoder()?;
        Ok(Self { format, yuv, timeout: DEFAULT_TIMEOUT, tables: heap::zeroed_box(Caps::DEFAULT)? })
    }

    /// How long the hardware may go without progress, 200 ms at first. The time
    /// that a strip is held does not count.
    pub fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }

    fn header(&mut self, data: &[&[u8]]) -> Result<Header> {
        let header = header::read(data, Some(&mut self.tables))?;
        if (header.sampling == Sampling::Gray) != (self.format == ImageFormat::L8) {
            return Err(Error::Unsupported);
        }
        Ok(header)
    }

    fn frame<'a>(&'a self, header: Header, data: &'a [&'a [u8]], output: Output) -> Frame<'a> {
        Frame { header, tables: &self.tables, data, format: self.format, yuv: self.yuv, timeout: self.timeout, output }
    }

    fn row_bytes(&self, header: &Header) -> usize {
        self.format.row_bytes(usize::from(header.padded_width))
    }

    /// Decodes the whole picture to the top left of `target`, which has the
    /// format of the decoder, rows of `padded_width` pixels, at least
    /// `padded_height` of them, and no rotation. `data` is the file in as many
    /// pieces as it is held in.
    pub fn decode<'a>(
        &'a mut self,
        data: &'a [&'a [u8]],
        target: &'a mut Target<'_>,
    ) -> Result<Running<impl Future<Output = Result<()>> + Send + 'a>> {
        let header = self.header(data)?;
        let fits = target.format() == self.format
            && target.stride() == usize::from(header.padded_width)
            && target.size().height >= header.padded_height
            && target.rotation() == Rotation::R0
            && target.area() == picture_rect(target.size().width, target.size().height)?;
        if !fits || !target.as_ptr().addr().is_multiple_of(BUFFER_ALIGN) {
            return Err(Error::InvalidArgument);
        }
        let mut decoding = unsafe { backend::Decoding::new(&self.frame(header, data, Output::Whole(target.as_ptr()))) }?;
        Ok(Running(async move { decoding.next().await.map(|_| ()) }))
    }

    /// Decodes a picture in strips, through one or two buffers.
    pub fn strips<'a>(&'a mut self, data: &'a [&'a [u8]], buffers: &'a mut [&mut [u8]]) -> Result<Strips<'a>> {
        let header = self.header(data)?;
        let row_bytes = self.row_bytes(&header);
        let layout = StripLayout::new(&header, row_bytes, buffers)?;
        let decoding = unsafe { backend::Decoding::new(&self.frame(header, data, Output::Strips(layout))) }?;
        Ok(Strips { decoding, header, layout, format: self.format, row_bytes })
    }

    /// Decodes a picture through strips, as `strips` does, and lays each into
    /// `target` as soon as it is decoded. The edges of the strips have to land
    /// on whole rows.
    pub fn render<'a>(
        &'a mut self,
        data: &'a [&'a [u8]],
        buffers: &'a mut [&mut [u8]],
        placement: &Placement,
        target: &'a mut Target<'_>,
    ) -> Result<Running<impl Future<Output = Result<()>> + Send + 'a>> {
        let header = self.header(data)?;
        let layout = StripLayout::new(&header, self.row_bytes(&header), buffers)?;
        let placed = Placed::new(placement, picture_rect(header.width, header.height)?)?;
        let row_step = placed.row_step();
        check_edges(&placed, &layout)?;
        let rendering = match placed.clip(target.area(), row_step, false) {
            Some(placed) => {
                let landed = target_region(target, placed.landed(), placement.yuv)?;
                let raw = RawTarget::new(target).ok_or(Error::InvalidArgument)?;
                let laying = Laying { header, layout, format: self.format, placed, yuv: placement.yuv, target: raw };
                let frame = self.frame(header, data, Output::Strips(layout));
                Some(unsafe { backend::Rendering::new(&frame, laying, &landed) }?)
            }
            None => None,
        };
        Ok(Running(async move {
            match rendering {
                Some(mut rendering) => rendering.finish().await,
                None => Ok(()),
            }
        }))
    }
}

fn check_edges(placed: &Placed, layout: &StripLayout) -> Result<()> {
    let src = placed.src;
    let row_step = placed.row_step() as i16;
    let edges = (1..layout.strip_count).map(|n| (n * layout.rows) as i16);
    let whole = edges.filter(|&y| y > src.y && y < src.bottom()).all(|y| (y - src.y) % row_step == 0);
    if whole { Ok(()) } else { Err(Error::InvalidArgument) }
}

/// A picture that is decoded once this is awaited, or waited for. Dropping it
/// stops the hardware. It must not be leaked, as by `mem::forget`: the hardware
/// would go on with memory that is not its own.
#[must_use = "nothing is decoded until this is awaited or waited for"]
pub struct Running<F>(F);

impl<F: Future> Running<F> {
    /// Blocks the thread, for one that has no executor.
    pub fn wait(self) -> F::Output {
        executor::block_on(self.0)
    }
}

impl<F: Future> Future for Running<F> {
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        unsafe { self.map_unchecked_mut(|running| &mut running.0) }.poll(cx)
    }
}

/// A picture that is handed out in strips, from the top. As `Running`, it must
/// not be leaked.
pub struct Strips<'a> {
    decoding: backend::Decoding<'a>,
    header: Header,
    layout: StripLayout,
    format: ImageFormat,
    row_bytes: usize,
}

impl Strips<'_> {
    pub fn header(&self) -> &Header {
        &self.header
    }

    /// The rows of each strip, but maybe the last.
    pub fn strip_rows(&self) -> u16 {
        self.layout.rows
    }

    /// `None` after the last one.
    pub async fn next(&mut self) -> Result<Option<Strip<'_>>> {
        let index = self.decoding.next().await?;
        Ok(index.map(|index| self.strip(index)))
    }

    /// Blocks the thread, for one that has no executor.
    pub fn next_blocking(&mut self) -> Result<Option<Strip<'_>>> {
        executor::block_on(self.next())
    }

    fn strip(&self, index: u16) -> Strip<'_> {
        let (y, padded_rows) = self.layout.rows_of(index, &self.header);
        let len = self.row_bytes * usize::from(padded_rows);
        let pixels = unsafe { slice::from_raw_parts(self.layout.buffer(index).cast_const(), len) };
        let width = self.header.padded_width;
        Strip { index, y, header: &self.header, image: Image::from_pixels(self.format, width, padded_rows, usize::from(width), pixels) }
    }
}

/// Its buffer is not written until it is dropped. With two buffers, the next
/// strip is decoded meanwhile.
pub struct Strip<'a> {
    index: u16,
    y: u16,
    header: &'a Header,
    image: Image<'a>,
}

impl Strip<'_> {
    pub fn index(&self) -> u16 {
        self.index
    }

    /// Where it starts in the picture.
    pub fn y(&self) -> u16 {
        self.y
    }

    /// Without what pads the picture to whole MCUs.
    pub fn rows(&self) -> u16 {
        self.image.height().min(self.header.height.saturating_sub(self.y))
    }

    /// With what pads the picture to whole MCUs.
    pub fn image(&self) -> Image<'_> {
        self.image
    }
}

impl Drop for Strip<'_> {
    fn drop(&mut self) {
        backend::release_strip(self.index);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use devkit_gfx::Size;

    fn header(width: u16, height: u16) -> Header {
        Header {
            width,
            height,
            padded_width: width.next_multiple_of(16),
            padded_height: height.next_multiple_of(16),
            mcu: (16, 16),
            sampling: Sampling::Yuv420,
            scan: 0,
        }
    }

    #[repr(align(64))]
    struct Buffer([u8; 48 * 2 * 40]);

    fn layout(header: &Header, buffers: &mut [Buffer]) -> Result<StripLayout> {
        let mut buffers: Vec<&mut [u8]> = buffers.iter_mut().map(|b| &mut b.0[..]).collect();
        StripLayout::new(header, usize::from(header.padded_width) * 2, &mut buffers)
    }

    fn buffers<const N: usize>() -> [Buffer; N] {
        [const { Buffer([0; 48 * 2 * 40]) }; N]
    }

    #[test]
    fn strips_are_whole_mcus_and_no_more_than_a_share() {
        let l = layout(&header(48, 72), &mut buffers::<2>()).unwrap();
        assert_eq!((l.rows, l.strip_count), (32, 3));
        assert_eq!(l.rows_of(2, &header(48, 72)), (64, 16));
        let l = layout(&header(48, 24), &mut buffers::<2>()).unwrap();
        assert_eq!((l.rows, l.strip_count), (16, 2));
        assert!(layout(&header(320, 24), &mut buffers::<2>()).is_err());
        assert!(layout(&header(48, 24), &mut buffers::<0>()).is_err());
        assert!(layout(&header(48, 24), &mut buffers::<3>()).is_err());
    }

    #[test]
    fn strips_are_laid_side_by_side() {
        let header = header(48, 72);
        for rotation in [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270] {
            for (mirror_x, area) in [(false, Rect::new(0, 0, 80, 80)), (true, Rect::new(3, 4, 40, 30))] {
                let mut memory = buffers::<2>();
                let layout = layout(&header, &mut memory).unwrap();
                let mut out = vec![0u8; 80 * 80 * 2];
                let mut target = Target::new(&mut out, ImageFormat::Rgb565, Size::new(80, 80), 80).unwrap().crop(area).unwrap();
                let src_rect = Some(Rect::new(5, 8, 40, 60));
                let placement = Placement { src_rect, rotation, mirror_x, ..Placement::at(-10, 5) };
                let placed = Placed::new(&placement, picture_rect(48, 72).unwrap()).unwrap();
                let placed = placed.clip(area, placed.row_step(), false).unwrap();
                let raw = RawTarget::new(&mut target).unwrap();
                let format = ImageFormat::Rgb565;
                let laying = Laying { header, layout, format, placed, yuv: Yuv::default(), target: raw };
                let mut covered = Rect::default();
                let mut pixels = 0;
                for index in 0..layout.strip_count {
                    let Some(Operation::Transform { source, target, .. }) = laying.plan(index).unwrap() else { continue };
                    assert_eq!(source.region.ptr, layout.buffer(index).cast_const());
                    assert!(!covered.intersects(&target.block));
                    covered = covered.union(&target.block);
                    pixels += target.block.area();
                }
                assert_eq!((covered, pixels), (placed.landed(), placed.landed().area()), "{rotation:?} {mirror_x}");
            }
        }
    }

    #[test]
    fn edges_of_strips_have_to_land_on_whole_rows() {
        let mut memory = buffers::<1>();
        let layout = layout(&header(48, 72), &mut memory).unwrap();
        let edges = |y: i16| {
            let placement = Placement { src_rect: Some(Rect::new(0, y, 48, 40)), scale_y: 0.75, ..Placement::default() };
            check_edges(&Placed::new(&placement, picture_rect(48, 72).unwrap()).unwrap(), &layout)
        };
        assert_eq!(edges(1), Err(Error::InvalidArgument));
        assert_eq!(edges(4), Ok(()));
    }
}
