/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The PPA and the JPEG codec of the ESP32-P4.
 */

use alloc::boxed::Box;
use core::cell::UnsafeCell;
use core::future::Future;
use core::pin::Pin;
use core::ptr;
use core::task::{Context, Poll};

use devkit::hal;
use devkit_gfx::{Color, ImageFormat, Rect, Rotation};
use soc::{jpeg, ppa};

use crate::decoder::{Frame, Laying, MAX_BUFFERS, Output};
use crate::error::{Error, Result};
use crate::header::Sampling;
use crate::operation::{Alpha, Operation, Region, Source, Yuv, YuvRange, YuvStandard};

pub use ppa::Slot;

const _: () = assert!(MAX_BUFFERS == jpeg::MAX_BUFFERS && crate::BUFFER_ALIGN == jpeg::BUFFER_ALIGN);

impl From<hal::Error> for Error {
    fn from(error: hal::Error) -> Self {
        match error {
            hal::Error::InvalidArgument => Self::InvalidArgument,
            hal::Error::Unsupported => Self::Unsupported,
            hal::Error::Timeout => Self::TimedOut,
            _ => Self::Failed,
        }
    }
}

fn format(format: ImageFormat) -> Result<ppa::Format> {
    Ok(match format {
        ImageFormat::Argb8888 => ppa::Format::Argb8888,
        ImageFormat::Rgb888 => ppa::Format::Rgb888,
        ImageFormat::Bgr888 => ppa::Format::Bgr888,
        ImageFormat::Rgb565 => ppa::Format::Rgb565,
        ImageFormat::L8 => ppa::Format::L8,
        ImageFormat::A8 => ppa::Format::A8,
        ImageFormat::Yuv444 => ppa::Format::Yuv444,
        ImageFormat::Yuv420 => ppa::Format::Yuv420,
        _ => return Err(Error::Unsupported),
    })
}

fn yuv(yuv: Yuv) -> ppa::Yuv {
    ppa::Yuv { full_range: yuv.range == YuvRange::Full, bt709: yuv.standard == YuvStandard::Bt709 }
}

fn picture(region: &Region) -> Result<ppa::Picture> {
    Ok(ppa::Picture {
        address: region.ptr.expose_provenance(),
        stride: region.stride as u32,
        height: u32::from(region.height),
        format: format(region.format)?,
        yuv: yuv(region.yuv),
    })
}

fn block(Rect { x, y, w, h }: Rect) -> ppa::Block {
    ppa::Block { x: x as u32, y: y as u32, width: w as u32, height: h as u32 }
}

fn source(source: &Source) -> Result<ppa::Source> {
    Ok(ppa::Source {
        picture: picture(&source.region)?,
        block: block(source.region.block),
        rgb_swap: source.rgb_swap,
        byte_swap: source.byte_swap,
        alpha: match source.alpha {
            Alpha::Keep => ppa::Alpha::Keep,
            Alpha::Fixed(alpha) => ppa::Alpha::Fixed(alpha),
            Alpha::Scale(scale) => ppa::Alpha::Scale(scale),
            Alpha::Invert => ppa::Alpha::Invert,
        },
    })
}

fn operation(operation: &Operation) -> Result<ppa::Operation> {
    Ok(match operation {
        Operation::Transform { source: from, target, scale_x, scale_y, rotation, mirror_x, mirror_y } => {
            ppa::Operation::Srm(ppa::Srm {
                source: source(from)?,
                target: picture(target)?,
                block: block(target.block),
                scale_x: *scale_x,
                scale_y: *scale_y,
                rotation: match rotation {
                    Rotation::R0 => ppa::Rotation::R0,
                    Rotation::R90 => ppa::Rotation::R90,
                    Rotation::R180 => ppa::Rotation::R180,
                    Rotation::R270 => ppa::Rotation::R270,
                },
                mirror_x: *mirror_x,
                mirror_y: *mirror_y,
            })
        }
        Operation::Blend { background, foreground, color, target } => ppa::Operation::Blend(ppa::Blend {
            background: source(background)?,
            foreground: source(foreground)?,
            color: [color.r, color.g, color.b],
            target: picture(target)?,
            block: block(target.block),
        }),
        Operation::Fill { target, color: Color { r, g, b, a } } => {
            ppa::Operation::Fill(ppa::Fill { target: picture(target)?, block: block(target.block), color: [*a, *r, *g, *b] })
        }
    })
}

pub struct Job(ppa::Job);

impl Future for Job {
    type Output = Result<()>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut self.0).poll(cx).map_err(Error::from)
    }
}

pub unsafe fn submit(op: &Operation, slot: *mut Slot) -> Result<Job> {
    Ok(Job(unsafe { ppa::submit(&operation(op)?, slot) }?))
}

pub fn init_decoder() -> Result<()> {
    Ok(jpeg::init()?)
}

pub struct Decoding<'a>(jpeg::Decoding<'a>);

