/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A unit of an interface, as the driver of a block device.
 */

use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use devkit::device::block::{Driver, Info, Kind, MediaInfo, Medium};
use devkit::device::{self, Error as DeviceError};
use devkit::executor::{sleep, timeout};
use devkit::sync::Signal;
use devkit::time::Duration;
use devkit::{IoBuffer, IoSlice, IoSliceMut, hal, info, warn};

use super::super::scsi::*;
use super::SharedTransport;
use super::transport::{Data, Fault};
use crate::host::Error;

const POLL_PERIOD: Duration = Duration::from_secs(1);
/// How often a unit that starts is asked whether it is ready.
const STARTING_PERIOD: Duration = Duration::from_millis(100);
/// Of a command, which some devices limit to little more.
const MAX_TRANSFER: usize = 64 * 1024;
const ATTEMPTS: usize = 3;

const INQUIRY_BYTES: usize = 36;
/// Of a mode sense command. Some devices only answer this length.
const MODE_BYTES: usize = 192;
const CAPACITY_BYTES: usize = 32;

type Result<T> = core::result::Result<T, Fault>;

pub struct Unit {
    transport: SharedTransport,
    number: u8,
    info: Info,
    /// Of the medium that is there, as the next.
    block_size: AtomicUsize,
    has_write_cache: AtomicBool,
    /// An operation found that the medium is gone, or another one.
    lost: Signal<()>,
    /// It is known what is in it.
    is_settled: Arc<Signal<()>>,
}

enum Found {
    Media(MediaInfo),
    Nothing,
    Starting,
}

impl Unit {
    /// `None` if it is no disk.
    pub async fn new(
        transport: &SharedTransport,
        number: u8,
        is_settled: &Arc<Signal<()>>,
    ) -> crate::host::Result<Option<Self>> {
        let mut unit = Self {
            transport: transport.clone(),
            number,
            info: Info { kind: Kind::UsbStorage, removable: false },
            block_size: AtomicUsize::new(0),
            has_write_cache: AtomicBool::new(false),
            lost: Signal::new(),
            is_settled: is_settled.clone(),
        };
        let mut buffer = IoBuffer::new(INQUIRY_BYTES)?;
        let len = match unit.ask(&[INQUIRY, 0, 0, 0, INQUIRY_BYTES as u8, 0], &mut buffer, INQUIRY_BYTES).await {
            Ok(len) => len,
            Err(Fault::Usb(error)) => return Err(error),
            Err(Fault::Sense(_)) => return Err(Error::InvalidResponse),
        };
        if len < 5 {
            return Err(Error::InvalidResponse);
        }
        // With the qualifier, which is not 0 if there is no such unit.
        if ![TYPE_DISK, TYPE_OPTICAL_DISK].contains(&buffer[0]) {
            info!("storage unit {number} is no disk, but of type {:#04x}", buffer[0]);
            return Ok(None);
        }
        unit.info.removable = buffer[1] & 0x80 != 0;
        Ok(Some(unit))
    }

    async fn run_once(&self, block: &[u8], data: Data<'_>) -> Result<usize> {
        let mut transport = self.transport.lock_async().await;
        transport.as_mut().ok_or(Error::NoDevice)?.run(self.number, block, data).await
    }

    async fn command(&self, block: &[u8]) -> Result<()> {
        self.run_once(block, Data::None).await.map(|_| ())
    }

    /// Returns how much there was of `len` bytes.
    async fn ask(&self, block: &[u8], buffer: &mut IoBuffer, len: usize) -> Result<usize> {
        let mut attempt = 1;
        loop {
            match self.run_once(block, Data::In(buffer.slice_mut(..len))).await {
                Err(fault) if attempt < ATTEMPTS && may_pass(&fault) => attempt += 1,
                result => return result,
            }
        }
    }

