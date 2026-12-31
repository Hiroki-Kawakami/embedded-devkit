/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;
use std::task::{Context, Poll};
use std::vec;

use devkit::device::audio::{
    AudioInput, Channels, Driver, FormatRange, InputConfig, InputDriver, InputRouting, InputRoutingInfo, Inputs, Mute,
    OutputRouting, OutputRoutingInfo, Outputs, Samples, Source,
};

use super::*;
use crate::Input;
use crate::graph::{GraphBuilder, GraphConfig};
use crate::tests::devices;

const FORMAT: audio::Format = audio::Format { rate: 48_000, sample: audio::Sample::S16, channels: 2 };
const S32: audio::Format = audio::Format { sample: audio::Sample::S32, ..FORMAT };
const DELAY: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Call {
    Open(u32),
    Close,
    Outputs(Outputs),
    Gain(f32),
    Mute(bool),
    Write(usize),
    Drain,
}

use Call::{Close, Drain, Gain as SetGain, Mute as SetMute, Open, Write};

const ON: Call = Call::Outputs(Outputs::SPEAKER);
const OFF: Call = Call::Outputs(Outputs::empty());

#[derive(Default)]
struct Log {
    calls: StdMutex<Vec<Call>>,
    played: StdMutex<Vec<u8>>,
}

impl Log {
    fn call(&self, call: Call) -> device::Result<()> {
        self.calls.lock().unwrap().push(call);
        Ok(())
    }
}

struct Speaker(Arc<Log>);

impl OutputRouting for Speaker {
    const INFO: OutputRoutingInfo = OutputRoutingInfo {
        outputs: Outputs::SPEAKER,
        detectable: Outputs::empty(),
        always_on: Outputs::empty(),
    };

    async fn set(&self, on: Outputs) -> device::Result<()> {
        self.0.call(Call::Outputs(on))
    }
}

/// The rate that the clocks run at.
type Clock = Arc<StdMutex<Option<u32>>>;

struct Fake {
    gain: bool,
    mute: Option<Mute>,
    clock: Clock,
    log: Arc<Log>,
}

impl Driver for Fake {
    fn clock_rate(&self) -> Option<u32> {
        *self.clock.lock().unwrap()
    }

    fn formats(&self) -> Vec<FormatRange> {
        vec![FormatRange {
            rates: 8_000..=96_000,
            samples: Samples::all(),
            channels: Channels::MONO | Channels::STEREO,
        }]
    }

    fn gain(&self) -> Option<audio::Gain> {
        self.gain.then_some(audio::Gain { min_db: -96.0, max_db: 24.0, step_db: 0.5, fades: false })
    }

    fn mute(&self) -> Option<Mute> {
        self.mute
    }

    async fn open(&self, format: &audio::Format) -> device::Result<()> {
        *self.clock.lock().unwrap() = Some(format.rate);
        self.log.call(Open(format.rate))
    }

    async fn close(&self) -> device::Result<()> {
        *self.clock.lock().unwrap() = None;
        self.log.call(Close)
    }

    fn poll_write(&self, _: &mut Context<'_>, data: &[u8]) -> Poll<device::Result<usize>> {
        let _ = self.log.call(Write(data.len()));
        self.log.played.lock().unwrap().extend(data);
        Poll::Ready(Ok(data.len()))
    }

    async fn drain(&self) -> device::Result<()> {
        self.log.call(Drain)
    }

    fn queued(&self) -> usize {
        0
    }

    async fn set_gain(&self, db: f32) -> device::Result<()> {
        self.log.call(SetGain(db))
    }

    async fn set_mute(&self, muted: bool) -> device::Result<()> {
        self.log.call(SetMute(muted))
    }
}

struct Bench {
    device: AudioDevice,
    output: Output,
    clock: Clock,
    log: Arc<Log>,
}

impl Bench {
    fn new(gain: bool, mute: Option<Mute>) -> Self {
        devices();
        let (log, clock) = (Arc::<Log>::default(), Clock::default());
        let driver = Fake { gain, mute, clock: clock.clone(), log: log.clone() };
        let device = AudioDevice::register(driver, Speaker(log.clone())).unwrap();
        Self { output: Output::of(&device), device, clock, log }
    }

    fn fading() -> Self {
        Self::new(true, Some(Mute { fades: true }))
    }

    fn bare() -> Self {
        Self::new(false, None)
    }

    fn take(&self) -> Vec<Call> {
        core::mem::take(&mut *self.log.calls.lock().unwrap())
    }

