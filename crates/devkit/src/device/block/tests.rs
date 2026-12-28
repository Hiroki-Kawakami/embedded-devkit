/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::pin::pin;
use std::sync::Mutex as StdMutex;
use std::task::{Context, Poll, Waker};
use std::vec::Vec;

use super::*;
use crate::device::{Watch, started};
use crate::executor::block_on;
use crate::heap::tests::use_global_heap;
use crate::sync::{Receiver, Sender, Signal, channel};

enum Step {
    Insert(MediaInfo),
    Remove,
}

/// Has the numbers of the blocks as their bytes.
struct Fake {
    info: Info,
    steps: Receiver<Step>,
    done: Arc<Signal<()>>,
    /// An operation waits for it, if it is there.
    hold: Option<Arc<Signal<()>>>,
    fail: Arc<StdMutex<Option<Error>>>,
    written: Arc<StdMutex<Vec<(u64, usize)>>>,
}

impl Fake {
    async fn operate(&self) -> Result<()> {
        if let Some(hold) = &self.hold {
            hold.wait_async().await;
        }
        self.fail.lock().unwrap().take().map_or(Ok(()), Err)
    }
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, medium: &Medium) {
        while let Some(step) = self.steps.recv_async().await {
            match step {
                Step::Insert(info) => medium.inserted(info),
                Step::Remove => medium.removed().await,
            }
            self.done.signal(());
        }
    }

    async fn read(&self, lba: u64, mut out: IoSliceMut<'_>) -> Result<()> {
        self.operate().await?;
        for (i, block) in out.chunks_mut(512).enumerate() {
            block.fill((lba + i as u64) as u8);
        }
        Ok(())
    }

    async fn write(&self, lba: u64, data: IoSlice<'_>) -> Result<()> {
        self.operate().await?;
        self.written.lock().unwrap().push((lba, data.len()));
        Ok(())
    }
}

struct Bench {
    device: BlockDevice,
    steps: Sender<Step>,
    done: Arc<Signal<()>>,
    fail: Arc<StdMutex<Option<Error>>>,
    written: Arc<StdMutex<Vec<(u64, usize)>>>,
    events: Receiver<Event>,
    _watch: Watch,
}

fn events(device: &BlockDevice) -> (Receiver<Event>, Watch) {
    let (sender, events) = channel(8);
    let id = device.id();
    let watch = BlockDevice::watch(move |device, event| {
        if device.id() == id {
            let _ = sender.try_send(event);
        }
    });
    (events, watch)
}

impl Bench {
    fn new(hold: Option<Arc<Signal<()>>>) -> Self {
        started();
        let (steps, receiver) = channel(4);
        let (done, fail, written) = <(Arc<Signal<()>>, Arc<StdMutex<Option<Error>>>, Arc<StdMutex<Vec<_>>>)>::default();
        let device = BlockDevice::register(Fake {
            info: Info { kind: Kind::SdCard, removable: true },
            steps: receiver,
            done: done.clone(),
            hold,
            fail: fail.clone(),
            written: written.clone(),
        });
        let (events, _watch) = events(&device);
        assert_eq!(events.recv(), Some(Event::DeviceAdded));
        Self { device, steps, done, fail, written, events, _watch }
    }

    fn step(&self, step: Step) {
        assert!(self.steps.try_send(step).is_ok());
        self.done.wait();
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        self.device.remove();
    }
}

const MEDIA: MediaInfo = MediaInfo { block_size: 512, blocks: 100, read_only: false };

fn poll<T>(future: Pin<&mut impl Future<Output = T>>) -> Poll<T> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}

#[test]
fn a_medium_is_open_once_until_it_is_removed() {
    let _heap = use_global_heap();
    let bench = Bench::new(None);
    assert_eq!(bench.device.open().err(), Some(Error::NoMedia));
    assert_eq!(bench.device.media(), None);
    bench.step(Step::Insert(MEDIA));
    assert_eq!(bench.device.media(), Some(MEDIA));

    let session = bench.device.open().unwrap();
    assert_eq!(*session.info(), MEDIA);
    assert_eq!(bench.device.open().err(), Some(Error::InUse));
    drop(session);
    let session = bench.device.open().unwrap();
    assert!(!session.is_removed());

    bench.step(Step::Remove);
    assert!(session.is_removed());
    assert_eq!(bench.device.media(), None);
    assert_eq!(bench.device.open().err(), Some(Error::NoMedia));
    bench.step(Step::Insert(MEDIA));
    let mut buffer = IoBuffer::new(512).unwrap();
    assert_eq!(block_on(session.read(0, &mut buffer)), Err(Error::Removed));
    let next = bench.device.open().unwrap();
    drop(session);
    assert_eq!(bench.device.open().err(), Some(Error::InUse));
    block_on(next.read(0, &mut buffer)).unwrap();
}

