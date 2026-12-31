/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The host with devices that have their ways.
 */

use std::sync::Mutex as StdMutex;
use std::time::Duration;
use std::vec;

use devkit::device::Error as DeviceError;
use devkit::device::block::{Kind, MediaInfo, Session};
use devkit::executor::block_on;
use devkit::{IoBuffer, hal};

use super::*;
use crate::device::{ConfigBuilder, Endpoint, Function, Running, Task};
use crate::host::tests::arrived;
use crate::host::{Host, Watch};
use crate::tests::cable::Cable;
use crate::tests::start_devices;
use crate::{EndpointType, Setup};

const TIMEOUT: Duration = Duration::from_secs(10);

const PASSED: Answer = Answer::Data(&[]);
const NO_MEDIUM: Answer = Answer::Sense(2, 0x3a, 0);
const CHANGED: Answer = Answer::Sense(6, 0x28, 0);
const INQUIRY: u8 = 0x12;
const DISK: Answer = Answer::Data(&[0, 0, 2, 2, 31]);
const REMOVABLE: Answer = Answer::Data(&[0, 0x80, 2, 2, 31]);
const CAPACITY: Answer = Answer::Data(&[0, 0, 0, 99, 0, 0, 2, 0]);

#[derive(Clone, Copy)]
enum Answer {
    /// Followed by an empty packet or a halt if the host wants more.
    Data(&'static [u8]),
    /// As much as the host wants.
    Zeros,
    Sense(u8, u8, u8),
    /// Halts before it takes or sends data, and before the status.
    Halts,
    /// In place of the status.
    Garbage,
    Never,
}

type Script = dyn Fn(u8, &[u8]) -> Answer + Send + Sync;

struct Device {
    script: Box<Script>,
    last: Option<u8>,
    log: StdMutex<Vec<(u8, Vec<u8>)>>,
    sense: StdMutex<[u8; 3]>,
    input: Option<Endpoint>,
    output: Option<Endpoint>,
    ready: Signal<()>,
}

impl Device {
    async fn command(&self) -> hal::Result<()> {
        let (input, output) = (self.input.as_ref().unwrap(), self.output.as_ref().unwrap());
        let mut buffer = vec![0; 512];
        let len = output.read(&mut buffer).await?;
        let Command { tag, length, is_in, lun, block, block_len } = Command::parse(&buffer[..len]).unwrap();
        let block = &block[..block_len.into()];
        let answer = if block[0] == 0x03 {
            let [key, code, qualifier] = std::mem::take(&mut *self.sense.lock().unwrap());
            let mut data = [0; 18];
            (data[0], data[2], data[7], data[12], data[13]) = (0xf0, key, 10, code, qualifier);
            input.write(&data, false).await?;
            Answer::Data(&[])
        } else {
            self.log.lock().unwrap().push((lun, block.to_vec()));
            (self.script)(lun, block)
        };
        let mut residue = 0;
        let mut result = CommandResult::Passed;
        match answer {
            _ if block[0] == 0x03 => {}
            Answer::Zeros if is_in => input.write(&vec![0; length as usize], false).await?,
            Answer::Data(data) if is_in => {
                let len = data.len().min(length as usize);
                residue = length - len as u32;
                input.write(&data[..len], false).await?;
            }
            Answer::Never => std::future::pending().await,
            Answer::Garbage => {
                input.write(&vec![0; length as usize], false).await?;
                return input.write(&[1, 2, 3], false).await;
            }
            Answer::Halts | Answer::Sense(..) => {
                residue = length;
                if let Answer::Sense(key, code, qualifier) = answer {
                    *self.sense.lock().unwrap() = [key, code, qualifier];
                    result = CommandResult::Failed;
                }
                if length != 0 {
                    self.halt(if is_in { input } else { output }).await;
                }
                if matches!(answer, Answer::Halts) {
                    self.halt(input).await;
                }
            }
            _ => {
                let mut left = length as usize;
                while left != 0 {
                    left -= output.read(&mut buffer).await?;
                }
            }
        }
        input.write(&Status { tag, residue, result }.to_bytes(), false).await
    }

    async fn halt(&self, endpoint: &Endpoint) {
        self.ready.try_take();
        endpoint.set_stall(true);
        self.ready.wait_async().await;
    }
}

impl Function for Device {
    fn describe(&mut self, config: &mut ConfigBuilder<'_>) {
        config.interface(CLASS_STORAGE, SUBCLASS_SCSI, PROTOCOL_BULK_ONLY, "");
        self.output = Some(config.endpoint(EndpointType::Bulk, false, 64, 0));
        self.input = Some(config.endpoint(EndpointType::Bulk, true, 64, 0));
    }

