/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The audio output of the simulator: an I2S bus of one line, the codec on it,
 * and what is behind that.
 */

#![no_std]

extern crate alloc;

use alloc::sync::Arc;
use core::ops::RangeInclusive;
use core::ptr::null_mut;
use core::time::Duration;

use devkit::device::Result;
use devkit::device::audio::{Channels, Format, FormatRange, Gain, Jack, Mute, Outputs, Samples};
use devkit::executor::sleep;
use devkit::hal;
use devkit::hal::i2s::{Bus, Formats, Ring};
use devkit::reg::{R, RW, Reg, W};
use devkit::sync::{Signal, Spinlock};
use driver_i2s_audio::Codec;
use soc::interrupt::Interrupt;

mod protocol;

const RATES: RangeInclusive<u32> = 8000..=192_000;
const GAIN_RANGE: Gain = Gain { min_db: -96.0, max_db: 0.0, step_db: 0.5, fades: true };
const FADE_POLL: Duration = Duration::from_millis(1);

const fn reg<A>(offset: usize) -> Reg<u32, A> {
    unsafe { Reg::new(protocol::ADDRESS + offset) }
}

const ENABLE: Reg<u32, W> = reg(protocol::ENABLE);
const EVENTS: Reg<u32, RW> = reg(protocol::EVENTS);
const RATE: Reg<u32, W> = reg(protocol::RATE);
const BITS: Reg<u32, W> = reg(protocol::BITS);
const CHANNELS: Reg<u32, W> = reg(protocol::CHANNELS);
const BUFFER: Reg<u32, W> = reg(protocol::BUFFER);
const BLOCK_BYTES: Reg<u32, W> = reg(protocol::BLOCK_BYTES);
const BLOCKS: Reg<u32, W> = reg(protocol::BLOCKS);
const PLAY: Reg<u32, W> = reg(protocol::PLAY);
const PLAYED: Reg<u32, R> = reg(protocol::PLAYED);
const GAIN: Reg<u32, W> = reg(protocol::GAIN);
const MUTED: Reg<u32, W> = reg(protocol::MUTED);
const SILENT: Reg<u32, R> = reg(protocol::SILENT);
const OUTPUTS: Reg<u32, W> = reg(protocol::OUTPUTS);
const HEADPHONE: Reg<u32, R> = reg(protocol::HEADPHONE);

static PLAYING: Spinlock<Option<Arc<Ring>>> = Spinlock::new(None);
static HEADPHONE_CHANGED: Signal<()> = Signal::new();

/// The parts for `I2sAudio`, and for the routing of a board, which switches by
/// `set_outputs`.
pub struct SimAudio {
    pub bus: SimI2s,
    pub codec: SimCodec,
    pub detect: SimDetect,
}

impl SimAudio {
    /// `rates` are those of the codec. `InUse` if there is one already.
    pub fn new(rates: RangeInclusive<u32>) -> hal::Result<Self> {
        let interrupt = unsafe { Interrupt::new(protocol::INTERRUPT, None, something_happened, null_mut()) }?;
        ENABLE.write_value(1);
        interrupt.enable();
        let bus = SimI2s { line: Some(SimLine { _interrupt: interrupt }) };
        Ok(Self { bus, codec: SimCodec { rates }, detect: SimDetect })
    }
}

/// Turns on `on`, and all others off. The headphones are only heard while they
/// are in the jack.
pub fn set_outputs(on: Outputs) {
    let mut bits = 0;
    for (output, bit) in
        [(Outputs::SPEAKER, protocol::OUTPUT_SPEAKER), (Outputs::HEADPHONE, protocol::OUTPUT_HEADPHONE)]
    {
        if on.contains(output) {
            bits |= bit;
        }
    }
    OUTPUTS.write_value(bits);
}

pub struct SimI2s {
    line: Option<SimLine>,
}

pub struct SimLine {
    _interrupt: Interrupt,
}

impl Bus for SimI2s {
    type Line = ();
    type Output = SimLine;

    fn formats(&self) -> Formats {
        Formats { rates: RATES, bits: &[16, 24, 32], channels: &[1, 2] }
    }

    fn attach(&mut self, (): ()) -> hal::Result<SimLine> {
        self.line.take().ok_or(hal::Error::InUse)
    }

    fn start_clock(&mut self, _rate: u32) -> hal::Result<()> {
        Ok(())
    }

    fn stop_clock(&mut self) {}

    fn start(&mut self, _line: &mut SimLine, ring: Arc<Ring>) -> hal::Result<()> {
        let format = *ring.format();
        RATE.write_value(format.rate);
        BITS.write_value(format.bits.into());
        CHANNELS.write_value(format.channels.into());
        BUFFER.write_value(ring.address() as u32);
        BLOCK_BYTES.write_value(ring.block_bytes() as u32);
        BLOCKS.write_value(ring.blocks() as u32);
        PLAYING.with(|playing| {
            *playing = Some(ring);
            PLAY.write_value(1);
        });
        Ok(())
    }

    fn stop(&mut self, _line: &mut SimLine) {
        // Dropped outside the critical section.
        let _ring = PLAYING.with(|playing| {
            PLAY.write_value(0);
            playing.take()
        });
    }
}

pub struct SimCodec {
    rates: RangeInclusive<u32>,
}

impl Codec for SimCodec {
    fn formats(&self) -> FormatRange {
        FormatRange {
            rates: self.rates.clone(),
            samples: Samples::S16 | Samples::S24 | Samples::S32,
            channels: Channels::MONO | Channels::STEREO,
        }
    }

    fn gain(&self) -> Option<Gain> {
        Some(GAIN_RANGE)
    }

    fn mute(&self) -> Option<Mute> {
        Some(Mute { fades: true })
    }

    async fn power_on(&self) -> Result<()> {
        MUTED.write_value(1);
        Ok(())
    }

    async fn configure(&self, _format: &Format) -> Result<()> {
        Ok(())
    }

    async fn set_gain(&self, db: f32) -> Result<()> {
        GAIN.write_value(db.to_bits());
        Ok(())
    }

    async fn set_mute(&self, muted: bool) -> Result<()> {
        MUTED.write_value(muted.into());
        while muted && SILENT.read() == 0 {
            sleep(FADE_POLL).await;
        }
        Ok(())
    }
}

/// Tells whether the headphones are connected, for the `run` of an
/// `OutputRouting`.
pub struct SimDetect;

impl SimDetect {
    /// Does not return.
    pub async fn run(&self, jack: &Jack) {
        loop {
            jack.report(Outputs::HEADPHONE, HEADPHONE.read() != 0);
            HEADPHONE_CHANGED.wait_async().await;
        }
    }
}

unsafe fn something_happened(_: *mut ()) {
    let events = EVENTS.read();
    EVENTS.write_value(events);
    if events & protocol::EVENT_PLAYED != 0 {
        let playing = PLAYING.with(|playing| playing.as_ref().map(|ring| (ring.clone(), PLAYED.read())));
        if let Some((ring, block)) = playing
            && block != protocol::NO_BLOCK
        {
            ring.played(block as usize);
        }
    }
    if events & protocol::EVENT_HEADPHONE != 0 {
        HEADPHONE_CHANGED.signal(());
    }
}
