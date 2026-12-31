/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The bus that the tests of outputs and inputs use.
 */

use std::sync::{Arc, Mutex, Once};

use devkit::device::audio::Outputs;
use devkit::hal::i2s::{Bus, Formats, ReceiveBus, ReceiveRing, Ring};
use devkit::heap::{Caps, HeapRegion, add_region};

use super::*;

#[derive(Clone, PartialEq, Debug)]
pub enum Call {
    PowerOn,
    Configure(u32),
    Clock(u32),
    Send(usize, usize),
    Enable,
    Outputs(Outputs),
    Gain(f32),
    Mute(bool),
    Disable,
    StopSending,
    StopClock,
    PowerOff,
    Record(Vec<(u8, f32)>),
    Receive(u8, usize),
    EnableInput,
    DisableInput,
    StopReceiving,
    InputGain(u8, f32),
}

pub type Calls = Arc<Mutex<Vec<Call>>>;

#[derive(Clone, Default)]
pub struct FakeBus {
    pub calls: Calls,
    pub ring: Arc<Mutex<Option<Arc<Ring>>>>,
    pub received: Arc<Mutex<Option<Arc<ReceiveRing>>>>,
}

impl Bus for FakeBus {
    type Line = ();
    type Output = ();

    fn formats(&self) -> Formats {
        Formats { rates: 4000..=48_000, bits: &[16, 24], channels: &[1, 2] }
    }

    fn attach(&mut self, _line: ()) -> hal::Result<()> {
        Ok(())
    }

    fn start_clock(&mut self, rate: u32) -> hal::Result<()> {
        self.calls.lock().unwrap().push(Call::Clock(rate));
        Ok(())
    }

    fn stop_clock(&mut self) {
        self.calls.lock().unwrap().push(Call::StopClock);
    }

    fn start(&mut self, _output: &mut (), ring: Arc<Ring>) -> hal::Result<()> {
        self.calls.lock().unwrap().push(Call::Send(ring.blocks(), ring.block_bytes()));
        *self.ring.lock().unwrap() = Some(ring);
        Ok(())
    }

    fn stop(&mut self, _output: &mut ()) {
        *self.ring.lock().unwrap() = None;
        self.calls.lock().unwrap().push(Call::StopSending);
    }
}

impl ReceiveBus for FakeBus {
    type Input = ();

    fn receive_formats(&self) -> Formats {
        Formats { bits: &[16], channels: &[2, 4], ..self.formats() }
    }

    fn attach_input(&mut self, _line: ()) -> hal::Result<()> {
        Ok(())
    }

    fn start_input(&mut self, _input: &mut (), ring: Arc<ReceiveRing>) -> hal::Result<()> {
        self.calls.lock().unwrap().push(Call::Receive(ring.format().channels, ring.block_bytes()));
        *self.received.lock().unwrap() = Some(ring);
        Ok(())
    }

    fn stop_input(&mut self, _input: &mut ()) {
        *self.received.lock().unwrap() = None;
        self.calls.lock().unwrap().push(Call::StopReceiving);
    }
}

pub const BUFFER: Buffer = Buffer { block: Duration::from_millis(5), blocks: 4 };

pub fn start() {
    static START: Once = Once::new();
    START.call_once(|| {
        let memory = std::vec![0u64; (64 << 10) / 8].leak();
        let region = HeapRegion {
            start: memory.as_mut_ptr().cast(),
            len: size_of_val(memory),
            caps: Caps::DEFAULT | Caps::INTERNAL | Caps::DMA,
            cache_line: 1,
        };
        unsafe { add_region(region) }.unwrap();
        devkit::device::start().unwrap();
    });
}