    fn hears(&self, calls: &[Call]) {
        let start = Instant::now();
        while *self.log.calls.lock().unwrap() != calls {
            assert!(start.elapsed() < Duration::from_secs(5), "{:?}", self.log.calls.lock().unwrap());
            std::thread::sleep(Duration::from_millis(1));
        }
        self.take();
    }

    fn played(&self) -> std::vec::Vec<i16> {
        let bytes = core::mem::take(&mut *self.log.played.lock().unwrap());
        bytes.as_chunks::<2>().0.iter().map(|bytes| i16::from_le_bytes(*bytes)).collect()
    }

    /// What is heard of `pcm` once the fades are over.
    fn settled(&self, stream: &mut Stream, pcm: &[i16]) -> std::vec::Vec<i16> {
        for _ in 0..30 {
            stream.write(&pcm.repeat(256 * 2 / pcm.len())).unwrap();
        }
        let played = self.played();
        played[played.len() - pcm.len()..].to_vec()
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        self.device.remove();
    }
}

#[test]
fn an_output_stays_for_its_device() {
    let bench = Bench::bare();
    bench.output.set_volume(200);
    bench.output.set_muted(true);
    let same = Output::of(&bench.device);
    assert!((same.volume(), same.is_muted()) == (VOLUME_MAX, true));
    let other = Bench::bare();
    assert_eq!(other.output.volume(), 0);
}

#[test]
fn the_device_is_muted_but_for_what_plays() {
    let bench = Bench::fading();
    let mut stream = bench.output.open(FORMAT).unwrap();
    assert_eq!(bench.take()[..], [Open(48_000), SetGain(0.0), ON]);
    stream.write(&[0i16; 600 * 2]).unwrap();
    assert_eq!(bench.take()[..], [SetMute(false), Write(1024), Write(1024), Write(352)]);
    stream.close().unwrap();
    assert_eq!(bench.take()[..], [Drain, SetMute(true), Drain, OFF, Close]);
}

#[test]
fn a_dropped_stream_fades_out_or_plays_to_its_end() {
    let bench = Bench::fading();
    let mut stream = bench.output.open(FORMAT).unwrap();
    stream.write(&[0i16; 2]).unwrap();
    bench.take();
    drop(stream);
    bench.hears(&[SetMute(true), Drain, OFF, Close]);

    let bench = Bench::new(false, Some(Mute { fades: false }));
    let mut stream = bench.output.open(FORMAT).unwrap();
    stream.write(&[0i16; 2]).unwrap();
    bench.take();
    drop(stream);
    bench.hears(&[Drain, SetMute(true), OFF, Close]);
}

#[test]
fn the_device_stays_open_for_the_delay() {
    let bench = Bench::fading();
    bench.output.configure(&OutputConfig { close_delay: DELAY, ..Default::default() }).unwrap();
    let mut stream = bench.output.open(FORMAT).unwrap();
    stream.write(&[0i16; 2]).unwrap();
    stream.close().unwrap();
    bench.take();

    let mut stream = bench.output.open(FORMAT).unwrap();
    std::thread::sleep(DELAY * 2);
    stream.write(&[0i16; 2]).unwrap();
    assert_eq!(bench.take()[..], [SetMute(false), Write(4)]);
    drop(stream);

    // Before the end of the last one is through, or after it.
    let stream = bench.output.open(audio::Format { rate: 44_100, ..FORMAT }).unwrap();
    assert_eq!(bench.take()[..], [SetMute(true), Drain, Open(44_100), SetGain(0.0)]);
    drop(stream);
    let start = Instant::now();
    bench.hears(&[OFF, Close]);
    assert!(start.elapsed() >= DELAY / 2);
}

/// On the clocks of an output.
struct Microphone(Clock);

impl InputDriver for Microphone {
    fn formats(&self) -> FormatRange {
        FormatRange { rates: 8_000..=96_000, samples: Samples::S16, channels: Channels::MONO }
    }

    async fn open(&self, format: &audio::Format, _: &Inputs) -> device::Result<()> {
        if self.clock_rate().is_none_or(|rate| rate == format.rate) { Ok(()) } else { Err(device::Error::InUse) }
    }

    async fn close(&self) -> device::Result<()> {
        Ok(())
    }

    fn poll_read(&self, _: &mut Context<'_>, _: &mut [u8]) -> Poll<device::Result<usize>> {
        Poll::Pending
    }

    fn lost(&self) -> u64 {
        0
    }