impl<'a> Decoding<'a> {
    pub unsafe fn new(frame: &Frame<'a>) -> Result<Self> {
        unsafe { Self::with(frame, None) }
    }

    unsafe fn with(frame: &Frame<'a>, on_strip: Option<jpeg::OnStrip>) -> Result<Self> {
        let (header, tables) = (&frame.header, frame.tables);
        let frame_of_codec = jpeg::Frame {
            tables: jpeg::Tables {
                components: tables.components.map(|c| jpeg::Component { id: c.id, h: c.h, v: c.v, quantization: c.quantization }),
                component_count: tables.component_count,
                quantization: &tables.quantization,
                huffman_bits: &tables.huffman_bits,
                huffman_values: &tables.huffman_values,
                restart_interval: tables.restart_interval,
            },
            sampling: match header.sampling {
                Sampling::Gray => jpeg::Sampling::Gray,
                Sampling::Yuv444 => jpeg::Sampling::Yuv444,
                Sampling::Yuv422 => jpeg::Sampling::Yuv422,
                Sampling::Yuv420 => jpeg::Sampling::Yuv420,
            },
            width: u32::from(header.padded_width),
            height: u32::from(header.padded_height),
            mcu_height: u32::from(header.mcu.1),
            format: format(frame.format)?,
            yuv: yuv(frame.yuv),
            data: frame.data,
            scan: header.scan,
            output: match frame.output {
                Output::Whole(pixels) => jpeg::Output::Whole(pixels.expose_provenance()),
                Output::Strips(layout) => jpeg::Output::Strips(jpeg::Strips {
                    buffers: layout.buffers.map(|buffer| buffer.expose_provenance()),
                    count: layout.count,
                    rows: u32::from(layout.rows),
                }),
            },
        };
        let inputs = jpeg::Inputs::new(frame.data.len())?;
        Ok(Self(unsafe { jpeg::Decoding::new(&frame_of_codec, inputs, on_strip, frame.timeout) }?))
    }

    pub async fn next(&mut self) -> Result<Option<u16>> {
        Ok(self.0.next().await?.map(|index| index as u16))
    }
}

pub fn release_strip(index: u16) {
    jpeg::release_strip(u32::from(index), true);
}

/// The operations of the strips, one for each buffer.
struct Chain {
    laying: Laying,
    lays: [Lay; MAX_BUFFERS],
}

struct Lay {
    slot: UnsafeCell<Slot>,
    strip: UnsafeCell<u16>,
}

unsafe impl Send for Lay {}
unsafe impl Sync for Lay {}

unsafe fn on_strip(chain: *const (), index: u32) {
    let chain = unsafe { &*chain.cast::<Chain>() };
    let lay = &chain.lays[index as usize % chain.laying.layout.count];
    unsafe { *lay.strip.get() = index as u16 };
    let queued = chain.laying.plan(index as u16).and_then(|op| {
        let Some(op) = op else { return Ok(false) };
        let hook = ppa::Hook { handler: on_laid, arg: ptr::from_ref(lay).cast() };
        unsafe { ppa::chain(&operation(&op)?, lay.slot.get(), hook) }?;
        Ok(true)
    });
    if queued != Ok(true) {
        jpeg::release_strip(index, queued.is_ok());
    }
}

unsafe fn on_laid(lay: *const (), done: bool) {
    let index = unsafe { *(*lay.cast::<Lay>()).strip.get() };
    jpeg::release_strip(u32::from(index), done);
}

pub struct Rendering<'a> {
    decoding: Decoding<'a>,
    chain: Box<Chain>,
}

impl<'a> Rendering<'a> {
    /// `landed` is all that is written of the target.
    pub unsafe fn new(frame: &Frame<'a>, laying: Laying, landed: &Region) -> Result<Self> {
        ppa::init()?;
        // Nobody could be told in an interrupt.
        for index in 0..laying.layout.strip_count {
            if let Some(op) = laying.plan(index)? {
                ppa::check(&operation(&op)?)?;
            }
        }
        let lay = || Lay { slot: UnsafeCell::new(Slot::new()), strip: UnsafeCell::new(0) };
        let chain = Box::try_new(Chain { laying, lays: [lay(), lay()] })?;
        let hook = jpeg::OnStrip { handler: on_strip, arg: (&raw const *chain).cast() };
        let decoding = unsafe { Decoding::with(frame, Some(hook)) }?;
        ppa::writeback_invalidate(&picture(landed)?, &block(landed.block));
        Ok(Self { decoding, chain })
    }

    pub async fn finish(&mut self) -> Result<()> {
        self.decoding.next().await.map(|_| ())
    }
}

impl Drop for Rendering<'_> {
    fn drop(&mut self) {
        self.decoding.0.stop();
        for lay in &self.chain.lays {
            unsafe { ppa::settle(lay.slot.get()) };
        }
    }
}
