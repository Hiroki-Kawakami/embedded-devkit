/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;
use std::vec;
use std::vec::Vec;

use super::*;
use crate::device::{Watch, started};
use crate::sync::{Receiver, Sender, channel};
use crate::time::Instant;

const FORMAT: Format = Format { rate: 48_000, sample: Sample::S16, channels: 2 };
const CONFIG: StreamConfig = StreamConfig { format: FORMAT, gain_db: 0.0, muted: false };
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

struct Fake {
    info: Info,
    shared: Arc<Shared>,
    jack: Receiver<bool>,
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, jack: &Jack) {
        while let Some(connected) = self.jack.recv_async().await {
            jack.report(HEADPHONE, connected);
        }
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

    async fn set_outputs(&self, on: Outputs) -> Result<()> {
        self.shared.call(Set(on))
    }

    async fn set_gain(&self, db: f32) -> Result<()> {
        self.shared.call(SetGain(db))
    }

    async fn set_mute(&self, muted: bool) -> Result<()> {
        self.shared.call(SetMute(muted))
    }
}

fn info() -> Info {
    Info {
        formats: vec![FormatRange { rates: 8_000..=96_000, samples: Samples::S16, channels: Channels::STEREO }],
        outputs: SPEAKER | HEADPHONE,
        detectable: HEADPHONE,
        always_on: HEADPHONE,
        gain: Some(Gain { min_db: -96.0, max_db: 0.0, step_db: 0.5, fades: false }),
        mute: Some(Mute { fades: true }),
    }
}

struct Bench {
    device: AudioDevice,
    shared: Arc<Shared>,
    jack: Sender<bool>,
    events: Receiver<Event>,
    _watch: Watch,
}

impl Bench {
    fn new(info: Info) -> Self {
        started();
        let shared = Arc::<Shared>::default();
        let (jack, receiver) = channel(4);
        let device = AudioDevice::register(Fake { info, shared: shared.clone(), jack: receiver }).unwrap();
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
        let bench = Self::new(info());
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

    fn open(&self) -> Stream {
        let stream = block_on(self.device.open(&CONFIG)).unwrap();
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
fn the_outputs_are_on_only_while_open_and_unmuted_last() {
    let bench = Bench::detected();
    let stream = block_on(bench.device.open(&StreamConfig { gain_db: -10.3, ..CONFIG })).unwrap();
    assert_eq!(bench.take(), [Open(48_000), SetGain(-10.5), Set(SPEAKER), SetMute(false)]);
    block_on(stream.close()).unwrap();
    assert_eq!(bench.take(), [SetMute(true), Set(NONE), Close]);

    drop(bench.open());
    bench.hears(&[SetMute(true), Set(NONE), Close]);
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
    let bench = Bench::new(Info { outputs: SPEAKER, detectable: NONE, always_on: NONE, ..info() });
    assert_eq!(block_on(bench.device.select(Selection::Fixed(HEADPHONE))), Err(Error::Unsupported));
    assert_eq!(bench.device.selection(), Selection::Auto);
    let _stream = block_on(bench.device.open(&CONFIG)).unwrap();
    assert!(bench.take().contains(&Set(SPEAKER)));
}

#[test]
fn the_outputs_wait_until_it_is_known_what_is_connected() {
    let bench = Bench::new(info());
    let start = Instant::now();
    let _stream = block_on(bench.device.open(&CONFIG)).unwrap();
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
    let stream = bench.open();
    assert_eq!(block_on(bench.device.open(&CONFIG)).err(), Some(Error::InUse));
    drop(stream);
    let stream = block_on(bench.device.open(&CONFIG)).unwrap();
    assert_eq!(stream.format(), FORMAT);
}

#[test]
fn a_stream_that_fails_to_open_is_closed() {
    let bench = Bench::detected();
    *bench.shared.fail.lock().unwrap() = Some(Set(SPEAKER));
    assert!(matches!(block_on(bench.device.open(&CONFIG)), Err(Error::Hardware(_))));
    assert_eq!(bench.take(), [Open(48_000), SetGain(0.0), Set(SPEAKER), Set(NONE), Close]);
    drop(bench.open());
}

#[test]
fn a_format_is_changed_with_the_outputs_on() {
    let bench = Bench::detected();
    let stream = bench.open();
    let format = Format { rate: 44_100, ..FORMAT };
    let stream = block_on(stream.reopen(&StreamConfig { format, ..CONFIG })).unwrap();
    assert_eq!(stream.format(), format);
    assert_eq!(bench.take(), [SetMute(true), Open(44_100), SetGain(0.0), SetMute(false)]);

    let format = Format { channels: 1, ..FORMAT };
    assert_eq!(block_on(stream.reopen(&StreamConfig { format, ..CONFIG })).err(), Some(Error::Unsupported));
    bench.hears(&[SetMute(true), Set(NONE), Close]);
}

#[test]
fn a_device_is_asked_only_for_what_it_has() {
    let bench = Bench::new(Info { gain: None, mute: None, detectable: NONE, ..info() });
    let open = |config: StreamConfig| block_on(bench.device.open(&config)).err();
    assert_eq!(open(StreamConfig { muted: true, ..CONFIG }), Some(Error::Unsupported));
    assert_eq!(open(StreamConfig { gain_db: -1.0, ..CONFIG }), Some(Error::Unsupported));
    assert_eq!(open(StreamConfig { format: Format { sample: Sample::S32, ..FORMAT }, ..CONFIG }), Some(Error::Unsupported));
    let stream = block_on(bench.device.open(&CONFIG)).unwrap();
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
    assert_eq!(block_on(bench.device.open(&CONFIG)).err(), Some(Error::Removed));
}

#[test]
fn info_must_not_contradict_itself() {
    started();
    let gain = Some(Gain { min_db: 0.0, max_db: -1.0, step_db: 1.0, fades: false });
    for info in [
        Info { outputs: NONE, detectable: NONE, always_on: NONE, ..info() },
        Info { outputs: SPEAKER, always_on: NONE, ..info() },
        Info { outputs: SPEAKER, detectable: NONE, ..info() },
        Info { gain, ..info() },
    ] {
        let (_jack, jack) = channel(1);
        let result = AudioDevice::register(Fake { info, shared: Arc::default(), jack });
        assert_eq!(result.err(), Some(Error::InvalidArgument));
    }
}

#[test]
fn formats_are_sets() {
    let range = FormatRange {
        rates: 44_100..=48_000,
        samples: Samples::S16 | Samples::S32,
        channels: Channels::STEREO | Channels::of(6),
    };
    let has = |rate, sample, channels| range.contains(&Format { rate, sample, channels });
    assert!(has(44_100, Sample::S16, 2) && has(48_000, Sample::S32, 6));
    assert!(!has(48_001, Sample::S16, 2) && !has(48_000, Sample::S24, 2));
    assert!(!has(48_000, Sample::S16, 1) && !has(48_000, Sample::S16, 0) && !has(48_000, Sample::S16, 9));
}