    fn run(self: Arc<Self>) -> Option<Task> {
        Some(Box::pin(async move {
            loop {
                self.ready.wait_async().await;
                while self.command().await.is_ok() {}
            }
        }))
    }

    fn configured(&self) {
        self.ready.signal(());
    }

    fn halt_cleared(&self, _address: u8) {
        self.ready.signal(());
    }

    fn control(&self, request: &Setup, data: &mut [u8]) -> Option<usize> {
        match request.request {
            REQ_GET_MAX_LUN => {
                data[0] = self.last?;
                Some(1)
            }
            REQ_RESET => {
                self.log.lock().unwrap().push((0, vec![]));
                self.input.as_ref().unwrap().restart();
                self.output.as_ref().unwrap().restart();
                Some(0)
            }
            _ => None,
        }
    }
}

struct Plugged {
    blocks: Vec<BlockDevice>,
    device: Arc<Device>,
    _running: Running,
    _host: (Host, Watch),
}

fn plugged(last: Option<u8>, script: impl Fn(u8, &[u8]) -> Answer + Send + Sync + 'static) -> Plugged {
    start_devices();
    let cable = Cable::<false>::new();
    let mut device = cable.device();
    let function = Device {
        script: Box::new(script),
        last,
        log: StdMutex::default(),
        sense: StdMutex::default(),
        input: None,
        output: None,
        ready: Signal::new(),
    };
    let function = device.add(function).unwrap();
    let running = device.start().unwrap();
    let host = cable.host();
    let mut watch = host.watch();
    let device = arrived(&mut watch);
    let blocks = in_time(register(&device));
    Plugged { blocks, device: function, _running: running, _host: (host, watch) }
}

impl Plugged {
    fn open(&self) -> Session {
        self.device.log.lock().unwrap().clear();
        self.blocks[0].open().unwrap()
    }

