/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;
use std::task::{Context, Poll};

use devkit::device::audio::{Channels, FormatRange, Gain, InputDriver, InputRouting, InputRoutingInfo, Inputs, Samples};
use devkit::time::{Duration, Instant};

use super::*;
use crate::tests::devices;

const LEFT: Source = Source::MICROPHONE_LEFT;
const RIGHT: Source = Source::MICROPHONE_RIGHT;
const REFERENCE: Source = Source::REFERENCE;
const CONFIG: InputConfig<'_> =
    InputConfig { rate: 48_000, sample: audio::Sample::S16, sources: &[LEFT, REFERENCE] };

#[derive(Clone, PartialEq, Debug)]
enum Call {
    Open(std::vec::Vec<f32>),
    Close,
    Gain(u8, f32),
}

type Log = Arc<StdMutex<std::vec::Vec<Call>>>;

/// Records bytes that count up.
struct Fake {
    log: Log,
    next: StdMutex<u8>,
}

impl InputDriver for Fake {
    fn formats(&self) -> FormatRange {
        FormatRange { rates: 8_000..=96_000, samples: Samples::all(), channels: Channels::MONO | Channels::STEREO }
    }

    fn gain(&self) -> Option<Gain> {
        Some(Gain { min_db: 0.0, max_db: 36.0, step_db: 3.0, fades: false })
    }

    async fn open(&self, _: &audio::Format, inputs: &Inputs) -> device::Result<()> {
        self.log.lock().unwrap().push(Call::Open(inputs.as_slice().iter().map(|input| input.gain_db).collect()));
        *self.next.lock().unwrap() = 0;
        Ok(())
    }

    async fn close(&self) -> device::Result<()> {
        self.log.lock().unwrap().push(Call::Close);
        Ok(())
    }

    fn poll_read(&self, _: &mut Context<'_>, data: &mut [u8]) -> Poll<device::Result<usize>> {
        let mut next = self.next.lock().unwrap();
        for byte in &mut *data {
            *byte = *next;
            *next = next.wrapping_add(1);
        }
        Poll::Ready(Ok(data.len()))
    }

    fn lost(&self) -> u64 {
        0
    }

    async fn set_gain(&self, channel: u8, db: f32) -> device::Result<()> {
        self.log.lock().unwrap().push(Call::Gain(channel, db));
        Ok(())
    }
}

struct Room;

impl InputRouting for Room {
    const INFO: InputRoutingInfo = InputRoutingInfo { modes: &[&[LEFT, RIGHT, REFERENCE]] };

    async fn open(&self, config: &InputConfig<'_>, inputs: &mut Inputs) -> device::Result<()> {
        for source in config.sources {
            inputs.add(source.channel, if *source == REFERENCE { 0.0 } else { 24.0 });
        }
        Ok(())
    }
}

struct Bench {
    device: AudioInput,
    input: Input,
    log: Log,
}

impl Bench {
    fn new() -> Self {
        devices();
        let log = Log::default();
        let device = AudioInput::register(Fake { log: log.clone(), next: StdMutex::new(0) }, Room).unwrap();
        Self { input: Input::of(&device), device, log }
    }

    fn take(&self) -> std::vec::Vec<Call> {
        core::mem::take(&mut *self.log.lock().unwrap())
    }

    fn hears(&self, calls: &[Call]) {
        let start = Instant::now();
        while *self.log.lock().unwrap() != calls {
            assert!(start.elapsed() < Duration::from_secs(5), "{:?}", self.log.lock().unwrap());
            std::thread::sleep(Duration::from_millis(1));
        }
        self.take();
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        self.device.remove();
    }
}

#[test]
fn gains_stay_from_stream_to_stream() {
    let bench = Bench::new();
    bench.input.set_gain(LEFT, 12.0).unwrap();
    assert_eq!((bench.input.gain(LEFT), bench.input.gain(RIGHT)), (Some(12.0), None));
    let stream = bench.input.open(&CONFIG).unwrap();
    assert_eq!(bench.take(), [Call::Open(vec![12.0, 0.0])]);
    Input::of(&bench.device).set_gain(LEFT, 30.0).unwrap();
    bench.hears(&[Call::Gain(0, 30.0)]);
    bench.input.set_gain(RIGHT, 3.0).unwrap();
    stream.close().unwrap();
    bench.take();

    let stream = bench.input.open(&InputConfig { sources: &[RIGHT, LEFT], ..CONFIG }).unwrap();
    assert_eq!(stream.sources(), [RIGHT, LEFT]);
    assert_eq!(bench.take(), [Call::Open(vec![3.0, 30.0])]);

    assert_eq!(bench.input.set_gain(REFERENCE, 0.0), Err(Error::Unsupported));
    assert_eq!(bench.input.set_gain(Source::HEADSET, 0.0), Err(Error::Unsupported));
    assert_eq!(bench.input.set_gain(LEFT, 37.0), Err(Error::InvalidArgument));
    assert_eq!(bench.input.gain(LEFT), Some(30.0));
}

#[test]
fn samples_are_as_the_device_has_them() {
    let bench = Bench::new();
    let mut stream = bench.input.open(&CONFIG).unwrap();
    assert_eq!(stream.sample_format(), Format::S16);
    assert_eq!(stream.read(&mut [0i32; 2]), Err(Error::InvalidArgument));
    assert_eq!(stream.read(&mut [0i16; 3]), Err(Error::InvalidArgument));
    let mut pcm = [0i16; 2 * (CHUNK_FRAMES + 10)];
    stream.read(&mut pcm).unwrap();
    let bytes: std::vec::Vec<u8> = pcm.iter().flat_map(|sample| sample.to_le_bytes()).collect();
    assert!(bytes.iter().enumerate().all(|(n, &byte)| byte == n as u8));
    stream.close().unwrap();

    let mut stream = bench.input.open(&InputConfig { sample: audio::Sample::S24, ..CONFIG }).unwrap();
    assert_eq!(stream.sample_format(), Format::S32);
    let mut pcm = [0i32; 2];
    stream.read(&mut pcm).unwrap();
    assert_eq!(pcm, [0x020100, 0x050403]);
}

#[test]
fn there_is_one_stream_at_a_time() {
    let bench = Bench::new();
    let stream = bench.input.open(&CONFIG).unwrap();
    assert_eq!(bench.input.open(&CONFIG).err(), Some(Error::Device(device::Error::InUse)));
    bench.take();
    bench.input.set_gain(LEFT, 12.0).unwrap();
    drop(stream);
    drop(bench.input.open(&CONFIG).unwrap());
    bench.device.remove();
    assert_eq!(bench.input.open(&CONFIG).err(), Some(Error::Device(device::Error::Removed)));
}