    async fn look(&self) -> Result<Found> {
        for attempt in 1.. {
            match self.command(&[TEST_UNIT_READY, 0, 0, 0, 0, 0]).await {
                Ok(()) => break,
                // It tells of a new medium, or of its reset.
                Err(Fault::Sense(Sense { key: UNIT_ATTENTION, .. })) if attempt < ATTEMPTS => {}
                Err(Fault::Sense(Sense::NEEDS_START)) => {
                    self.command(&[START_STOP_UNIT, 0, 0, 0, START, 0]).await?;
                    return Ok(Found::Starting);
                }
                Err(Fault::Sense(Sense::BECOMING_READY)) => return Ok(Found::Starting),
                Err(Fault::Sense(Sense { key: NOT_READY, .. })) => return Ok(Found::Nothing),
                Err(fault) => return Err(fault),
            }
        }
        let mut buffer = IoBuffer::new(MODE_BYTES).map_err(Error::from)?;
        let Some((blocks, block_size)) = self.capacity(&mut buffer).await? else {
            return Err(Error::InvalidResponse.into());
        };
        let (read_only, has_write_cache) = self.modes(&mut buffer).await?;
        self.has_write_cache.store(has_write_cache, Ordering::Relaxed);
        self.block_size.store(block_size, Ordering::Relaxed);
        Ok(Found::Media(MediaInfo { block_size, blocks, read_only }))
    }

    async fn capacity(&self, buffer: &mut IoBuffer) -> Result<Option<(u64, usize)>> {
        let len = self.ask(&[READ_CAPACITY_10, 0, 0, 0, 0, 0, 0, 0, 0, 0], buffer, 8).await?;
        if len < 8 {
            return Ok(None);
        }
        let (mut last, mut size) = (u32_at(buffer, 0).into(), u32_at(buffer, 4));
        if last == u64::from(u32::MAX) {
            let mut block = [0; 16];
            (block[0], block[1], block[13]) = (SERVICE_ACTION_IN_16, READ_CAPACITY_16, CAPACITY_BYTES as u8);
            if self.ask(&block, buffer, CAPACITY_BYTES).await? < 12 {
                return Ok(None);
            }
            (last, size) = (u64_at(buffer, 0), u32_at(buffer, 8));
        }
        let is_valid = size.is_power_of_two() && size as usize <= MAX_TRANSFER && last != u64::MAX;
        Ok(is_valid.then(|| (last + 1, size as usize)))
    }

    /// Whether the medium is read-only, and whether the unit caches writes. Those
    /// that do not tell are taken for neither.
    async fn modes(&self, buffer: &mut IoBuffer) -> Result<(bool, bool)> {
        let len = match self.ask(&[MODE_SENSE_6, 0, PAGE_ALL, 0, MODE_BYTES as u8, 0], buffer, MODE_BYTES).await {
            Ok(len) => len,
            Err(Fault::Usb(Error::NoDevice)) => return Err(Error::NoDevice.into()),
            Err(_) => 0,
        };
        if len < 4 {
            return Ok((false, false));
        }
        let bytes = &buffer[..len.min(usize::from(buffer[0]) + 1)];
        let mut pages = bytes.get(4 + usize::from(buffer[3])..).unwrap_or(&[]);
        let mut has_write_cache = false;
        while let [code, len, rest @ ..] = pages {
            if code & 0x3f == PAGE_CACHING {
                has_write_cache = rest.first().is_some_and(|flags| flags & WRITE_CACHE_ENABLED != 0);
            }
            pages = rest.get(usize::from(*len)..).unwrap_or(&[]);
        }
        Ok((buffer[2] & WRITE_PROTECTED != 0, has_write_cache))
    }

    /// Returns once the medium is gone, or another one.
    async fn watch(&self) {
        loop {
            if !self.info.removable {
                return self.lost.wait_async().await;
            }
            if timeout(POLL_PERIOD, self.lost.wait_async()).await.is_ok() {
                return;
            }
            if let Err(fault) = self.command(&[TEST_UNIT_READY, 0, 0, 0, 0, 0]).await
                && is_lost(&fault)
            {
                return;
            }
        }
    }

    /// Blocks from `lba` on, `count` of them at a time.
    async fn transfer(&self, op: [u8; 2], lba: u64, count: usize, mut data: Data<'_>) -> device::Result<()> {
        let [short, long] = op;
        let mut block = [0; 16];
        let len = if lba + count as u64 <= u32::MAX.into() {
            block[0] = short;
            block[2..6].copy_from_slice(&(lba as u32).to_be_bytes());
            block[7..9].copy_from_slice(&(count as u16).to_be_bytes());
            10
        } else {
            block[0] = long;
            block[2..10].copy_from_slice(&lba.to_be_bytes());
            block[10..14].copy_from_slice(&(count as u32).to_be_bytes());
            16
        };
        let expected = match &data {
            Data::None => 0,
            Data::In(buffer) => buffer.len(),
            Data::Out(data) => data.len(),
        };
        let mut attempt = 1;
        loop {
            let part = match &mut data {
                Data::None => Data::None,
                Data::In(buffer) => Data::In(buffer.slice_mut(..)),
                Data::Out(data) => Data::Out(data.slice(..)),
            };
            let fault = match self.run_once(&block[..len], part).await {
                Ok(moved) if moved == expected => return Ok(()),
                Ok(_) => Error::InvalidResponse.into(),
                Err(fault) => fault,
            };
            if is_lost(&fault) {
                self.lost.signal(());
                return Err(DeviceError::Removed);
            }
            if attempt == ATTEMPTS || !may_pass(&fault) {
                warn!("storage unit {}: {fault:x?} for command {:#04x}", self.number, block[0]);
                return Err(device_error(fault));
            }
            attempt += 1;
        }
    }
}

