/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The commands of the host, one at a time.
 */

use alloc::vec::Vec;
use core::sync::atomic::Ordering;

use devkit::device::block::MediaInfo;
use devkit::device::{self, Error};
use devkit::executor::join;
use devkit::{IoBuffer, hal};

use super::super::scsi::*;
use super::super::{COMMAND_BYTES, Command, CommandResult, Status};
use super::{Disk, Msc, SECTOR};

const INQUIRY_BYTES: usize = 36;
const VERSION_SPC_2: u8 = 0x04;
const RESPONSE_FORMAT: u8 = 0x02;
const NO_UNIT: u8 = 0x7f;
const FORMATTED: u32 = 0x02 << 24;
const CACHING_PAGE_BYTES: usize = 20;

enum Outcome {
    Passed,
    Failed(Sense),
    /// The host expects data of another kind or length than the command has.
    PhaseError,
}

impl From<Sense> for Outcome {
    fn from(sense: Sense) -> Self {
        Self::Failed(sense)
    }
}

/// The data of a command.
struct Exchange<'a, D> {
    msc: &'a Msc<D>,
    epoch: u32,
    is_in: bool,
    /// What the host still expects to be moved.
    left: usize,
    /// The host sent less than it said.
    is_cut: bool,
}

impl<D: Disk> Exchange<'_, D> {
    fn check(&self) -> hal::Result<()> {
        if self.msc.epoch.load(Ordering::Relaxed) == self.epoch { Ok(()) } else { Err(hal::Error::Closed) }
    }

    async fn send(&mut self, data: &[u8]) -> hal::Result<()> {
        self.check()?;
        self.msc.endpoints()?.0.write(data, false).await?;
        self.left -= data.len();
        Ok(())
    }

    /// Fills `buffer`, unless `is_cut` then.
    async fn receive(&mut self, buffer: &mut [u8]) -> hal::Result<()> {
        self.check()?;
        let len = self.msc.endpoints()?.1.read(buffer).await?;
        self.is_cut = len < buffer.len().min(self.left);
        self.left -= len.min(self.left);
        Ok(())
    }

    /// Data for a host that takes less, too.
    async fn reply(&mut self, data: &[u8], allocated: usize) -> hal::Result<Outcome> {
        if !self.is_in && self.left != 0 {
            return Ok(Outcome::PhaseError);
        }
        let len = data.len().min(allocated).min(self.left);
        if len != 0 {
            self.send(&data[..len]).await?;
        }
        Ok(Outcome::Passed)
    }

    /// Moves on to the status, whatever the host still expects.
    async fn finish(&mut self, buffer: &mut [u8]) -> hal::Result<()> {
        if self.left == 0 || self.is_cut {
            return Ok(());
        }
        let (input, output) = self.msc.endpoints()?;
        if self.is_in {
            self.check()?;
            self.msc.cleared.try_take();
            input.set_stall(true);
            self.msc.cleared.wait_async().await;
            return self.check();
        }
        let residue = self.left;
        while self.left != 0 && !self.is_cut {
            let packet = output.max_packet().max(1);
            let len = self.left.min(buffer.len()).next_multiple_of(packet).min(buffer.len());
            self.receive(&mut buffer[..len]).await?;
        }
        self.left = residue;
        Ok(())
    }
}

