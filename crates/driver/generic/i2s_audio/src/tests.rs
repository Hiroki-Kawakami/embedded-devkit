/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex as StdMutex, Once};
use std::task::Waker;

use devkit::device::audio::{AudioDevice, StreamConfig};
use devkit::executor::{block_on, sleep};
use devkit::hal;
use devkit::hal::gpio::{InputPin, Trigger, WaitPin};
use devkit::hal::i2s::{Formats, SharedBus};
use devkit::heap::{Caps, HeapRegion, add_region};

use super::*;

#[derive(Clone, PartialEq, Debug)]
enum Call {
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
}

type Calls = Arc<StdMutex<Vec<Call>>>;

struct FakeBus {
    calls: Calls,
    ring: Arc<StdMutex<Option<Arc<Ring>>>>,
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

struct FakeCodec {
    calls: Calls,
    rates: core::ops::RangeInclusive<u32>,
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

impl Routing for FakeRouting {
    const INFO: RoutingInfo =
        RoutingInfo { outputs: Outputs::SPEAKER.union(Outputs::HEADPHONE), always_on: Outputs::HEADPHONE };

    async fn set(&self, on: Outputs) -> Result<()> {
        self.0.lock().unwrap().push(Call::Outputs(on));
        Ok(())
    }
}

type Audio<D = NoDetect> = I2sAudio<FakeBus, FakeCodec, FakeRouting, D>;

const BUFFER: Buffer = Buffer { block: Duration::from_millis(5), blocks: 4 };

fn audio(rates: core::ops::RangeInclusive<u32>) -> (Result<Audio>, Calls, Arc<StdMutex<Option<Arc<Ring>>>>) {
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
    let (calls, ring) = (Calls::default(), Arc::default());
    let bus = SharedBus::new(FakeBus { calls: calls.clone(), ring: Arc::clone(&ring) });
    let codec = FakeCodec { calls: calls.clone(), rates };
    let line = Transmitter::new(&bus, ()).unwrap();
    (I2sAudio::new(line, codec, FakeRouting(calls.clone()), BUFFER), calls, ring)
}

#[test]
fn info_has_what_all_parts_can_do() {
    let (audio, ..) = audio(8000..=96_000);
    let info = audio.unwrap().info().clone();
    assert_eq!(info.formats, [FormatRange { rates: 8000..=48_000, samples: Samples::S24, channels: Channels::STEREO }]);
    assert_eq!((info.outputs, info.always_on), (FakeRouting::INFO.outputs, Outputs::HEADPHONE));
    assert_eq!(info.detectable, Outputs::empty());
    assert_eq!(info.gain.unwrap().min_db, -10.0);
    assert!(info.mute.is_some());
}

#[test]
fn parts_without_a_common_format_are_an_error() {
    assert_eq!(audio(88_200..=96_000).0.err(), Some(Error::InvalidArgument));
}

#[test]
fn a_stream_goes_through_the_steps_in_order() {
    let (audio, calls, _) = audio(8000..=48_000);
    let device = AudioDevice::register(audio.unwrap()).unwrap();
    let config = |rate| StreamConfig {
        format: Format { rate, sample: Sample::S24, channels: 2 },
        gain_db: -3.0,
        muted: false,
    };
    let stream = block_on(device.open(&config(48_000))).unwrap();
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

    let stream = block_on(stream.reopen(&config(44_100))).unwrap();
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

    block_on(stream.close()).unwrap();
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
    let (audio, _, ring) = audio(8000..=48_000);
    let audio = audio.unwrap();
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(audio.queued(), 0);
    assert_eq!(audio.poll_write(&mut cx, &[1; 6]), Poll::Ready(Err(Error::InvalidArgument)));
    block_on(audio.open(&Format { rate: 8000, sample: Sample::S24, channels: 2 })).unwrap();
    assert_eq!(audio.poll_write(&mut cx, &[1; 1000]), Poll::Ready(Ok(40 * 6)));
    assert_eq!(audio.poll_write(&mut cx, &[1; 6]), Poll::Pending);
    assert!(audio.queued() > 0);
    let playing = ring.lock().unwrap().clone().unwrap();
    for block in 0..4 {
        playing.played(block);
    }
    block_on(audio.drain()).unwrap();
    assert_eq!(audio.queued(), 0);
    block_on(audio.close()).unwrap();
}

#[derive(Clone, Default)]
struct Level(Arc<AtomicBool>);

impl InputPin for Level {
    async fn get(&mut self) -> hal::Result<bool> {
        Ok(self.0.load(Ordering::SeqCst))
    }
}

impl WaitPin for Level {
    async fn wait(&mut self, trigger: Trigger) -> hal::Result<()> {
        while self.0.load(Ordering::SeqCst) != (trigger == Trigger::High) {
            sleep(Duration::from_millis(1)).await;
        }
        Ok(())
    }
}

fn follows_the_pin(detect: impl Detect, pin: &Level, active_high: bool) {
    let set = |connected| {
        pin.0.store(connected == active_high, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(200));
    };
    set(true);
    let device = AudioDevice::register(audio(8000..=48_000).0.unwrap().with_detect(detect)).unwrap();
    assert_eq!(device.info().detectable, Outputs::HEADPHONE);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(device.connected(), Outputs::HEADPHONE);
    set(false);
    assert_eq!(device.connected(), Outputs::empty());
    set(true);
    assert_eq!(device.connected(), Outputs::HEADPHONE);
    device.remove();
}

#[test]
fn a_pin_that_waits_tells_what_is_connected() {
    let pin = Level::default();
    follows_the_pin(PinDetect::new(pin.clone(), true, Outputs::HEADPHONE), &pin, true);
}

#[test]
fn a_pin_that_is_polled_tells_what_is_connected() {
    let pin = Level::default();
    let detect = PinDetect::polled(pin.clone(), false, Outputs::HEADPHONE, Duration::from_millis(10));
    follows_the_pin(detect, &pin, false);
}
