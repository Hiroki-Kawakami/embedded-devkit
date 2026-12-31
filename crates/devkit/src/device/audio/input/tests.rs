/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;
use std::vec;
use std::vec::Vec;

use super::*;
use crate::device::audio::{Channels, Samples};
use crate::device::started;
use crate::time::{Duration, Instant};

const LEFT: Source = Source::MICROPHONE_LEFT;
const RIGHT: Source = Source::MICROPHONE_RIGHT;
const HEADSET: Source = Source::HEADSET;
const REFERENCE: Source = Source::REFERENCE;

const CONFIG: InputConfig<'_> =
    InputConfig { rate: 16_000, sample: Sample::S16, sources: &[RIGHT, REFERENCE, LEFT] };

#[derive(Clone, PartialEq, Debug)]
enum Call {
    Route(Vec<Source>),
    Open(u32, Vec<Input>),
    Close,
    Unroute,
    Gain(u8, f32),
}

#[derive(Default)]
struct Shared {
    calls: StdMutex<Vec<Call>>,
    /// The clocks, which others may have.
    rate: StdMutex<Option<u32>>,
    recorded: StdMutex<(Vec<u8>, Option<Waker>)>,
}

impl Shared {
    fn call(&self, call: Call) {
        self.calls.lock().unwrap().push(call);
    }

    fn take(&self) -> Vec<Call> {
        core::mem::take(&mut self.calls.lock().unwrap())
    }

    fn record(&self, data: &[u8]) {
        let mut recorded = self.recorded.lock().unwrap();
        recorded.0.extend(data);
        if let Some(waker) = recorded.1.take() {
            waker.wake();
        }
    }
}

struct Fake(Arc<Shared>);

impl InputDriver for Fake {
    fn formats(&self) -> FormatRange {
        let channels = (1..=4).fold(Channels::empty(), |all, count| all | Channels::of(count));
        FormatRange { rates: 8000..=48_000, samples: Samples::S16, channels }
    }

    fn gain(&self) -> Option<Gain> {
        Some(Gain { min_db: 0.0, max_db: 36.0, step_db: 3.0, fades: false })
    }

    async fn open(&self, format: &Format, inputs: &Inputs) -> Result<()> {
        self.0.call(Call::Open(format.rate, inputs.as_slice().to_vec()));
        match *self.0.rate.lock().unwrap() {
            Some(rate) if rate != format.rate => Err(Error::InUse),
            _ => Ok(()),
        }
    }

    async fn close(&self) -> Result<()> {
        self.0.call(Call::Close);
        Ok(())
    }

    fn poll_read(&self, cx: &mut Context<'_>, data: &mut [u8]) -> Poll<Result<usize>> {
        let mut recorded = self.0.recorded.lock().unwrap();
        let len = recorded.0.len().min(data.len());
        if len == 0 {
            recorded.1 = Some(cx.waker().clone());
            return Poll::Pending;
        }
        data[..len].copy_from_slice(&recorded.0[..len]);
        recorded.0.drain(..len);
        Poll::Ready(Ok(len))
    }

    fn lost(&self) -> u64 {
        7
    }

    async fn set_gain(&self, channel: u8, db: f32) -> Result<()> {
        self.0.call(Call::Gain(channel, db));
        Ok(())
    }

    fn clock_rate(&self) -> Option<u32> {
        *self.0.rate.lock().unwrap()
    }
}

const INITIAL_DB: f32 = 21.0;
const REFERENCE_DB: f32 = 1.5;

fn number(source: Source) -> u8 {
    source.channel + 4 * source.kind as u8
}

/// Adds `INPUTS`, or one for each source.
struct FakeRouting<const INPUTS: usize>(Arc<Shared>);

impl<const INPUTS: usize> InputRouting for FakeRouting<INPUTS> {
    const INFO: InputRoutingInfo = InputRoutingInfo { modes: &[&[LEFT, RIGHT, REFERENCE], &[HEADSET, REFERENCE]] };