impl<D: Disk> Msc<D> {
    /// An error if the endpoints were closed or stalled, and nothing can be done
    /// before `ready`.
    pub(super) async fn command(&self, buffers: &mut [IoBuffer; 2]) -> hal::Result<()> {
        if self.is_wedged.load(Ordering::Relaxed) {
            return Err(hal::Error::Closed);
        }
        let epoch = self.epoch.load(Ordering::Relaxed);
        let (input, output) = self.endpoints()?;
        let packet = output.max_packet();
        if packet < COMMAND_BYTES {
            return Err(hal::Error::Closed);
        }
        let len = output.read(&mut buffers[0][..packet]).await?;
        let Some(command) = Command::parse(&buffers[0][..len]) else {
            devkit::warn!("storage: no command, but {len} bytes");
            self.is_wedged.store(true, Ordering::Relaxed);
            self.wedge();
            return Err(hal::Error::Closed);
        };
        let left = command.length as usize;
        let mut exchange = Exchange { msc: self, epoch, is_in: command.is_in, left, is_cut: false };
        let outcome = self.execute(&command, &mut exchange, buffers).await?;
        exchange.finish(&mut buffers[0]).await?;
        let result = match outcome {
            Outcome::Passed => CommandResult::Passed,
            Outcome::Failed(sense) => {
                self.state.lock().sense = sense;
                CommandResult::Failed
            }
            Outcome::PhaseError => CommandResult::PhaseError,
        };
        exchange.check()?;
        let status = Status { tag: command.tag, residue: exchange.left as u32, result };
        input.write(&status.to_bytes(), false).await
    }

    async fn execute(
        &self,
        command: &Command,
        exchange: &mut Exchange<'_, D>,
        buffers: &mut [IoBuffer; 2],
    ) -> hal::Result<Outcome> {
        let block = &command.block;
        let has_unit = command.lun == 0;
        match block[0] {
            INQUIRY if block[1] & 1 != 0 => return Ok(Sense::INVALID_FIELD.into()),
            INQUIRY => return exchange.reply(&self.inquiry(has_unit), u16_at(block, 3).into()).await,
            REQUEST_SENSE => {
                let sense = if has_unit { self.take_sense() } else { Sense::UNKNOWN_LUN };
                return exchange.reply(&sense.to_bytes(), block[4].into()).await;
            }
            _ if !has_unit => return Ok(Sense::UNKNOWN_LUN.into()),
            _ => self.state.lock().sense = Sense::NONE,
        }
        let media = self.look().await;
        if core::mem::take(&mut self.state.lock().has_changed) {
            return Ok(Sense::MEDIUM_CHANGED.into());
        }
        match block[0] {
            PREVENT_ALLOW_REMOVAL => Ok(Outcome::Passed),
            TEST_UNIT_READY | VERIFY_10 => Ok(media.map_or(Sense::NO_MEDIUM.into(), |_| Outcome::Passed)),
            START_STOP_UNIT => {
                if block[4] & LOAD_EJECT != 0 {
                    let is_ejected = block[4] & START == 0;
                    self.state.lock().is_ejected = is_ejected;
                    if is_ejected {
                        let _operation = self.operation.lock_async().await;
                        self.let_go();
                    }
                }
                Ok(Outcome::Passed)
            }
            MODE_SENSE_6 | MODE_SENSE_10 => {
                let is_read_only = media.map_or(self.is_read_only, |media| media.read_only);
                let page = block[2] & 0x3f;
                if ![PAGE_CACHING, PAGE_ALL].contains(&page) {
                    return Ok(Sense::INVALID_FIELD.into());
                }
                let is_short = block[0] == MODE_SENSE_6;
                let allocated = if is_short { block[4].into() } else { u16_at(block, 7) };
                exchange.reply(&modes(is_short, is_read_only), allocated.into()).await
            }
            SYNCHRONIZE_CACHE_10 | SYNCHRONIZE_CACHE_16 => Ok(match self.flush().await {
                Ok(()) => Outcome::Passed,
                Err(error) => sense_of(error, Sense::WRITE_ERROR).into(),
            }),
            READ_CAPACITY_10
            | READ_FORMAT_CAPACITIES
            | SERVICE_ACTION_IN_16
            | READ_10
            | READ_16
            | WRITE_10
            | WRITE_16 => match media {
                Some(media) => self.access(block, &media, exchange, buffers).await,
                None => Ok(Sense::NO_MEDIUM.into()),
            },
            _ => Ok(Sense::UNKNOWN_COMMAND.into()),
        }
    }

