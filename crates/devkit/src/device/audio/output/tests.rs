/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::vec;
use std::vec::Vec;

use super::*;
use crate::device::audio::{Channels, Sample, Samples};
use crate::device::{Watch, started};
use crate::hal;
use crate::hal::gpio::{InputPin, Trigger, WaitPin};
use crate::sync::{Receiver, Sender, channel};
use crate::time::Instant;

const FORMAT: Format = Format { rate: 48_000, sample: Sample::S16, channels: 2 };
const ROOM: usize = 16;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Call {
    Open(u32),
    Close,
    Outputs(Outputs),
    Gain(f32),
    Mute(bool),
}

use Call::{Close, Gain as SetGain, Mute as SetMute, Open, Outputs as Set};

const SPEAKER: Outputs = Outputs::SPEAKER;
const HEADPHONE: Outputs = Outputs::HEADPHONE;
const NONE: Outputs = Outputs::empty();

#[derive(Default)]
struct Shared {
    calls: StdMutex<Vec<Call>>,
    fail: StdMutex<Option<Call>>,
    played: StdMutex<Vec<u8>>,
    /// Of bytes that were written and not played.
    queue: StdMutex<(Vec<u8>, Option<Waker>)>,
}

impl Shared {
    fn call(&self, call: Call) -> Result<()> {
        self.calls.lock().unwrap().push(call);
        if self.fail.lock().unwrap().take_if(|fail| *fail == call).is_some() {
            return Err(Error::Hardware(crate::hal::Error::Timeout));
        }
        Ok(())
    }

    fn play(&self) {
        let mut queue = self.queue.lock().unwrap();
        self.played.lock().unwrap().append(&mut queue.0);
        if let Some(waker) = queue.1.take() {
            waker.wake();
        }
    }

    fn poll_room(&self, cx: &mut Context<'_>, need: usize) -> Poll<usize> {
        let mut queue = self.queue.lock().unwrap();
        let room = ROOM - queue.0.len();
        if room < need {
            queue.1 = Some(cx.waker().clone());
            return Poll::Pending;
        }
        Poll::Ready(room)
    }
}

/// With the bits of each set of its `INFO`.
struct FakeRouting<const OUTPUTS: u8, const DETECTABLE: u8, const ALWAYS_ON: u8> {
    shared: Arc<Shared>,
    jack: Receiver<bool>,
}

impl<const OUTPUTS: u8, const DETECTABLE: u8, const ALWAYS_ON: u8> OutputRouting
    for FakeRouting<OUTPUTS, DETECTABLE, ALWAYS_ON>
{
    const INFO: OutputRoutingInfo = OutputRoutingInfo {
        outputs: Outputs::from_bits_retain(OUTPUTS),
        detectable: Outputs::from_bits_retain(DETECTABLE),
        always_on: Outputs::from_bits_retain(ALWAYS_ON),
    };

    async fn set(&self, on: Outputs) -> Result<()> {
        self.shared.call(Set(on))
    }

    async fn run(&self, jack: &Jack) {
        while let Some(connected) = self.jack.recv_async().await {
            jack.report(HEADPHONE, connected);
        }
    }
}

struct Fake {
    gain: Option<Gain>,
    mute: Option<Mute>,
    shared: Arc<Shared>,
}

impl Driver for Fake {
    fn formats(&self) -> Vec<FormatRange> {
        vec![FormatRange { rates: 8_000..=96_000, samples: Samples::S16, channels: Channels::STEREO }]
    }

    fn gain(&self) -> Option<Gain> {
        self.gain
    }

    fn mute(&self) -> Option<Mute> {
        self.mute
    }

    async fn open(&self, format: &Format) -> Result<()> {
        self.shared.call(Open(format.rate))
    }

    async fn close(&self) -> Result<()> {
        self.shared.call(Close)
    }

    fn poll_write(&self, cx: &mut Context<'_>, data: &[u8]) -> Poll<Result<usize>> {
        self.shared.poll_room(cx, 4).map(|room| {
            let len = room.min(data.len());
            self.shared.queue.lock().unwrap().0.extend(&data[..len]);
            Ok(len)
        })
    }