    async fn open(&self, config: &InputConfig<'_>, inputs: &mut Inputs) -> Result<()> {
        self.0.call(Call::Route(config.sources.to_vec()));
        for _ in 0..INPUTS {
            inputs.add(0, 0.0);
        }
        for &source in config.sources.iter().filter(|_| INPUTS == 0) {
            let gain_db = if source.kind == SourceType::Reference { REFERENCE_DB } else { INITIAL_DB };
            inputs.add(number(source), gain_db);
        }
        Ok(())
    }

    async fn close(&self) -> Result<()> {
        self.0.call(Call::Unroute);
        Ok(())
    }
}

struct Bench {
    device: AudioInput,
    shared: Arc<Shared>,
}

impl Bench {
    fn new() -> Self {
        Self::of::<0>()
    }

    fn of<const INPUTS: usize>() -> Self {
        started();
        let shared = Arc::<Shared>::default();
        let device = AudioInput::register(Fake(shared.clone()), FakeRouting::<INPUTS>(shared.clone())).unwrap();
        Self { device, shared }
    }

    fn start(&self, config: &InputConfig<'_>) -> Result<InputStream> {
        let stream = InputStream::new(&self.device, config)?;
        block_on(stream.start()).map(|()| stream)
    }

    fn hears(&self, calls: &[Call]) {
        let start = Instant::now();
        while *self.shared.calls.lock().unwrap() != calls {
            assert!(start.elapsed() < Duration::from_secs(5), "{:?}", self.shared.calls.lock().unwrap());
            std::thread::sleep(Duration::from_millis(1));
        }
        self.shared.take();
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        self.device.remove();
    }
}

fn opened(right_db: f32, left_db: f32) -> [Call; 2] {
    let input = |source, gain_db| Input { number: number(source), gain_db };
    let inputs = vec![input(RIGHT, right_db), input(REFERENCE, REFERENCE_DB), input(LEFT, left_db)];
    [Call::Route(CONFIG.sources.to_vec()), Call::Open(16_000, inputs)]
}

#[test]
fn channels_are_in_the_order_of_the_sources() {
    let bench = Bench::new();
    let stream = InputStream::new(&bench.device, &CONFIG).unwrap();
    assert_eq!(stream.format(), Format { rate: 16_000, sample: Sample::S16, channels: 3 });
    assert_eq!(stream.sources(), CONFIG.sources);
    assert!(bench.shared.take().is_empty());
    block_on(stream.start()).unwrap();
    assert_eq!(bench.shared.take(), opened(INITIAL_DB, INITIAL_DB));
    assert_eq!(stream.lost(), 7);
    block_on(stream.start()).unwrap();
    assert!(bench.shared.take().is_empty());
    block_on(stream.stop()).unwrap();
    assert_eq!(bench.shared.take(), [Call::Close, Call::Unroute]);
    block_on(stream.stop()).unwrap();
    assert!(bench.shared.take().is_empty());
}

#[test]
fn gains_are_kept_for_the_next_start() {
    let bench = Bench::new();
    let stream = InputStream::new(&bench.device, &CONFIG).unwrap();
    let set = |source, db| block_on(stream.set_gain(source, db));
    set(LEFT, 31.0).unwrap();
    assert!(bench.shared.take().is_empty());
    block_on(stream.start()).unwrap();
    assert_eq!(bench.shared.take(), opened(INITIAL_DB, 30.0));
    set(RIGHT, 6.0).unwrap();
    assert_eq!(bench.shared.take(), [Call::Gain(0, 6.0)]);
    block_on(stream.stop()).unwrap();
    bench.shared.take();
    block_on(stream.start()).unwrap();
    assert_eq!(bench.shared.take(), opened(6.0, 30.0));

    assert_eq!(set(LEFT, 37.0), Err(Error::InvalidArgument));
    assert_eq!(set(HEADSET, 6.0), Err(Error::InvalidArgument));
    assert_eq!(set(REFERENCE, 0.0), Err(Error::Unsupported));
    assert!(bench.shared.take().is_empty());
    let info = bench.device.info();
    assert!(info.gain(HEADSET).is_some());
    assert_eq!((info.gain(REFERENCE), info.gain(Source::new(SourceType::Headset, 1))), (None, None));
}