    /// The commands that take a medium.
    async fn access(
        &self,
        block: &[u8; 16],
        media: &MediaInfo,
        exchange: &mut Exchange<'_, D>,
        buffers: &mut [IoBuffer; 2],
    ) -> hal::Result<Outcome> {
        let last = media.blocks - 1;
        let short_last = u32::try_from(last).unwrap_or(u32::MAX);
        let size = media.block_size as u32;
        let (lba, count) = match block[0] {
            READ_CAPACITY_10 => {
                let reply = [short_last.to_be_bytes(), size.to_be_bytes()].concat();
                return exchange.reply(&reply, reply.len()).await;
            }
            READ_FORMAT_CAPACITIES => {
                let blocks = short_last.saturating_add(1);
                let reply = [8, blocks, FORMATTED | size].map(u32::to_be_bytes).concat();
                return exchange.reply(&reply, u16_at(block, 7).into()).await;
            }
            SERVICE_ACTION_IN_16 if block[1] & 0x1f == READ_CAPACITY_16 => {
                let mut reply = [0; 32];
                reply[..8].copy_from_slice(&last.to_be_bytes());
                reply[8..12].copy_from_slice(&size.to_be_bytes());
                return exchange.reply(&reply, u32_at(block, 10) as usize).await;
            }
            SERVICE_ACTION_IN_16 => return Ok(Sense::INVALID_FIELD.into()),
            READ_10 | WRITE_10 => (u32_at(block, 2).into(), u16_at(block, 7).into()),
            _ => (u64_at(block, 2), u32_at(block, 10)),
        };
        let is_read = matches!(block[0], READ_10 | READ_16);
        if !is_read && media.read_only {
            return Ok(Sense::WRITE_PROTECTED.into());
        }
        if lba.checked_add(count.into()).is_none_or(|end| end > media.blocks) {
            return Ok(Sense::OUT_OF_RANGE.into());
        }
        let length = u64::from(count) * media.block_size as u64;
        if length == 0 {
            return Ok(Outcome::Passed);
        }
        if exchange.is_in != is_read || length > exchange.left as u64 {
            return Ok(Outcome::PhaseError);
        }
        let run = Run { lba, block_size: media.block_size, length: length as usize };
        if is_read { self.read(run, exchange, buffers).await } else { self.write(run, exchange, buffers).await }
    }

    async fn read(
        &self,
        mut run: Run,
        exchange: &mut Exchange<'_, D>,
        [front, back]: &mut [IoBuffer; 2],
    ) -> hal::Result<Outcome> {
        let (mut front, mut back) = (front, back);
        let (mut lba, mut len) = run.next(front.len());
        let mut result = self.read_disk(lba, front, len).await;
        while len != 0 {
            if let Err(error) = result {
                return Ok(sense_of(error, Sense::READ_ERROR).into());
            }
            let sent = len;
            (lba, len) = run.next(back.len());
            let sending = exchange.send(&front[..sent]);
            let (sending, reading) = join!(sending, self.read_disk(lba, back, len));
            sending?;
            result = reading;
            core::mem::swap(&mut front, &mut back);
        }
        Ok(Outcome::Passed)
    }

    async fn write(
        &self,
        mut run: Run,
        exchange: &mut Exchange<'_, D>,
        [front, back]: &mut [IoBuffer; 2],
    ) -> hal::Result<Outcome> {
        let (mut front, mut back) = (front, back);
        let (mut lba, mut len) = run.next(front.len());
        exchange.receive(&mut front[..len]).await?;
        while len != 0 {
            if exchange.is_cut {
                return Ok(Outcome::PhaseError);
            }
            let written = (lba, len);
            (lba, len) = run.next(back.len());
            let receiving = async { if len != 0 { exchange.receive(&mut back[..len]).await } else { Ok(()) } };
            let (writing, receiving) = join!(self.write_disk(written.0, front, written.1), receiving);
            receiving?;
            if let Err(error) = writing {
                return Ok(sense_of(error, Sense::WRITE_ERROR).into());
            }
            core::mem::swap(&mut front, &mut back);
        }
        Ok(Outcome::Passed)
    }

