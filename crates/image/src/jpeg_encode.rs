/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;

use devkit::Zeroable;
use devkit::heap::Caps;

use crate::jpeg_code::{Coder, Input, STAGING_BYTES, Shape, Tables};
use crate::mem::{Buffer, buffer, internal_buffer, state};
use crate::stream::Sink;
use crate::{Encoder, Error, ImageFormat, ImageInfo, Result};

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Subsampling {
    /// 4:2:0 for color.
    #[default]
    Default,
    S444,
    S422,
    S420,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct JpegOptions {
    /// 1..=100; 0 means 75.
    pub quality: u8,
    /// Ignored for gray.
    pub subsampling: Subsampling,
    pub caps: Option<Caps>,
}

/// Worst-case encoded size: header plus 2 bytes per sample, for very low quality.
pub const fn jpeg_buffer_upper_bound(w: u16, h: u16, format: ImageFormat) -> usize {
    let n = if matches!(format, ImageFormat::L8) { 1 } else { 3 };
    w as usize * h as usize * n * 2 + 1024
}

unsafe impl Zeroable for Tables {}

/// Baseline JPEG with the Annex K tables. A sink's error is sticky.
pub struct JpegEncoder<S: Sink> {
    coder: Coder<Box<Tables, Caps>, Buffer<i16>, Buffer>,
    out: Out<S>,
    info: ImageInfo,
}

struct Out<S> {
    sink: S,
    failed: Option<Error>,
}

impl<S: Sink> Out<S> {
    fn write(&mut self, data: &[u8]) -> bool {
        self.failed = self.sink.write(data).err();
        self.failed.is_none()
    }

    fn check(&self) -> Result<()> {
        self.failed.map_or(Ok(()), Err)
    }
}

impl<S: Sink> JpegEncoder<S> {
    /// Writes the headers to `sink`.
    pub fn new(width: u16, height: u16, format: ImageFormat, options: &JpegOptions, sink: S) -> Result<Self> {
        if width == 0 || height == 0 {
            return Err(Error::InvalidArgument);
        }
        let input = match format {
            ImageFormat::L8 => Input::Gray,
            ImageFormat::Rgb888 => Input::Rgb888,
            ImageFormat::Bgr888 => Input::Bgr888,
            ImageFormat::Rgb565 => Input::Rgb565,
            _ => return Err(Error::Unsupported),
        };
        let subsampling = match (input, options.subsampling) {
            (Input::Gray, _) | (_, Subsampling::S444) => (1, 1),
            (_, Subsampling::S422) => (2, 1),
            _ => (2, 2),
        };
        let shape = Shape { width: usize::from(width), height: usize::from(height), input, subsampling };
        let quality = if options.quality == 0 { 75 } else { options.quality };
        let blocks = buffer(shape.blocks_len(), options.caps)?;
        let mut out = Out { sink, failed: None };
        let staging = internal_buffer(STAGING_BYTES)?;
        let coder = Coder::new(&shape, quality, state()?, blocks, staging, &mut |data| out.write(data));
        out.check()?;
        Ok(Self { coder, out, info: ImageInfo { width, height, format } })
    }
}

impl<S: Sink> Encoder for JpegEncoder<S> {
    /// Bytes written, and the sink back.
    type Output = (usize, S);

    fn info(&self) -> ImageInfo {
        self.info
    }

    fn push_row(&mut self, row: &[u8]) -> Result<()> {
        if row.len() < self.info.row_bytes() {
            return Err(Error::InvalidArgument);
        }
        if self.coder.rows_left() == 0 {
            return Err(Error::InvalidState);
        }
        self.coder.push_row(&mut |data| self.out.write(data), row);
        self.out.check()
    }

    fn finish(mut self) -> Result<(usize, S)> {
        if self.coder.rows_left() != 0 {
            return Err(Error::InvalidState);
        }
        let written = self.coder.finish(&mut |data| self.out.write(data));
        self.out.check()?;
        Ok((written, self.out.sink))
    }
}