/// Whether the same command may do another time. One that took too long is not
/// tried for as long again.
fn may_pass(fault: &Fault) -> bool {
    match fault {
        Fault::Usb(error) => !matches!(error, Error::NoDevice | Error::NoMemory | Error::Timeout),
        Fault::Sense(sense) => matches!(sense.key, UNIT_ATTENTION | ABORTED_COMMAND),
    }
}

fn is_lost(fault: &Fault) -> bool {
    match fault {
        Fault::Usb(error) => *error == Error::NoDevice,
        Fault::Sense(sense) => {
            *sense == Sense::MEDIUM_CHANGED || (sense.key, sense.code) == (NOT_READY, Sense::NO_MEDIUM.code)
        }
    }
}

fn device_error(fault: Fault) -> DeviceError {
    match fault {
        Fault::Usb(Error::NoMemory) => DeviceError::NoMemory,
        Fault::Usb(Error::Timeout) => hal::Error::Timeout.into(),
        Fault::Sense(Sense { key: DATA_PROTECT, .. }) => DeviceError::Unsupported,
        Fault::Sense(Sense { key: ILLEGAL_REQUEST, .. }) => DeviceError::InvalidArgument,
        _ => hal::Error::Bus.into(),
    }
}

impl Driver for Unit {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, medium: &Medium) {
        let mut is_failing = false;
        loop {
            self.lost.try_take();
            let found = self.look().await;
            let is_starting = matches!(found, Ok(Found::Starting));
            if let Err(fault) = &found
                && !is_failing
                && !is_lost(fault)
            {
                warn!("storage unit {}: {fault:x?} as it starts", self.number);
            }
            is_failing = found.is_err();
            if let Ok(Found::Media(media)) = found {
                info!("storage unit {}: {} blocks of {} bytes", self.number, media.blocks, media.block_size);
                medium.inserted(media);
                self.is_settled.signal(());
                self.watch().await;
                info!("storage unit {}: removed", self.number);
                medium.removed().await;
                continue;
            }
            if !is_starting {
                self.is_settled.signal(());
            }
            sleep(if is_starting { STARTING_PERIOD } else { POLL_PERIOD }).await;
        }
    }

    async fn read(&self, lba: u64, mut out: IoSliceMut<'_>) -> device::Result<()> {
        let block_size = self.block_size.load(Ordering::Relaxed);
        let (mut at, mut lba) = (0, lba);
        while at < out.len() {
            let len = (out.len() - at).min(MAX_TRANSFER);
            let part = Data::In(out.slice_mut(at..at + len));
            self.transfer([READ_10, READ_16], lba, len / block_size, part).await?;
            at += len;
            lba += (len / block_size) as u64;
        }
        Ok(())
    }

    async fn write(&self, lba: u64, data: IoSlice<'_>) -> device::Result<()> {
        let block_size = self.block_size.load(Ordering::Relaxed);
        let (mut at, mut lba) = (0, lba);
        while at < data.len() {
            let len = (data.len() - at).min(MAX_TRANSFER);
            let part = Data::Out(data.slice(at..at + len));
            self.transfer([WRITE_10, WRITE_16], lba, len / block_size, part).await?;
            at += len;
            lba += (len / block_size) as u64;
        }
        if !self.has_write_cache.load(Ordering::Relaxed) {
            return Ok(());
        }
        match self.transfer([SYNCHRONIZE_CACHE_10, SYNCHRONIZE_CACHE_16], 0, 0, Data::None).await {
            // Some that say they have a cache do not know the command.
            Err(DeviceError::InvalidArgument) => {
                self.has_write_cache.store(false, Ordering::Relaxed);
                Ok(())
            }
            result => result,
        }
    }
}