    fn clock_rate(&self) -> Option<u32> {
        *self.0.lock().unwrap()
    }
}

struct Room;

impl InputRouting for Room {
    const INFO: InputRoutingInfo = InputRoutingInfo { modes: &[&[Source::MICROPHONE]] };

    async fn open(&self, _: &InputConfig<'_>, inputs: &mut Inputs) -> device::Result<()> {
        inputs.add(0, 0.0);
        Ok(())
    }
}

fn recording(rate: u32) -> InputConfig<'static> {
    InputConfig { rate, sample: audio::Sample::S16, sources: &[Source::MICROPHONE] }
}

#[test]
fn the_delay_ends_for_an_input_at_another_rate() {
    let bench = Bench::fading();
    let other = Bench::fading();
    let microphone = AudioInput::register(Microphone(bench.clock.clone()), Room).unwrap();
    let input = Input::of(&microphone);
    // At a rate of its own, as it also closes the outputs of other tests.
    let format = audio::Format { rate: 32_000, ..FORMAT };
    for (bench, format) in [(&bench, format), (&other, FORMAT)] {
        let config = OutputConfig { close_delay: Duration::from_secs(60), ..Default::default() };
        bench.output.configure(&config).unwrap();
        bench.output.open(format).unwrap().close().unwrap();
        bench.take();
    }

    input.open(&recording(32_000)).unwrap().close().unwrap();
    assert_eq!(bench.take()[..], []);
    let direct = audio::InputStream::new(&microphone, &recording(48_000)).unwrap();
    assert_eq!(block_on(direct.start()), Err(device::Error::InUse));
    drop(direct);
    assert_eq!(bench.take()[..], []);
    let stream = input.open(&recording(48_000)).unwrap();
    assert_eq!(bench.take()[..], [OFF, Close]);
    assert_eq!(other.take()[..], []);
    drop(stream);

    let mut playing = bench.output.open(format).unwrap();
    assert_eq!(bench.take()[..], [Open(32_000), SetGain(0.0), ON]);
    let in_use = Some(Error::Device(device::Error::InUse));
    assert_eq!(input.open(&recording(48_000)).err(), in_use);
    playing.write(&[0i16; 2]).unwrap();
    bench.take();
    drop(playing);
    input.open(&recording(48_000)).unwrap();
    assert_eq!(bench.take()[..], [SetMute(true), Drain, OFF, Close]);
    microphone.remove();
}

#[test]
fn there_is_one_stream_at_a_time() {
    let bench = Bench::bare();
    let stream = bench.output.open(FORMAT).unwrap();
    assert_eq!(bench.output.open(FORMAT).err(), Some(Error::Device(device::Error::InUse)));
    drop(stream);
    drop(bench.output.open(FORMAT).unwrap());
    let format = audio::Format { rate: 4_000, ..FORMAT };
    assert_eq!(bench.output.open(format).err(), Some(Error::Device(device::Error::Unsupported)));
    bench.output.open(FORMAT).unwrap();
}

#[test]
fn volume_fades_in_and_scales() {
    let bench = Bench::bare();
    bench.output.set_volume(VOLUME_UNITY);
    let mut stream = bench.output.open(FORMAT).unwrap();
    stream.write(&[10_000i16; 256 * 2]).unwrap();
    let played = bench.played();
    assert!(played[0] < 10 && played.is_sorted() && played[510] > 500, "{} {}", played[0], played[510]);

    assert_eq!(bench.settled(&mut stream, &[10_000, -20_000]), [10_000, -20_000]);
    bench.output.set_volume(50);
    assert_eq!(bench.settled(&mut stream, &[10_000, -20_000]), [1_000, -2_000]);
    bench.output.set_volume(VOLUME_MAX);
    assert_eq!(bench.settled(&mut stream, &[10_000, -20_000]), [19_953, -32_768]);
    bench.output.set_muted(true);
    assert_eq!(bench.settled(&mut stream, &[10_000, -20_000]), [0, 0]);
    bench.output.set_muted(false);
    assert_eq!(bench.settled(&mut stream, &[10_000, -20_000]), [19_953, -32_768]);
}