#[test]
fn only_whole_blocks_of_the_medium_reach_the_driver() {
    let _heap = use_global_heap();
    let bench = Bench::new(None);
    bench.step(Step::Insert(MEDIA));
    let session = bench.device.open().unwrap();
    let mut buffer = IoBuffer::new(2048).unwrap();
    block_on(async {
        session.read(98, buffer.slice_mut(512..1536)).await.unwrap();
        assert_eq!([buffer[511], buffer[512], buffer[1024], buffer[1536]], [0, 98, 99, 0]);
        session.read(100, buffer.slice_mut(..0)).await.unwrap();
        for (lba, range) in [(97, 0..2048), (0, 0..100), (0, 2..514), (u64::MAX, 0..512)] {
            assert_eq!(session.read(lba, buffer.slice_mut(range.clone())).await, Err(Error::InvalidArgument));
            assert_eq!(session.write(lba, buffer.slice(range)).await, Err(Error::InvalidArgument));
        }
        session.write(5, &buffer).await.unwrap();
    });
    assert_eq!(*bench.written.lock().unwrap(), [(5, 2048)]);
    drop(session);

    bench.step(Step::Remove);
    bench.step(Step::Insert(MediaInfo { read_only: true, ..MEDIA }));
    let session = bench.device.open().unwrap();
    assert_eq!(block_on(session.write(5, &buffer)), Err(Error::Unsupported));
}

#[test]
fn a_medium_that_the_driver_finds_gone_ends_the_session() {
    let _heap = use_global_heap();
    let bench = Bench::new(None);
    bench.step(Step::Insert(MEDIA));
    let session = bench.device.open().unwrap();
    let mut buffer = IoBuffer::new(512).unwrap();
    let hardware = Error::Hardware(crate::hal::Error::Bus);
    *bench.fail.lock().unwrap() = Some(hardware);
    assert_eq!(block_on(session.read(0, &mut buffer)), Err(hardware));
    block_on(session.read(0, &mut buffer)).unwrap();
    *bench.fail.lock().unwrap() = Some(Error::Removed);
    assert_eq!(block_on(session.read(0, &mut buffer)), Err(Error::Removed));
    assert_eq!(block_on(session.read(0, &mut buffer)), Err(Error::Removed));
    assert_eq!(bench.device.open().err(), Some(Error::NoMedia));
}

#[test]
fn removal_waits_for_the_operation() {
    let _heap = use_global_heap();
    let hold = Arc::new(Signal::new());
    let bench = Bench::new(Some(hold.clone()));
    bench.step(Step::Insert(MEDIA));
    let session = bench.device.open().unwrap();
    let mut buffer = IoBuffer::new(512).unwrap();
    {
        let mut read = pin!(session.read(0, &mut buffer));
        assert!(poll(read.as_mut()).is_pending());
        assert!(bench.steps.try_send(Step::Remove).is_ok());
        assert_eq!(bench.events.recv(), Some(Event::MediaInserted));
        assert_eq!(bench.events.recv(), Some(Event::MediaRemoved));
        assert!(bench.done.try_take().is_none());
        *bench.fail.lock().unwrap() = Some(Error::Hardware(crate::hal::Error::Timeout));
        hold.signal(());
        assert_eq!(block_on(read), Err(Error::Removed));
    }
    bench.done.wait();
}

#[test]
fn removing_the_device_ends_its_medium() {
    let _heap = use_global_heap();
    let bench = Bench::new(None);
    bench.step(Step::Insert(MEDIA));
    let session = bench.device.open().unwrap();
    bench.device.remove();
    assert_eq!(bench.device.media(), None);
    assert_eq!(bench.device.open().err(), Some(Error::Removed));
    let mut buffer = IoBuffer::new(512).unwrap();
    assert_eq!(block_on(session.read(0, &mut buffer)), Err(Error::Removed));
    let heard = [(); 3].map(|()| bench.events.recv().unwrap());
    assert_eq!(heard, [Event::MediaInserted, Event::MediaRemoved, Event::DeviceRemoved]);
}

#[test]
fn watches_hear_of_each_medium() {
    let _heap = use_global_heap();
    let bench = Bench::new(None);
    bench.step(Step::Insert(MEDIA));
    let (late, _watch) = events(&bench.device);
    assert_eq!([late.recv(), late.recv()], [Some(Event::DeviceAdded), Some(Event::MediaInserted)]);

    // Another one, without `removed` in between.
    bench.step(Step::Insert(MEDIA));
    let session = bench.device.open().unwrap();
    *bench.fail.lock().unwrap() = Some(Error::Removed);
    let mut buffer = IoBuffer::new(512).unwrap();
    assert_eq!(block_on(session.read(0, &mut buffer)), Err(Error::Removed));
    bench.step(Step::Remove);
    bench.step(Step::Remove);
    bench.step(Step::Insert(MEDIA));
    let heard = [(); 4].map(|()| late.recv().unwrap());
    assert_eq!(heard, [Event::MediaRemoved, Event::MediaInserted, Event::MediaRemoved, Event::MediaInserted]);
    bench.device.remove();
    assert_eq!([late.recv(), late.recv()], [Some(Event::MediaRemoved), Some(Event::DeviceRemoved)]);
}