    async fn drain(&self) -> Result<()> {
        poll_fn(|cx| self.shared.poll_room(cx, ROOM)).await;
        Ok(())
    }

    fn queued(&self) -> usize {
        self.shared.queue.lock().unwrap().0.len() / 4
    }

    async fn set_gain(&self, db: f32) -> Result<()> {
        self.shared.call(SetGain(db))
    }

    async fn set_mute(&self, muted: bool) -> Result<()> {
        self.shared.call(SetMute(muted))
    }
}

const GAIN: Gain = Gain { min_db: -96.0, max_db: 0.0, step_db: 0.5, fades: false };
const MUTE: Mute = Mute { fades: true };
const S: u8 = SPEAKER.bits();
const H: u8 = HEADPHONE.bits();

struct Bench {
    device: AudioDevice,
    shared: Arc<Shared>,
    jack: Sender<bool>,
    events: Receiver<Event>,
    _watch: Watch,
}

impl Bench {
    fn new() -> Self {
        Self::of::<{ S | H }, H, H>(Some(GAIN), Some(MUTE))
    }

    fn of<const OUTPUTS: u8, const DETECTABLE: u8, const ALWAYS_ON: u8>(
        gain: Option<Gain>,
        mute: Option<Mute>,
    ) -> Self {
        started();
        let shared = Arc::<Shared>::default();
        let (jack, receiver) = channel(4);
        let routing = FakeRouting::<OUTPUTS, DETECTABLE, ALWAYS_ON> { shared: shared.clone(), jack: receiver };
        let device = AudioDevice::register(Fake { gain, mute, shared: shared.clone() }, routing).unwrap();
        let (sender, events) = channel(8);
        let id = device.id();
        let _watch = AudioDevice::watch(move |device, event| {
            if device.id() == id {
                let _ = sender.try_send(event);
            }
        });
        assert_eq!(events.recv(), Some(Event::DeviceAdded));
        Self { device, shared, jack, events, _watch }
    }

    /// With the headphone known to be out.
    fn detected() -> Self {
        let bench = Self::new();
        bench.plug(false);
        bench.until(|bench| bench.device.jack().wish.with(|wish| wish.known == HEADPHONE));
        bench
    }

    fn plug(&self, connected: bool) {
        assert!(self.jack.try_send(connected).is_ok());
    }

