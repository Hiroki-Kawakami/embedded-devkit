/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The host and the device against each other.
 */

use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use std::vec::Vec;

use alloc::sync::Arc;
use devkit::device::block::{BlockDevice, Kind, MediaInfo, Session};
use devkit::device::{Error, Result};
use devkit::executor::{block_on, timeout};
use devkit::sync::Signal;
use devkit::{IoBuffer, IoSlice, IoSliceMut, hal};

use super::device::{BlockDisk, Disk, Msc};
use super::host::register;
use crate::device::Running;
use crate::host::tests::arrived;
use crate::host::{Device, Host, Watch};
use crate::tests::cable::Cable;
use crate::tests::start_devices;

const TIMEOUT: Duration = Duration::from_secs(10);
const BUFFER: usize = 4096;

#[derive(Default)]
pub(super) struct Shared {
    pub media: StdMutex<Option<MediaInfo>>,
    pub bytes: StdMutex<Vec<u8>>,
    pub error: StdMutex<Option<Error>>,
    /// Reads wait for it, if it is there.
    pub hold: StdMutex<Option<Arc<Signal<()>>>>,
    pub releases: AtomicUsize,
    pub flushes: AtomicUsize,
    is_released: AtomicBool,
}

#[derive(Clone, Default)]
pub(super) struct RamDisk(pub Arc<Shared>);

impl RamDisk {
    pub fn new(blocks: usize) -> Self {
        let disk = Self::default();
        disk.insert(blocks, false);
        disk
    }

    pub fn insert(&self, blocks: usize, read_only: bool) {
        *self.0.bytes.lock().unwrap() = (0..blocks * 512).map(|at| (at / 512 + at % 512) as u8).collect();
        *self.0.media.lock().unwrap() = Some(MediaInfo { block_size: 512, blocks: blocks as u64, read_only });
    }
}

impl Disk for RamDisk {
    fn media(&self) -> Option<MediaInfo> {
        self.0.is_released.store(false, Ordering::Relaxed);
        *self.0.media.lock().unwrap()
    }

    async fn read(&self, lba: u64, mut out: IoSliceMut<'_>) -> Result<()> {
        assert!(!self.0.is_released.load(Ordering::Relaxed));
        let hold = self.0.hold.lock().unwrap().clone();
        if let Some(hold) = hold {
            hold.wait_async().await;
        }
        if let Some(error) = self.0.error.lock().unwrap().take() {
            return Err(error);
        }
        let start = lba as usize * 512;
        let len = out.len();
        out.copy_from_slice(&self.0.bytes.lock().unwrap()[start..start + len]);
        Ok(())
    }

    async fn write(&self, lba: u64, data: IoSlice<'_>) -> Result<()> {
        assert!(!self.0.is_released.load(Ordering::Relaxed));
        if let Some(error) = self.0.error.lock().unwrap().take() {
            return Err(error);
        }
        let start = lba as usize * 512;
        self.0.bytes.lock().unwrap()[start..start + data.len()].copy_from_slice(&data);
        Ok(())
    }