#[test]
fn sources_have_to_be_of_one_mode() {
    const THIRD: Source = Source::new(SourceType::Microphone, 2);
    let bench = Bench::new();
    let new = |config: &InputConfig<'_>| InputStream::new(&bench.device, config).err();
    let sources = |sources| InputConfig { sources, ..CONFIG };
    for config in [
        sources(&[LEFT, HEADSET]),
        sources(&[THIRD]),
        sources(&[]),
        InputConfig { rate: 96_000, ..CONFIG },
        InputConfig { sample: Sample::S24, ..CONFIG },
    ] {
        assert_eq!(new(&config), Some(Error::Unsupported), "{config:?}");
    }
    assert_eq!(new(&sources(&[LEFT, LEFT])), Some(Error::InvalidArgument));
    assert_eq!(new(&sources(&[HEADSET, REFERENCE])), None);
    assert_eq!(new(&sources(&[Source::MICROPHONE])), None);
}

#[test]
fn a_routing_has_to_add_an_input_for_each_source() {
    for bench in [Bench::of::<1>(), Bench::of::<20>()] {
        assert_eq!(bench.start(&CONFIG).err(), Some(Error::InvalidArgument));
        assert_eq!(bench.shared.take()[1..], [Call::Close, Call::Unroute]);
    }
}

#[test]
fn there_is_one_stream_at_a_time() {
    let bench = Bench::new();
    let stream = InputStream::new(&bench.device, &CONFIG).unwrap();
    assert_eq!(InputStream::new(&bench.device, &CONFIG).err(), Some(Error::InUse));
    block_on(stream.start()).unwrap();
    bench.shared.take();
    drop(stream);
    bench.hears(&[Call::Close, Call::Unroute]);
    // Whether the last one is closed yet or not.
    drop(bench.start(&CONFIG).unwrap());
    bench.start(&CONFIG).unwrap();
}

#[test]
fn a_start_fails_while_the_clocks_run_at_another_rate() {
    let bench = Bench::new();
    let stream = InputStream::new(&bench.device, &CONFIG).unwrap();
    *bench.shared.rate.lock().unwrap() = Some(48_000);
    assert_eq!(block_on(stream.start()), Err(Error::InUse));
    assert_eq!(bench.shared.take()[2..], [Call::Close, Call::Unroute]);
    assert_eq!(bench.device.clock_rate(), Some(48_000));
    *bench.shared.rate.lock().unwrap() = None;
    block_on(stream.start()).unwrap();
}

#[test]
fn a_read_waits_until_it_is_full() {
    let bench = Bench::new();
    let stream = bench.start(&CONFIG).unwrap();
    let mut data = [0; 12];
    assert_eq!(stream.read(&mut data[..4]), Err(Error::InvalidArgument));
    bench.shared.record(&[1; 6]);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(20));
            bench.shared.record(&[2; 12]);
        });
        stream.read(&mut data).unwrap();
    });
    assert_eq!(data, [1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2]);
}

#[test]
fn a_stop_ends_a_read() {
    let bench = Bench::new();
    let stream = InputStream::new(&bench.device, &CONFIG).unwrap();
    assert_eq!(stream.read(&mut [0; 6]), Err(Error::InvalidArgument));
    block_on(stream.start()).unwrap();
    let result = std::thread::scope(|scope| {
        let read = scope.spawn(|| stream.read(&mut [0; 6]));
        std::thread::sleep(Duration::from_millis(20));
        block_on(stream.stop()).unwrap();
        read.join().unwrap()
    });
    assert_eq!(result, Err(Error::InvalidArgument));
    assert_eq!(stream.lost(), 0);
}

#[test]
fn a_removed_device_ends_a_read() {
    let bench = Bench::new();
    let stream = bench.start(&CONFIG).unwrap();
    let result = std::thread::scope(|scope| {
        let read = scope.spawn(|| stream.read(&mut [0; 6]));
        std::thread::sleep(Duration::from_millis(20));
        bench.device.remove();
        read.join().unwrap()
    });
    assert_eq!(result, Err(Error::Removed));
    drop(stream);
    assert_eq!(bench.start(&CONFIG).err(), Some(Error::Removed));
}