    /// The numbers of the commands since the last time. 0xee is a reset.
    fn log(&self) -> Vec<u8> {
        self.device.log.lock().unwrap().drain(..).map(|(_, block)| *block.first().unwrap_or(&0xee)).collect()
    }
}

fn in_time<T>(future: impl Future<Output = T>) -> T {
    block_on(timeout(TIMEOUT, future)).expect("it takes too long")
}

fn read(session: &Session, lba: u64, blocks: usize) -> devkit::device::Result<()> {
    let mut buffer = IoBuffer::new(blocks * session.info().block_size).unwrap();
    in_time(session.read(lba, &mut buffer))
}

fn write(session: &Session, blocks: usize) -> devkit::device::Result<()> {
    let buffer = IoBuffer::new(blocks * session.info().block_size).unwrap();
    in_time(session.write(0, &buffer))
}

/// How often this was called before.
fn counter() -> impl Fn() -> usize {
    let count = std::sync::atomic::AtomicUsize::new(0);
    move || count.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// A fixed disk of 100 blocks that does not tell its modes.
fn plain(block: &[u8]) -> Answer {
    match block[0] {
        INQUIRY => DISK,
        0x25 => CAPACITY,
        0x1a => Answer::Sense(5, 0x20, 0),
        0x28 => Answer::Zeros,
        _ => PASSED,
    }
}

#[test]
fn each_unit_is_a_block_device() {
    let plugged = plugged(Some(3), |lun, block| match (lun, block[0]) {
        (0 | 1, INQUIRY) => REMOVABLE,
        (2, INQUIRY) => Answer::Data(&[5, 0x80, 2, 2, 31]),
        (3, INQUIRY) => Answer::Data(&[0x7f, 0, 2, 2, 31]),
        (0, 0x00) => NO_MEDIUM,
        // Write-protected, with a cache, after a page of another kind.
        (_, 0x1a) => Answer::Data(&[11, 0, 0x80, 0, 1, 2, 9, 9, 8, 2, 4, 0]),
        _ => plain(block),
    });
    let [empty, full] = &plugged.blocks[..] else { panic!("{} units", plugged.blocks.len()) };
    assert_eq!((empty.media(), empty.info().removable, empty.info().kind), (None, true, Kind::UsbStorage));
    assert_eq!(full.media(), Some(MediaInfo { block_size: 512, blocks: 100, read_only: true }));
    assert!(plugged.device.log.lock().unwrap().iter().all(|(lun, block)| *lun < 2 || block[0] == INQUIRY));
}

#[test]
fn a_disk_that_starts_is_waited_for() {
    let count = counter();
    let plugged = plugged(None, move |_, block| match block[0] {
        0x00 => match count() {
            0 => Answer::Sense(6, 0x29, 0),
            1 => Answer::Sense(2, 4, 2),
            2 => Answer::Sense(2, 4, 1),
            3 => CHANGED,
            _ => PASSED,
        },
        _ => plain(block),
    });
    let media = MediaInfo { block_size: 512, blocks: 100, read_only: false };
    assert_eq!((plugged.blocks[0].media(), plugged.blocks[0].info().removable), (Some(media), false));
    assert_eq!(plugged.log()[..7], [INQUIRY, 0, 0, 0x1b, 0, 0, 0]);
    // It does not tell of a cache, so nothing is flushed.
    let session = plugged.open();
    write(&session, 1).unwrap();
    assert_eq!(plugged.log(), [0x2a]);
}

#[test]
fn a_command_that_fails_for_now_is_tried_again() {
    let count = counter();
    let plugged = plugged(None, move |_, block| match block[0] {
        0x28 => match count() {
            0 => Answer::Sense(6, 0x29, 0),
            1 => Answer::Garbage,
            3 => Answer::Sense(3, 0x11, 0),
            4 => Answer::Halts,
            _ => Answer::Zeros,
        },
        0x2a => Answer::Sense(7, 0x27, 0),
        _ => plain(block),
    });
    let session = plugged.open();
    read(&session, 0, 1).unwrap();
    assert_eq!(plugged.log(), [0x28, 0x28, 0xee, 0x28]);
    // A block that cannot be read stays so.
    assert_eq!(read(&session, 0, 1), Err(DeviceError::Hardware(hal::Error::Bus)));
    assert_eq!(plugged.log(), [0x28]);
    // One that says it passed without any data did not.
    read(&session, 0, 1).unwrap();
    assert_eq!(plugged.log(), [0x28, 0x28]);
    assert_eq!(write(&session, 1), Err(DeviceError::Unsupported));
}

#[test]
fn a_medium_that_is_swapped_ends_the_session() {
    let count = counter();
    let plugged = plugged(None, move |_, block| match block[0] {
        0x28 if count() == 1 => CHANGED,
        _ => plain(block),
    });
    let session = plugged.open();
    read(&session, 0, 1).unwrap();
    assert_eq!(read(&session, 0, 1), Err(DeviceError::Removed));
    let opened = || plugged.blocks[0].open();
    super::super::tests::wait_until("the new one is not seen", || opened().is_ok());
    read(&opened().unwrap(), 0, 1).unwrap();
}

#[test]
fn a_write_cache_is_flushed_if_it_can_be() {
    let count = counter();
    let plugged = plugged(None, move |_, block| match block[0] {
        0x1a => Answer::Data(&[23, 0, 0, 0, 8, 18, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        0x35 if count() == 1 => Answer::Sense(5, 0x20, 0),
        _ => plain(block),
    });
    let session = plugged.open();
    // Once for all of a write.
    write(&session, 100).unwrap();
    write(&session, 99).unwrap();
    write(&session, 1).unwrap();
    assert_eq!(plugged.log(), [0x2a, 0x35, 0x2a, 0x35, 0x2a]);
}

#[test]
fn blocks_may_be_large_and_many() {
    let plugged = plugged(None, |_, block| match block[0] {
        0x25 => Answer::Data(&[0xff, 0xff, 0xff, 0xff, 0, 0, 0x10, 0]),
        0x9e => Answer::Data(&[0, 0, 0, 1, 0, 0, 0, 0x1f, 0, 0, 0x10, 0]),
        0x88 => Answer::Zeros,
        _ => plain(block),
    });
    let session = plugged.open();
    assert_eq!(*session.info(), MediaInfo { block_size: 4096, blocks: 0x1_0000_0020, read_only: false });
    read(&session, 0xffff_ffff, 1).unwrap();
    read(&session, 0x1_0000_0000, 20).unwrap();
    read(&session, 1, 2).unwrap();
    let log = plugged.device.log.lock().unwrap();
    let blocks: Vec<_> = log.iter().map(|(_, block)| &block[..]).collect();
    let expected: [&[u8]; 4] = [
        &[0x88, 0, 0, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, 0, 0, 0, 1, 0, 0],
        &[0x88, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0],
        &[0x88, 0, 0, 0, 0, 1, 0, 0, 0, 16, 0, 0, 0, 4, 0, 0],
        &[0x28, 0, 0, 0, 0, 1, 0, 0, 2, 0],
    ];
    assert_eq!(blocks, expected);
}

#[test]
fn a_device_that_does_not_answer_is_let_go() {
    let plugged = plugged(None, |_, block| match block[0] {
        0x28 => Answer::Never,
        _ => plain(block),
    });
    let session = plugged.open();
    let mut buffer = IoBuffer::new(512).unwrap();
    let reading = session.read(0, &mut buffer);
    assert!(block_on(timeout(Duration::from_millis(50), reading)).is_err());
    drop(session);
    let Plugged { blocks, _running, _host, .. } = plugged;
    _running.stop();
    super::super::tests::wait_until("it stays", || blocks[0].is_removed());
}
