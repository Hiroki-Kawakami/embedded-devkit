/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::task::Waker;

use devkit::device::audio::{Channels, Sample, Samples};
use devkit::executor::block_on;
use devkit::hal::i2s::{Ring, Transmitter};

use super::*;
use crate::tests::{BUFFER, Call, Calls, FakeBus, start};

/// Its input `n` is in slot `3 - n`.
struct FakeAdc(Calls);

impl FakeAdc {
    fn call(&self, call: Call) -> Result<()> {
        self.0.lock().unwrap().push(call);
        Ok(())
    }
}

impl InputCodec for FakeAdc {
    fn formats(&self) -> FormatRange {
        let channels = Channels::MONO | Channels::STEREO | Channels::of(3);
        FormatRange { rates: 8000..=96_000, samples: Samples::S16, channels }
    }

    fn slots(&self) -> u8 {
        4
    }

    fn slot(&self, input: u8) -> Option<u8> {
        3u8.checked_sub(input)
    }

    fn gain(&self) -> Option<Gain> {
        Some(Gain { min_db: 0.0, max_db: 30.0, step_db: 1.0, fades: false })
    }

    async fn power_on(&self) -> Result<()> {
        self.call(Call::PowerOn)
    }

    async fn configure(&self, _: &Format, inputs: &Inputs) -> Result<()> {
        self.call(Call::Record(inputs.as_slice().iter().map(|input| (input.number, input.gain_db)).collect()))
    }

    async fn enable_input(&self) -> Result<()> {
        self.call(Call::EnableInput)
    }

    async fn disable_input(&self) -> Result<()> {
        self.call(Call::DisableInput)
    }

    async fn power_off(&self) -> Result<()> {
        self.call(Call::PowerOff)
    }

    async fn set_gain(&self, input: u8, db: f32) -> Result<()> {
        self.call(Call::InputGain(input, db))
    }
}

struct Recorder {
    audio: I2sAudioInput<FakeBus, FakeAdc>,
    bus: Arc<SharedBus<FakeBus>>,
    fake: FakeBus,
}

fn recorder() -> Recorder {
    start();
    let fake = FakeBus::default();
    let bus = SharedBus::new(fake.clone());
    let codec = FakeAdc(fake.calls.clone());
    let audio = I2sAudioInput::new(Receiver::new(&bus, ()).unwrap(), codec, BUFFER).unwrap();
    Recorder { audio, bus, fake }
}

fn recording(rate: u32) -> Format {
    Format { rate, sample: Sample::S16, channels: 3 }
}

fn inputs() -> Inputs {
    let mut inputs = Inputs::default();
    inputs.add(0, 12.0);
    inputs.add(2, 12.0);
    inputs.add(1, 3.0);
    inputs
}

#[test]
fn recording_goes_through_the_steps_in_order() {
    let recorder = recorder();
    assert_eq!(recorder.audio.formats().rates, 8000..=48_000);
    block_on(async {
        recorder.audio.open(&recording(48_000), &inputs()).await.unwrap();
        assert_eq!(recorder.audio.clock_rate(), Some(48_000));
        recorder.audio.set_gain(1, 20.0).await.unwrap();
        assert_eq!(recorder.audio.set_gain(3, 20.0).await, Err(Error::InvalidArgument));
        recorder.audio.close().await.unwrap();
    });
    assert_eq!(recorder.audio.clock_rate(), None);
    assert_eq!(*recorder.fake.calls.lock().unwrap(), [
        Call::PowerOn,
        Call::Record(std::vec![(0, 12.0), (2, 12.0), (1, 3.0)]),
        Call::Clock(48_000),
        Call::Receive(4, 240 * 8),
        Call::EnableInput,
        Call::InputGain(2, 20.0),
        Call::DisableInput,
        Call::StopReceiving,
        Call::StopClock,
        Call::PowerOff,
    ]);
}

#[test]
fn channels_are_the_slots_of_their_inputs() {
    let recorder = recorder();
    let mut cx = Context::from_waker(Waker::noop());
    let mut data = [0; 12];
    assert_eq!(recorder.audio.poll_read(&mut cx, &mut data), Poll::Ready(Err(Error::InvalidArgument)));
    block_on(recorder.audio.open(&recording(8000), &inputs())).unwrap();
    assert_eq!(recorder.audio.poll_read(&mut cx, &mut data), Poll::Pending);
    let ring = recorder.fake.received.lock().unwrap().clone().unwrap();
    for sample in 0..ring.block_bytes() / 2 {
        unsafe { (ring.address() as *mut u16).add(sample).write(sample as u16) };
    }
    ring.filled(0);
    assert_eq!(recorder.audio.poll_read(&mut cx, &mut data), Poll::Ready(Ok(12)));
    assert_eq!(data.as_chunks::<2>().0.iter().map(|&s| u16::from_ne_bytes(s)).collect::<Vec<_>>(), [3, 1, 2, 7, 5, 6]);
    block_on(recorder.audio.close()).unwrap();
}

#[test]
fn a_line_at_another_rate_has_the_clocks() {
    let recorder = recorder();
    let mut line = Transmitter::new(&recorder.bus, ()).unwrap();
    let ring = Ring::new(&i2s::Format { rate: 44_100, bits: 16, channels: 2 }, 32, 2).unwrap();
    line.start(&Arc::new(ring)).unwrap();
    assert_eq!(block_on(recorder.audio.open(&recording(48_000), &inputs())), Err(Error::InUse));
    block_on(recorder.audio.close()).unwrap();
    assert_eq!(recorder.audio.clock_rate(), Some(44_100));
    block_on(recorder.audio.open(&recording(44_100), &inputs())).unwrap();
    block_on(recorder.audio.close()).unwrap();
}

#[test]
fn unknown_inputs_are_an_error() {
    let recorder = recorder();
    let mut inputs = Inputs::default();
    inputs.add(4, 0.0);
    let format = Format { channels: 1, ..recording(48_000) };
    assert_eq!(block_on(recorder.audio.open(&format, &inputs)), Err(Error::InvalidArgument));
    assert!(recorder.fake.calls.lock().unwrap().is_empty());
}
