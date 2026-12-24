/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The blitter: scales, turns, mirrors, blends and fills pictures.
 */

use core::future::Future;
use core::pin::Pin;
use core::ptr::{null_mut, with_exposed_provenance};
use core::task::{Context, Poll, Waker};

use devkit::hal::{self, Error};
use devkit::sync::{OnceLock, Spinlock};
use devkit::thread;
use devkit::time::Duration;

use crate::cores::barrier;
use crate::interrupt::Interrupt;
use crate::protocol::{
    BLIT_A8, BLIT_ALPHA_FIXED, BLIT_ALPHA_INVERT, BLIT_ALPHA_KEEP, BLIT_ALPHA_SCALE, BLIT_ARGB8888, BLIT_BGR888,
    BLIT_BLEND, BLIT_FILL, BLIT_OK, BLIT_RGB565, BLIT_RGB888, BLIT_SCALE_ONE, BLIT_TRANSFORM, BLITTER_INTERRUPT, Blit,
    BlitPicture,
};
use crate::regs::{BLITTER_DONE, BLITTER_SUBMIT};

pub const SCALE_ONE: u32 = BLIT_SCALE_ONE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Argb8888,
    Rgb888,
    Bgr888,
    Rgb565,
    /// Of sources only.
    A8,
}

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

/// A rectangle of pixels.
#[derive(Clone, Copy, Debug)]
pub struct Picture {
    /// The address of the first one.
    pub address: usize,
    /// Bytes from the start of a row to that of the next.
    pub pitch: usize,
    pub width: u32,
    pub height: u32,
    pub format: Format,
}

#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub picture: Picture,
    /// Exchanges red and blue.
    pub rgb_swap: bool,
    /// Reverses the bytes of each pixel, of `Argb8888` and `Rgb565` only.
    pub byte_swap: bool,
    pub alpha: Alpha,
}

/// Colors are alpha, red, green and blue.
#[derive(Clone, Copy, Debug)]
pub enum Operation {
    /// Scales `source`, turns it counter-clockwise, and then mirrors it.
    Transform {
        source: Source,
        /// Of the size that `source` comes to, rounded down.
        target: Picture,
        /// In units of 1 / `SCALE_ONE`.
        scale_x: u32,
        scale_y: u32,
        quarter_turns: u32,
        mirror_x: bool,
        mirror_y: bool,
    },
    /// Lays `foreground` over `background`, both of the size of `target`.
    Blend {
        /// May be `target`.
        background: Source,
        foreground: Source,
        /// Of a source in `A8`, without its alpha.
        color: [u8; 4],
        target: Picture,
    },
    Fill {
        target: Picture,
        color: [u8; 4],
    },
}

struct State {
    running: bool,
    waker: Option<Waker>,
}

/// Where an operation is kept until it is done.
#[repr(C)]
pub struct Slot {
    blit: Blit,
    state: Spinlock<State>,
}

const NO_PICTURE: BlitPicture = BlitPicture {
    pixels: 0,
    pitch: 0,
    width: 0,
    height: 0,
    format: BLIT_ARGB8888,
    rgb_swap: 0,
    byte_swap: 0,
    alpha_mode: BLIT_ALPHA_KEEP,
    alpha: 0,
};

const NO_BLIT: Blit = Blit {
    operation: 0,
    status: 0,
    target: NO_PICTURE,
    sources: [NO_PICTURE; 2],
    color: 0,
    scale_x: 0,
    scale_y: 0,
    turns: 0,
    mirror_x: 0,
    mirror_y: 0,
};

impl Slot {
    pub const fn new() -> Self {
        Self { blit: NO_BLIT, state: Spinlock::new(State { running: false, waker: None }) }
    }
}

impl Default for Slot {
    fn default() -> Self {
        Self::new()
    }
}

fn init() -> hal::Result<()> {
    static INTERRUPT: OnceLock<Interrupt> = OnceLock::new();
    INTERRUPT
        .get_or_try_init(|| {
            let interrupt = unsafe { Interrupt::new(BLITTER_INTERRUPT, None, finished, null_mut()) }?;
            interrupt.enable();
            Ok(interrupt)
        })
        .map(|_| ())
}

/// Queues `operation`. They run in the order they came.
///
/// # Safety
/// `slot` must not move, and the pictures must stay valid, until the job is
/// dropped. Until then, nothing else may access what it writes, nor write what
/// it reads. The job must not be leaked.
pub unsafe fn submit(operation: &Operation, slot: *mut Slot) -> hal::Result<Job> {
    init()?;
    let blit = blit(operation)?;
    unsafe { slot.write(Slot { blit, state: Spinlock::new(State { running: true, waker: None }) }) };
    barrier();
    BLITTER_SUBMIT.write_value(slot.expose_provenance() as u32);
    Ok(Job { slot })
}

/// An operation that is queued or runs. Dropping it waits until it is done.
pub struct Job {
    slot: *mut Slot,
}