    async fn flush(&self) -> Result<()> {
        self.0.flushes.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    fn released(&self) {
        self.0.is_released.store(true, Ordering::Relaxed);
        self.0.releases.fetch_add(1, Ordering::Relaxed);
    }
}

pub(super) struct Plugged<D> {
    pub msc: Arc<Msc<D>>,
    pub running: Running,
    pub watch: Watch,
    pub device: Device,
    pub _host: Host,
}

pub(super) fn plugged<const HIGH: bool, D: Disk>(cable: &Cable<HIGH>, disk: D) -> Plugged<D> {
    start_devices();
    let mut device = cable.device();
    let msc = device.add(Msc::with_buffers(disk, BUFFER).unwrap()).unwrap();
    let running = device.start().unwrap();
    let host = cable.host();
    let mut watch = host.watch();
    let device = arrived(&mut watch);
    Plugged { msc, running, watch, device, _host: host }
}

pub(super) fn wait_until(what: &str, condition: impl Fn() -> bool) {
    let end = Instant::now() + TIMEOUT;
    while !condition() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn in_time<T>(future: impl Future<Output = T>) -> T {
    block_on(timeout(TIMEOUT, future)).expect("it takes too long")
}

fn read(session: &Session, lba: u64, len: usize) -> Result<Vec<u8>> {
    let mut buffer = IoBuffer::new(len).unwrap();
    in_time(session.read(lba, &mut buffer))?;
    Ok(buffer.to_vec())
}

fn only(blocks: Vec<BlockDevice>) -> BlockDevice {
    let [block] = blocks.try_into().ok().expect("not one block device");
    block
}

fn blocks_are_moved_at<const HIGH: bool>() {
    let cable = Cable::<HIGH>::new();
    let disk = RamDisk::new(400);
    let plugged = plugged(&cable, disk.clone());
    let block = only(in_time(register(&plugged.device)));
    assert_eq!((block.info().kind, block.info().removable), (Kind::UsbStorage, true));
    assert_eq!(block.media(), Some(MediaInfo { block_size: 512, blocks: 400, read_only: false }));
    assert!(plugged.msc.is_in_use());
    let session = block.open().unwrap();

    // More than a buffer of the device, and than a command.
    for (lba, blocks) in [(0, 1), (399, 1), (3, 8), (5, 21), (1, 300)] {
        let expected = disk.0.bytes.lock().unwrap()[lba * 512..(lba + blocks) * 512].to_vec();
        assert!(read(&session, lba as u64, blocks * 512).unwrap() == expected, "{blocks} blocks at {lba}");
    }
    let mut data = IoBuffer::new(200 * 512).unwrap();
    data.iter_mut().enumerate().for_each(|(at, byte)| *byte = (at / 7) as u8);
    in_time(session.write(100, &data)).unwrap();
    assert!(disk.0.bytes.lock().unwrap()[100 * 512..300 * 512] == data[..]);
    assert_eq!(disk.0.flushes.load(Ordering::Relaxed), 1);
    in_time(session.write(0, data.slice(..512))).unwrap();
    assert!(disk.0.bytes.lock().unwrap()[..512] == data[..512]);
}

#[test]
fn blocks_are_moved() {
    blocks_are_moved_at::<true>();
    blocks_are_moved_at::<false>();
}

#[test]
fn a_disk_that_fails_does_not_stop_the_next_command() {
    let cable = Cable::<true>::new();
    let disk = RamDisk::new(200);
    let plugged = plugged(&cable, disk.clone());
    let block = only(in_time(register(&plugged.device)));
    let session = block.open().unwrap();
    let fail = || *disk.0.error.lock().unwrap() = Some(Error::Hardware(hal::Error::Timeout));
    fail();
    assert_eq!(read(&session, 0, 100 * 512).err(), Some(Error::Hardware(hal::Error::Bus)));
    assert!(read(&session, 0, 100 * 512).is_ok());
    fail();
    let data = IoBuffer::new(100 * 512).unwrap();
    assert_eq!(in_time(session.write(0, &data)), Err(Error::Hardware(hal::Error::Bus)));
    in_time(session.write(0, &data)).unwrap();
    assert!(disk.0.bytes.lock().unwrap()[..100 * 512].iter().all(|byte| *byte == 0));
}

#[test]
fn a_transfer_that_is_dropped_does_not_stop_the_next_one() {
    let cable = Cable::<true>::new();
    let disk = RamDisk::new(200);
    let plugged = plugged(&cable, disk.clone());
    let block = only(in_time(register(&plugged.device)));
    let session = block.open().unwrap();
    let hold = Arc::new(Signal::new());
    *disk.0.hold.lock().unwrap() = Some(hold.clone());
    let mut buffer = IoBuffer::new(100 * 512).unwrap();
    // Before the first block, and between two.
    for holds in [0, 1] {
        (0..holds).for_each(|_| hold.signal(()));
        let read = session.read(0, &mut buffer);
        assert!(block_on(timeout(Duration::from_millis(50), read)).is_err());
        *disk.0.hold.lock().unwrap() = None;
        hold.signal(());
        let expected = disk.0.bytes.lock().unwrap()[512..101 * 512].to_vec();
        assert!(self::read(&session, 1, 100 * 512).unwrap() == expected);
        hold.try_take();
        *disk.0.hold.lock().unwrap() = Some(hold.clone());
    }
}

#[test]
fn media_come_and_go() {
    let cable = Cable::<true>::new();
    let disk = RamDisk::default();
    let plugged = plugged(&cable, disk.clone());
    let block = only(in_time(register(&plugged.device)));
    assert_eq!((block.media(), block.open().err()), (None, Some(Error::NoMedia)));
    disk.insert(100, true);
    wait_until("the medium is not seen", || block.media().is_some());
    let session = block.open().unwrap();
    assert!(session.info().read_only);
    let data = IoBuffer::new(512).unwrap();
    assert_eq!(in_time(session.write(0, &data)), Err(Error::Unsupported));

    // The device takes it, and shows it again.
    in_time(plugged.msc.eject());
    assert_eq!((plugged.msc.is_in_use(), disk.0.releases.load(Ordering::Relaxed)), (false, 1));
    assert_eq!(read(&session, 0, 512), Err(Error::Removed));
    wait_until("the medium is still there", || block.media().is_none());
    assert!(!plugged.msc.is_in_use());
    plugged.msc.insert();
    wait_until("the medium does not come back", || block.media().is_some());
    assert!(session.is_removed());
    assert!(read(&block.open().unwrap(), 0, 512).is_ok());
}

#[test]
fn a_device_that_is_unplugged_lets_go() {
    let cable = Cable::<true>::new();
    let disk = RamDisk::new(100);
    let mut plugged = plugged(&cable, disk.clone());
    let block = only(in_time(register(&plugged.device)));
    let session = block.open().unwrap();
    cable.plug(false);
    in_time(plugged.device.gone());
    assert_eq!(read(&session, 0, 512), Err(Error::Removed));
    wait_until("the block device stays", || block.is_removed());
    wait_until("the disk is not released", || disk.0.releases.load(Ordering::Relaxed) == 1);
    in_time(plugged.watch.next());

    // An operation of the disk may run as the device stops.
    cable.plug(true);
    let device = arrived(&mut plugged.watch);
    let block = only(in_time(register(&device)));
    *disk.0.hold.lock().unwrap() = Some(Arc::new(Signal::new()));
    let session = block.open().unwrap();
    let mut buffer = IoBuffer::new(512).unwrap();
    let _ = block_on(timeout(Duration::from_millis(50), session.read(0, &mut buffer)));
    plugged.running.stop();
    assert_eq!(disk.0.releases.load(Ordering::Relaxed), 2);
    assert!(!plugged.msc.is_in_use());
}

/// A block device of this chip.
struct Card(RamDisk);

impl devkit::device::block::Driver for Card {
    fn info(&self) -> &devkit::device::block::Info {
        &devkit::device::block::Info { kind: Kind::SdCard, removable: true }
    }

    async fn run(&self, medium: &devkit::device::block::Medium) {
        medium.inserted(self.0.media().unwrap());
        std::future::pending().await
    }

    async fn read(&self, lba: u64, out: IoSliceMut<'_>) -> Result<()> {
        Disk::read(&self.0, lba, out).await
    }

    async fn write(&self, lba: u64, data: IoSlice<'_>) -> Result<()> {
        Disk::write(&self.0, lba, data).await
    }
}

#[test]
fn a_block_device_is_for_one_at_a_time() {
    let cable = Cable::<true>::new();
    start_devices();
    let card = BlockDevice::register(Card(RamDisk::new(64)));
    wait_until("no medium", || card.media().is_some());
    let ours = card.open().unwrap();
    let plugged = plugged(&cable, BlockDisk::new(card.clone()));
    let block = only(in_time(register(&plugged.device)));
    assert_eq!(block.media(), None);
    drop(ours);
    wait_until("the host does not see it", || block.media().is_some());
    assert_eq!(card.open().err(), Some(Error::InUse));
    let expected: Vec<u8> = (0..512).map(|at| (at + 2) as u8).collect();
    assert!(read(&block.open().unwrap(), 2, 512).unwrap() == expected);
    in_time(plugged.msc.eject());
    let ours = card.open().unwrap();
    plugged.msc.insert();
    wait_until("the host still has it", || block.media().is_none());
    drop(ours);
    wait_until("the host does not see it again", || block.media().is_some());
    card.remove();
    wait_until("the host sees what is gone", || block.media().is_none());
}