    async fn read_disk(&self, lba: u64, buffer: &mut IoBuffer, len: usize) -> device::Result<()> {
        if len == 0 {
            return Ok(());
        }
        let _operation = self.operation.lock_async().await;
        self.check_media()?;
        self.disk.read(lba, buffer.slice_mut(..len)).await
    }

    async fn write_disk(&self, lba: u64, buffer: &IoBuffer, len: usize) -> device::Result<()> {
        let _operation = self.operation.lock_async().await;
        self.check_media()?;
        self.disk.write(lba, buffer.slice(..len)).await
    }

    async fn flush(&self) -> device::Result<()> {
        let _operation = self.operation.lock_async().await;
        self.check_media()?;
        self.disk.flush().await
    }

    /// `eject` may have taken it since `look`.
    fn check_media(&self) -> device::Result<()> {
        self.state.lock().media.map(|_| ()).ok_or(Error::NoMedia)
    }

    /// The medium for the host now.
    async fn look(&self) -> Option<MediaInfo> {
        let _operation = self.operation.lock_async().await;
        let is_hidden = {
            let state = self.state.lock();
            state.is_withdrawn || state.is_ejected
        };
        if is_hidden {
            return None;
        }
        let mut media = self.disk.media();
        if let Some(info) = &mut media {
            info.read_only |= self.is_read_only;
        }
        let mut state = self.state.lock();
        if state.media != media {
            state.has_changed = media.is_some();
            state.media = media;
        }
        let size = media?.block_size;
        let is_valid = size.is_multiple_of(SECTOR) && size != 0 && size <= self.buffer_len && media?.blocks != 0;
        media.filter(|_| is_valid)
    }

    fn take_sense(&self) -> Sense {
        core::mem::replace(&mut self.state.lock().sense, Sense::NONE)
    }

    fn inquiry(&self, has_unit: bool) -> [u8; INQUIRY_BYTES] {
        let mut reply = [b' '; INQUIRY_BYTES];
        let kind = if has_unit { TYPE_DISK } else { NO_UNIT };
        reply[..8].copy_from_slice(&[kind, 0x80, VERSION_SPC_2, RESPONSE_FORMAT, INQUIRY_BYTES as u8 - 5, 0, 0, 0]);
        let [vendor, product] = self.names;
        for (name, field) in [(vendor, 8..16), (product, 16..32), ("1.0", 32..36)] {
            reply[field].iter_mut().zip(name.bytes()).for_each(|(out, byte)| *out = byte);
        }
        reply
    }
}

/// Blocks that are still to be moved.
struct Run {
    lba: u64,
    block_size: usize,
    length: usize,
}

impl Run {
    /// The next blocks that fit into `room`, and their length, which is 0 at the
    /// end.
    fn next(&mut self, room: usize) -> (u64, usize) {
        let (lba, len) = (self.lba, self.length.min(room - room % self.block_size));
        self.lba += (len / self.block_size) as u64;
        self.length -= len;
        (lba, len)
    }
}

/// The header for a command of 6 or of 10 bytes, and the caching page: the host
/// is to flush what it writes.
fn modes(is_short: bool, is_read_only: bool) -> Vec<u8> {
    let protection = if is_read_only { WRITE_PROTECTED } else { 0 };
    let page = CACHING_PAGE_BYTES as u8;
    let mut reply = Vec::with_capacity(8 + CACHING_PAGE_BYTES);
    if is_short {
        reply.extend([3 + page, 0, protection, 0]);
    } else {
        reply.extend([0, 6 + page, 0, protection, 0, 0, 0, 0]);
    }
    reply.extend([PAGE_CACHING, page - 2, WRITE_CACHE_ENABLED]);
    reply.resize(reply.len() + CACHING_PAGE_BYTES - 3, 0);
    reply
}

fn sense_of(error: Error, other: Sense) -> Sense {
    match error {
        Error::Removed | Error::NoMedia => Sense::NO_MEDIUM,
        Error::Unsupported => Sense::WRITE_PROTECTED,
        Error::InvalidArgument => Sense::OUT_OF_RANGE,
        _ => other,
    }
}
