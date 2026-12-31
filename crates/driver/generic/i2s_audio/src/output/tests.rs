/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ops::RangeInclusive;
use std::task::Waker;

use devkit::device::audio::{AudioDevice, OutputRouting, OutputRoutingInfo, Outputs, Sample, Samples, Stream};
use devkit::executor::block_on;

use super::*;
use crate::tests::{BUFFER, Call, Calls, FakeBus, start};

struct FakeCodec {
    calls: Calls,
    rates: RangeInclusive<u32>,
}

impl FakeCodec {
    fn call(&self, call: Call) -> Result<()> {
        self.calls.lock().unwrap().push(call);
        Ok(())
    }
}

impl Codec for FakeCodec {
    fn formats(&self) -> FormatRange {
        let samples = Samples::S24 | Samples::S32;
        FormatRange { rates: self.rates.clone(), samples, channels: Channels::STEREO }
    }

    fn gain(&self) -> Option<Gain> {
        Some(Gain { min_db: -10.0, max_db: 0.0, step_db: 1.0, fades: false })
    }

    fn mute(&self) -> Option<Mute> {
        Some(Mute { fades: false })
    }

    async fn power_on(&self) -> Result<()> {
        self.call(Call::PowerOn)
    }

    async fn configure(&self, format: &Format) -> Result<()> {
        self.call(Call::Configure(format.rate))
    }

    async fn enable_output(&self) -> Result<()> {
        self.call(Call::Enable)
    }

    async fn disable_output(&self) -> Result<()> {
        self.call(Call::Disable)
    }

    async fn power_off(&self) -> Result<()> {
        self.call(Call::PowerOff)
    }

    async fn set_gain(&self, db: f32) -> Result<()> {
        self.call(Call::Gain(db))
    }

    async fn set_mute(&self, muted: bool) -> Result<()> {
        self.call(Call::Mute(muted))
    }
}

struct FakeRouting(Calls);

impl OutputRouting for FakeRouting {
    const INFO: OutputRoutingInfo = OutputRoutingInfo {
        outputs: Outputs::SPEAKER,
        detectable: Outputs::empty(),
        always_on: Outputs::empty(),
    };

    async fn set(&self, on: Outputs) -> Result<()> {
        self.0.lock().unwrap().push(Call::Outputs(on));
        Ok(())
    }
}

fn audio(rates: RangeInclusive<u32>) -> (Result<I2sAudio<FakeBus, FakeCodec>>, FakeBus) {
    start();
    let fake = FakeBus::default();
    let bus = SharedBus::new(fake.clone());
    let codec = FakeCodec { calls: fake.calls.clone(), rates };
    (I2sAudio::new(Transmitter::new(&bus, ()).unwrap(), codec, BUFFER), fake)
}

#[test]
fn it_can_do_what_all_parts_can() {
    let audio = audio(8000..=96_000).0.unwrap();
    let formats = FormatRange { rates: 8000..=48_000, samples: Samples::S24, channels: Channels::STEREO };
    assert_eq!(audio.formats(), [formats]);
    assert_eq!(audio.gain().unwrap().min_db, -10.0);
    assert!(audio.mute().is_some());
}

#[test]
fn parts_without_a_common_format_are_an_error() {
    assert_eq!(audio(88_200..=96_000).0.err(), Some(Error::InvalidArgument));
}

#[test]
fn a_stream_goes_through_the_steps_in_order() {
    let (audio, FakeBus { calls, .. }) = audio(8000..=48_000);
    let device = AudioDevice::register(audio.unwrap(), FakeRouting(calls.clone())).unwrap();
    let format = |rate| Format { rate, sample: Sample::S24, channels: 2 };
    let stream = Stream::new(&device, format(48_000)).unwrap();
    block_on(stream.set_gain(-3.0)).unwrap();
    block_on(stream.start()).unwrap();
    assert_eq!(*calls.lock().unwrap(), [
        Call::PowerOn,
        Call::Configure(48_000),
        Call::Clock(48_000),
        Call::Send(4, 240 * 6),
        Call::Enable,
        Call::Gain(-3.0),
        Call::Outputs(Outputs::SPEAKER),
        Call::Mute(false),
    ]);
    calls.lock().unwrap().clear();

    block_on(stream.set_format(format(44_100))).unwrap();
    assert_eq!(*calls.lock().unwrap(), [
        Call::Mute(true),
        Call::Disable,
        Call::StopSending,
        Call::StopClock,
        Call::Configure(44_100),
        Call::Clock(44_100),
        Call::Send(4, 224 * 6),
        Call::Enable,
        Call::Gain(-3.0),
        Call::Mute(false),
    ]);
    calls.lock().unwrap().clear();

    block_on(stream.stop()).unwrap();
    assert_eq!(*calls.lock().unwrap(), [
        Call::Mute(true),
        Call::Outputs(Outputs::empty()),
        Call::Disable,
        Call::StopSending,
        Call::StopClock,
        Call::PowerOff,
    ]);
    device.remove();
}

#[test]
fn writes_go_to_the_ring() {
    let (audio, fake) = audio(8000..=48_000);
    let audio = audio.unwrap();
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(audio.queued(), 0);
    assert_eq!(audio.poll_write(&mut cx, &[1; 6]), Poll::Ready(Err(Error::InvalidArgument)));
    block_on(audio.open(&Format { rate: 8000, sample: Sample::S24, channels: 2 })).unwrap();
    assert_eq!(audio.poll_write(&mut cx, &[1; 1000]), Poll::Ready(Ok(40 * 6)));
    assert_eq!(audio.poll_write(&mut cx, &[1; 6]), Poll::Pending);
    assert!(audio.queued() > 0);
    let playing = fake.ring.lock().unwrap().clone().unwrap();
    for block in 0..4 {
        playing.played(block);
    }
    block_on(audio.drain()).unwrap();
    assert_eq!(audio.queued(), 0);
    block_on(audio.close()).unwrap();
}
