/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The blitter of the virtual SoC. It decodes no JPEG files.
 */

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};

use devkit::hal;
use devkit_gfx::{Color, ImageFormat, Rotation};
use soc::blitter;

use crate::error::{Error, Result};
use crate::operation::{Alpha, Operation, Region, Source};

#[path = "none.rs"]
mod none;

pub use blitter::Slot;
pub use none::{Decoding, Rendering, init_decoder, release_strip};

impl From<hal::Error> for Error {
    fn from(error: hal::Error) -> Self {
        match error {
            hal::Error::InvalidArgument => Self::InvalidArgument,
            hal::Error::Unsupported => Self::Unsupported,
            _ => Self::Failed,
        }
    }
}

fn picture(region: &Region) -> Result<blitter::Picture> {
    let format = match region.format {
        ImageFormat::Argb8888 => blitter::Format::Argb8888,
        ImageFormat::Rgb888 => blitter::Format::Rgb888,
        ImageFormat::Bgr888 => blitter::Format::Bgr888,
        ImageFormat::Rgb565 => blitter::Format::Rgb565,
        ImageFormat::A8 => blitter::Format::A8,
        _ => return Err(Error::Unsupported),
    };
    let block = region.block;
    let pitch = region.format.row_bytes(region.stride);
    Ok(blitter::Picture {
        address: region.ptr.expose_provenance() + block.y as usize * pitch + region.format.row_bytes(block.x as usize),
        pitch,
        width: block.w as u32,
        height: block.h as u32,
        format,
    })
}

fn source(source: &Source) -> Result<blitter::Source> {
    Ok(blitter::Source {
        picture: picture(&source.region)?,
        rgb_swap: source.rgb_swap,
        byte_swap: source.byte_swap,
        alpha: match source.alpha {
            Alpha::Keep => blitter::Alpha::Keep,
            Alpha::Fixed(alpha) => blitter::Alpha::Fixed(alpha),
            Alpha::Scale(scale) => blitter::Alpha::Scale(scale),
            Alpha::Invert => blitter::Alpha::Invert,
        },
    })
}

fn argb(Color { r, g, b, a }: Color) -> [u8; 4] {
    [a, r, g, b]
}

fn operation(operation: &Operation) -> Result<blitter::Operation> {
    Ok(match operation {
        Operation::Transform { source: from, target, scale_x, scale_y, rotation, mirror_x, mirror_y } => {
            blitter::Operation::Transform {
                source: source(from)?,
                target: picture(target)?,
                scale_x: *scale_x,
                scale_y: *scale_y,
                quarter_turns: match rotation {
                    Rotation::R0 => 0,
                    Rotation::R90 => 1,
                    Rotation::R180 => 2,
                    Rotation::R270 => 3,
                },
                mirror_x: *mirror_x,
                mirror_y: *mirror_y,
            }
        }
        Operation::Blend { background, foreground, color, target } => blitter::Operation::Blend {
            background: source(background)?,
            foreground: source(foreground)?,
            color: argb(*color),
            target: picture(target)?,
        },
        Operation::Fill { target, color } => blitter::Operation::Fill { target: picture(target)?, color: argb(*color) },
    })
}

pub struct Job(blitter::Job);

impl Future for Job {
    type Output = Result<()>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut self.0).poll(cx).map_err(Error::from)
    }
}

pub unsafe fn submit(op: &Operation, slot: *mut Slot) -> Result<Job> {
    Ok(Job(unsafe { blitter::submit(&operation(op)?, slot) }?))
}