    fn until(&self, done: impl Fn(&Self) -> bool) {
        let start = Instant::now();
        while !done(self) {
            assert!(start.elapsed() < Duration::from_secs(5), "{:?}", self.shared.calls.lock().unwrap());
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn start(&self) -> Result<Stream> {
        let stream = Stream::new(&self.device, FORMAT)?;
        block_on(stream.start()).map(|()| stream)
    }

    fn open(&self) -> Stream {
        let stream = self.start().unwrap();
        self.shared.calls.lock().unwrap().clear();
        stream
    }

    fn take(&self) -> Vec<Call> {
        core::mem::take(&mut self.shared.calls.lock().unwrap())
    }

    /// Waits for the calls to be `calls`, and takes them.
    fn hears(&self, calls: &[Call]) {
        self.until(|bench| *bench.shared.calls.lock().unwrap() == calls);
        self.take();
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        self.device.remove();
    }
}

#[test]
fn the_outputs_are_on_only_while_it_runs_and_unmuted_last() {
    let bench = Bench::detected();
    let stream = Stream::new(&bench.device, FORMAT).unwrap();
    assert_eq!(bench.take(), []);
    block_on(stream.start()).unwrap();
    assert_eq!(bench.take(), [Open(48_000), SetGain(0.0), Set(SPEAKER), SetMute(false)]);
    block_on(stream.start()).unwrap();
    assert_eq!(bench.take(), []);
    block_on(stream.stop()).unwrap();
    assert_eq!(bench.take(), [SetMute(true), Set(NONE), Close]);
    block_on(stream.stop()).unwrap();
    assert_eq!(bench.take(), []);

    block_on(stream.start()).unwrap();
    bench.take();
    drop(stream);
    bench.hears(&[SetMute(true), Set(NONE), Close]);
}

#[test]
fn settings_are_kept_for_the_next_start() {
    let bench = Bench::detected();
    let stream = Stream::new(&bench.device, FORMAT).unwrap();
    block_on(stream.set_gain(-10.3)).unwrap();
    block_on(stream.set_mute(true)).unwrap();
    block_on(stream.set_format(Format { rate: 44_100, ..FORMAT })).unwrap();
    assert_eq!(bench.take(), []);
    for _ in 0..2 {
        block_on(stream.start()).unwrap();
        assert_eq!(bench.take(), [Open(44_100), SetGain(-10.5), Set(SPEAKER)]);
        block_on(stream.stop()).unwrap();
        assert_eq!(bench.take(), [Set(NONE), Close]);
    }
    drop(stream);
    bench.start().unwrap();
    assert_eq!(bench.take()[..4], [Open(48_000), SetGain(0.0), Set(SPEAKER), SetMute(false)]);
}

#[test]
fn headphones_take_the_place_of_the_speaker() {
    let bench = Bench::detected();
    let _stream = bench.open();
    assert_eq!(bench.device.active(), SPEAKER);
    bench.plug(true);
    assert_eq!(bench.events.recv(), Some(Event::HeadphoneInserted));
    bench.hears(&[Set(NONE)]);
    assert_eq!((bench.device.connected(), bench.device.active()), (HEADPHONE, HEADPHONE));

    block_on(bench.device.select(Selection::Fixed(SPEAKER))).unwrap();
    assert_eq!(bench.take(), [Set(SPEAKER)]);
    assert_eq!(bench.device.active(), SPEAKER | HEADPHONE);

    bench.plug(false);
    assert_eq!(bench.events.recv(), Some(Event::HeadphoneRemoved));
    assert_eq!(bench.device.active(), SPEAKER);
    block_on(bench.device.select(Selection::Fixed(HEADPHONE))).unwrap();
    assert_eq!(bench.device.active(), NONE);
}

#[test]
fn a_selection_has_to_be_of_outputs_there_are() {
    let bench = Bench::of::<S, 0, 0>(Some(GAIN), Some(MUTE));
    assert_eq!(block_on(bench.device.select(Selection::Fixed(HEADPHONE))), Err(Error::Unsupported));
    assert_eq!(bench.device.selection(), Selection::Auto);
    let _stream = bench.start().unwrap();
    assert!(bench.take().contains(&Set(SPEAKER)));
}

#[test]
fn the_outputs_wait_until_it_is_known_what_is_connected() {
    let bench = Bench::new();
    let start = Instant::now();
    let _stream = bench.start().unwrap();
    assert_eq!(bench.take(), [Open(48_000), SetGain(0.0), Set(NONE), SetMute(false)]);
    bench.hears(&[Set(SPEAKER)]);
    assert!(start.elapsed() > DETECT_TIMEOUT / 2);
    assert!(bench.events.try_recv().is_none());
}

#[test]
fn an_output_that_did_not_switch_is_tried_again() {
    let bench = Bench::detected();
    let _stream = bench.open();
    *bench.shared.fail.lock().unwrap() = Some(Set(NONE));
    bench.plug(true);
    bench.hears(&[Set(NONE), Set(NONE)]);
}

#[test]
fn there_is_one_stream_at_a_time() {
    let bench = Bench::detected();
    let stream = Stream::new(&bench.device, FORMAT).unwrap();
    assert_eq!(Stream::new(&bench.device, FORMAT).err(), Some(Error::InUse));
    drop(stream);
    let stream = bench.open();
    assert_eq!(Stream::new(&bench.device, FORMAT).err(), Some(Error::InUse));
    drop(stream);
    assert_eq!(bench.start().unwrap().format(), FORMAT);
}

#[test]
fn a_start_that_fails_closes_the_device() {
    let bench = Bench::detected();
    let stream = Stream::new(&bench.device, FORMAT).unwrap();
    *bench.shared.fail.lock().unwrap() = Some(Set(SPEAKER));
    assert!(matches!(block_on(stream.start()), Err(Error::Hardware(_))));
    assert_eq!(bench.take(), [Open(48_000), SetGain(0.0), Set(SPEAKER), Set(NONE), Close]);
    assert_eq!(stream.write(&[0; 4]), Err(Error::InvalidArgument));
    block_on(stream.start()).unwrap();
}

#[test]
fn a_format_is_changed_with_the_outputs_on() {
    let bench = Bench::detected();
    let stream = bench.open();
    let format = Format { rate: 44_100, ..FORMAT };
    block_on(stream.set_format(format)).unwrap();
    assert_eq!(stream.format(), format);
    assert_eq!(bench.take(), [SetMute(true), Open(44_100), SetGain(0.0), SetMute(false)]);

    assert_eq!(block_on(stream.set_format(Format { channels: 1, ..FORMAT })), Err(Error::Unsupported));
    assert_eq!((stream.format(), bench.take()), (format, vec![]));

    *bench.shared.fail.lock().unwrap() = Some(Open(48_000));
    assert!(matches!(block_on(stream.set_format(FORMAT)), Err(Error::Hardware(_))));
    assert_eq!(bench.take()[2..], [SetMute(true), Set(NONE), Close]);
    assert_eq!(stream.write(&[0; 4]), Err(Error::InvalidArgument));
}

#[test]
fn a_device_is_asked_only_for_what_it_has() {
    let bench = Bench::of::<{ S | H }, 0, H>(None, None);
    let format = Format { sample: Sample::S32, ..FORMAT };
    assert_eq!(Stream::new(&bench.device, format).err(), Some(Error::Unsupported));
    let stream = bench.start().unwrap();
    assert_eq!(block_on(stream.set_gain(0.0)), Err(Error::Unsupported));
    assert_eq!(block_on(stream.set_mute(true)), Err(Error::Unsupported));
    assert_eq!(bench.take(), [Open(48_000), Set(SPEAKER)]);

    let bench = Bench::detected();
    let stream = bench.open();
    assert_eq!(block_on(stream.set_gain(0.5)), Err(Error::InvalidArgument));
    assert_eq!(block_on(stream.set_gain(f32::NAN)), Err(Error::InvalidArgument));
    block_on(stream.set_gain(-95.9)).unwrap();
    block_on(stream.set_mute(true)).unwrap();
    assert_eq!(bench.take(), [SetGain(-96.0), SetMute(true)]);
}

#[test]
fn a_quiet_device_stays_so_whatever_the_stream_does() {
    let bench = Bench::detected();
    let stream = bench.open();
    block_on(bench.device.quiesce()).unwrap();
    assert_eq!(bench.take(), [SetMute(true), Set(NONE)]);
    block_on(stream.set_mute(false)).unwrap();
    block_on(bench.device.select(Selection::Fixed(SPEAKER))).unwrap();
    assert_eq!(bench.take(), []);
    block_on(bench.device.resume()).unwrap();
    assert_eq!(bench.take(), [Set(SPEAKER), SetMute(false)]);
}

#[test]
fn a_write_waits_for_room() {
    let bench = Bench::detected();
    let stream = bench.open();
    assert_eq!(stream.write(&[0; 6]), Err(Error::InvalidArgument));
    let data: Vec<u8> = (0..40).collect();
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| stream.write(&data));
        bench.until(|_| stream.queued() == ROOM / 4);
        assert!(!writer.is_finished());
        bench.shared.play();
        bench.until(|_| stream.queued() == ROOM / 4);
        bench.shared.play();
        writer.join().unwrap().unwrap();
        let drain = scope.spawn(|| block_on(stream.drain()));
        std::thread::sleep(Duration::from_millis(10));
        assert!(!drain.is_finished());
        bench.shared.play();
        drain.join().unwrap().unwrap();
    });
    assert_eq!(*bench.shared.played.lock().unwrap(), data);
}