unsafe impl Send for Job {}

impl Job {
    fn state(&self) -> &Spinlock<State> {
        unsafe { &(*self.slot).state }
    }
}

impl Future for Job {
    type Output = hal::Result<()>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<hal::Result<()>> {
        // Cloned and dropped outside the critical section.
        let mut waker = Some(cx.waker().clone());
        let running = self.state().with(|state| {
            if state.running {
                core::mem::swap(&mut state.waker, &mut waker);
            }
            state.running
        });
        drop(waker);
        if running {
            return Poll::Pending;
        }
        if unsafe { (&raw const (*self.slot).blit.status).read_volatile() } != BLIT_OK {
            devkit::error!("the blitter failed: are the pictures in memory?");
            return Poll::Ready(Err(Error::Bus));
        }
        Poll::Ready(Ok(()))
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        while self.state().with(|state| state.running) {
            thread::sleep(Duration::from_millis(1));
        }
    }
}

unsafe fn finished(_: *mut ()) {
    loop {
        let address = BLITTER_DONE.read() as usize;
        if address == 0 {
            return;
        }
        let slot = with_exposed_provenance::<Slot>(address);
        // The slot may be gone as soon as it does not run.
        let waker = unsafe { &(*slot).state }.with(|state| {
            state.running = false;
            state.waker.take()
        });
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

fn picture(picture: &Picture) -> hal::Result<BlitPicture> {
    if picture.address == 0 || picture.width == 0 || picture.height == 0 {
        return Err(Error::InvalidArgument);
    }
    Ok(BlitPicture {
        pixels: picture.address as u32,
        pitch: picture.pitch as u32,
        width: picture.width,
        height: picture.height,
        format: match picture.format {
            Format::Argb8888 => BLIT_ARGB8888,
            Format::Rgb888 => BLIT_RGB888,
            Format::Bgr888 => BLIT_BGR888,
            Format::Rgb565 => BLIT_RGB565,
            Format::A8 => BLIT_A8,
        },
        ..NO_PICTURE
    })
}

fn target(target: &Picture) -> hal::Result<BlitPicture> {
    if target.format == Format::A8 {
        return Err(Error::Unsupported);
    }
    picture(target)
}

fn source(source: &Source) -> hal::Result<BlitPicture> {
    let format = source.picture.format;
    if source.rgb_swap && format == Format::A8 || source.byte_swap && !matches!(format, Format::Argb8888 | Format::Rgb565) {
        return Err(Error::InvalidArgument);
    }
    let (alpha_mode, alpha) = match source.alpha {
        Alpha::Keep => (BLIT_ALPHA_KEEP, 0),
        Alpha::Fixed(alpha) => (BLIT_ALPHA_FIXED, alpha),
        Alpha::Scale(alpha) => (BLIT_ALPHA_SCALE, alpha),
        Alpha::Invert => (BLIT_ALPHA_INVERT, 0),
    };
    Ok(BlitPicture {
        rgb_swap: source.rgb_swap.into(),
        byte_swap: source.byte_swap.into(),
        alpha_mode,
        alpha: alpha.into(),
        ..picture(&source.picture)?
    })
}

fn blit(operation: &Operation) -> hal::Result<Blit> {
    Ok(match operation {
        Operation::Transform { source: from, target: to, scale_x, scale_y, quarter_turns, mirror_x, mirror_y } => {
            let scaled = |size: u32, scale: u32| (u64::from(size) * u64::from(scale) / u64::from(SCALE_ONE)) as u32;
            let size = (scaled(from.picture.width, *scale_x), scaled(from.picture.height, *scale_y));
            let turned = if quarter_turns.is_multiple_of(2) { size } else { (size.1, size.0) };
            if turned != (to.width, to.height) {
                return Err(Error::InvalidArgument);
            }
            Blit {
                operation: BLIT_TRANSFORM,
                target: target(to)?,
                sources: [source(from)?, NO_PICTURE],
                scale_x: *scale_x,
                scale_y: *scale_y,
                turns: *quarter_turns,
                mirror_x: (*mirror_x).into(),
                mirror_y: (*mirror_y).into(),
                ..NO_BLIT
            }
        }
        Operation::Blend { background, foreground, color, target: to } => {
            let size = |picture: &Picture| (picture.width, picture.height);
            if size(&background.picture) != size(to) || size(&foreground.picture) != size(to) {
                return Err(Error::InvalidArgument);
            }
            Blit {
                operation: BLIT_BLEND,
                target: target(to)?,
                sources: [source(background)?, source(foreground)?],
                color: u32::from_be_bytes(*color),
                ..NO_BLIT
            }
        }
        Operation::Fill { target: to, color } => {
            Blit { operation: BLIT_FILL, target: target(to)?, color: u32::from_be_bytes(*color), ..NO_BLIT }
        }
    })
}