#[test]
fn a_correction_applies_as_it_plays() {
    static FILTERS: [Filter; 2] =
        [Filter::HighPass { hz: 200.0, q: 0.707 }, Filter::Peaking { hz: 30_000.0, q: 1.0, db: 12.0 }];
    let bench = Bench::bare();
    bench.output.set_volume(VOLUME_UNITY);
    let mut stream = bench.output.open(FORMAT).unwrap();
    assert_eq!(bench.settled(&mut stream, &[10_000, -2_000]), [10_000, -2_000]);
    bench.output.set_correction(&Correction { filters: &[], mono: true });
    assert_eq!(bench.settled(&mut stream, &[10_000, -2_000]), [4_000, 4_000]);
    // Of a level that does not change nothing is left.
    bench.output.set_correction(&Correction { filters: &FILTERS, mono: false });
    let played = bench.settled(&mut stream, &[10_000, -2_000]);
    assert!(played.iter().all(|sample| sample.abs() <= 2), "{played:?}");
    bench.output.set_correction_eq_enabled(false);
    assert_eq!(bench.settled(&mut stream, &[10_000, -2_000]), [10_000, -2_000]);
    bench.output.set_correction(&Correction { filters: &FILTERS, mono: true });
    assert_eq!(bench.settled(&mut stream, &[10_000, -2_000]), [4_000, 4_000]);
}

#[test]
fn samples_are_as_the_device_takes_them() {
    let bench = Bench::bare();
    bench.output.set_volume(VOLUME_UNITY);
    let mut stream = bench.output.open(S32).unwrap();
    assert_eq!(stream.sample_format(), Format::S32);
    assert_eq!(stream.write(&[0i16; 2]), Err(Error::InvalidArgument));
    assert_eq!(stream.write(&[0i32; 3]), Err(Error::InvalidArgument));
    stream.write(&vec![0x123456i32; 2 * 48_000 / 10]).unwrap();
    let played = bench.log.played.lock().unwrap();
    assert_eq!(played[played.len() - 4..], 0x12345600i32.to_le_bytes());
}

#[test]
fn the_volume_may_be_the_devices() {
    let hardware = OutputConfig { volume: VolumeControl::Hardware, ..Default::default() };
    let bench = Bench::bare();
    assert_eq!(bench.output.configure(&hardware), Err(Error::Unsupported));

    let bench = Bench::fading();
    bench.output.configure(&hardware).unwrap();
    bench.output.set_volume(50);
    let mut stream = bench.output.open(FORMAT).unwrap();
    assert_eq!(bench.take()[..], [Open(48_000), SetGain(-20.0), ON]);
    stream.write(&[1i16, 2]).unwrap();
    assert_eq!(bench.played(), [1, 2]);
    assert_eq!(bench.take()[..], [SetMute(false), Write(4)]);
    bench.output.set_volume(VOLUME_MAX);
    bench.hears(&[SetGain(0.0)]);
    bench.output.set_muted(true);
    bench.hears(&[SetMute(true)]);
    bench.output.configure(&OutputConfig::default()).unwrap();
    bench.hears(&[SetMute(false)]);

    let bench = Bench::new(true, None);
    bench.output.configure(&hardware).unwrap();
    let mut stream = bench.output.open(FORMAT).unwrap();
    stream.write(&[1i16, 2]).unwrap();
    assert_eq!(bench.played(), [0, 0]);
}

#[test]
fn a_graph_plays_through_an_output() {
    let bench = Bench::fading();
    let stream = bench.output.open(FORMAT).unwrap();
    let mut builder = GraphBuilder::new(&GraphConfig::default());
    let input = builder.add_input::<i16>(2);
    builder.add_output(input, stream);
    let mut graph = builder.build().unwrap();
    bench.take();
    graph.write(input, &[0i16; 200]).unwrap();
    assert_eq!(bench.take()[..], [SetMute(false), Write(400)]);
    drop(graph);
    bench.hears(&[SetMute(true), Drain, OFF, Close]);

    let stream = bench.output.open(FORMAT).unwrap();
    let mut builder = GraphBuilder::new(&GraphConfig::default());
    let input = builder.add_input::<i16>(1);
    builder.add_output(input, stream);
    assert_eq!(builder.build().err(), Some(Error::InvalidArgument));
}

#[test]
fn a_removed_device_ends_the_stream() {
    let removed = Some(Error::Device(device::Error::Removed));
    let bench = Bench::fading();
    bench.output.configure(&OutputConfig { close_delay: DELAY, ..Default::default() }).unwrap();
    let mut stream = bench.output.open(FORMAT).unwrap();
    bench.device.remove();
    assert_eq!(stream.write(&[0i16; 2]).err(), removed);
    drop(stream);
    assert_eq!(bench.output.open(FORMAT).err(), removed);
}