#[test]
fn a_stop_ends_a_write() {
    let bench = Bench::detected();
    let stream = Stream::new(&bench.device, FORMAT).unwrap();
    assert_eq!(stream.write(&[0; 4]), Err(Error::InvalidArgument));
    block_on(stream.start()).unwrap();
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| stream.write(&[0; 2 * ROOM]));
        bench.until(|_| stream.queued() == ROOM / 4);
        block_on(stream.stop()).unwrap();
        assert_eq!(writer.join().unwrap(), Err(Error::InvalidArgument));
    });
    assert_eq!(stream.queued(), 0);
    assert_eq!(block_on(stream.drain()), Err(Error::InvalidArgument));
}

#[test]
fn a_removed_device_lets_go_of_a_write() {
    let bench = Bench::detected();
    let stream = bench.open();
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| stream.write(&[0; 2 * ROOM]));
        bench.until(|_| stream.queued() == ROOM / 4);
        bench.device.remove();
        assert_eq!(writer.join().unwrap(), Err(Error::Removed));
    });
    assert_eq!(block_on(stream.set_mute(true)), Err(Error::Removed));
    assert_eq!(Stream::new(&bench.device, FORMAT).err(), Some(Error::Removed));
}

#[test]
fn info_must_not_contradict_itself() {
    fn error<const OUTPUTS: u8, const DETECTABLE: u8, const ALWAYS_ON: u8>(gain: Gain) -> Option<Error> {
        let driver = Fake { gain: Some(gain), mute: None, shared: Arc::default() };
        let routing =
            FakeRouting::<OUTPUTS, DETECTABLE, ALWAYS_ON> { shared: Arc::default(), jack: channel(1).1 };
        AudioDevice::register(driver, routing).err()
    }

    started();
    assert_eq!(error::<0, 0, 0>(GAIN), Some(Error::InvalidArgument));
    assert_eq!(error::<S, H, 0>(GAIN), Some(Error::InvalidArgument));
    assert_eq!(error::<S, 0, H>(GAIN), Some(Error::InvalidArgument));
    assert_eq!(error::<S, 0, 0>(Gain { min_db: 0.0, max_db: -1.0, ..GAIN }), Some(Error::InvalidArgument));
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

const JACK: OutputRoutingInfo = OutputRoutingInfo { outputs: HEADPHONE, detectable: HEADPHONE, always_on: NONE };

impl OutputRouting for PinDetect<Level, Waited> {
    const INFO: OutputRoutingInfo = JACK;

    async fn set(&self, _on: Outputs) -> Result<()> {
        Ok(())
    }

    async fn run(&self, jack: &Jack) {
        self.run(jack).await;
    }
}

impl OutputRouting for PinDetect<Level, Polled> {
    const INFO: OutputRoutingInfo = JACK;

    async fn set(&self, _on: Outputs) -> Result<()> {
        Ok(())
    }

    async fn run(&self, jack: &Jack) {
        self.run(jack).await;
    }
}

fn follows_the_pin(routing: impl OutputRouting, pin: &Level, active_high: bool) {
    started();
    let set = |connected| {
        pin.0.store(connected == active_high, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(200));
    };
    set(true);
    let driver = Fake { gain: None, mute: None, shared: Arc::default() };
    let device = AudioDevice::register(driver, routing).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(device.connected(), HEADPHONE);
    set(false);
    assert_eq!(device.connected(), NONE);
    set(true);
    assert_eq!(device.connected(), HEADPHONE);
    device.remove();
}

#[test]
fn a_pin_that_waits_tells_what_is_connected() {
    let pin = Level::default();
    follows_the_pin(PinDetect::new(pin.clone(), true, HEADPHONE), &pin, true);
}

#[test]
fn a_pin_that_is_polled_tells_what_is_connected() {
    let pin = Level::default();
    let detect = PinDetect::polled(pin.clone(), false, HEADPHONE, Duration::from_millis(10));
    follows_the_pin(detect, &pin, false);
}
