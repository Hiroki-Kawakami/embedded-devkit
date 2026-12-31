/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A drive for the host, of whatever has blocks.
 */

mod block_disk;
mod commands;

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::alloc::AllocError;
use core::future::Future;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use devkit::device::Result;
use devkit::device::block::MediaInfo;
use devkit::hal;
use devkit::sync::{Mutex, Signal};
use devkit::{IoBuffer, IoSlice, IoSliceMut};

use super::scsi::Sense;
use super::*;
use crate::device::{ConfigBuilder, Endpoint, Function, Task};
use crate::request::*;
use crate::{EndpointType, Setup, Speed};
pub use block_disk::BlockDisk;

const DEFAULT_BUFFER: usize = 16 * 1024;
/// Of the smallest blocks, and what the packets of any speed divide.
const SECTOR: usize = 512;

/// What a drive shows to the host. All but `released` is called on the device's
/// thread, whose other functions wait for what does not await.
pub trait Disk: Send + Sync + 'static {
    /// The medium that is there. The host asks often, and is told of another one
    /// if there was none in between. The blocks have 512 bytes or a multiple, up
    /// to the length of a buffer of the `Msc`.
    fn media(&self) -> Option<MediaInfo>;

    /// Whole blocks of the medium, one or more. `Removed` if it is gone.
    fn read(&self, lba: u64, out: IoSliceMut<'_>) -> impl Future<Output = Result<()>> + Send;

    /// The host hears that it is done after this returns. It writes in any order.
    fn write(&self, lba: u64, data: IoSlice<'_>) -> impl Future<Output = Result<()>> + Send;

    /// Returns once the medium keeps all that was written without power.
    fn flush(&self) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }

    /// The host does not use the medium any more: it ejected it or is gone, or
    /// `Msc::eject` took it. No other call runs meanwhile.
    fn released(&self) {}
}

struct State {
    /// As the host knows it.
    media: Option<MediaInfo>,
    /// Of the last command.
    sense: Sense,
    has_changed: bool,
    /// By `eject`, until `insert`.
    is_withdrawn: bool,
    /// By the host, also until it is there anew.
    is_ejected: bool,
}

/// A drive of one unit. The host has the medium to itself from when it first asks
/// for it until it lets go.
pub struct Msc<D> {
    disk: D,
    names: [&'static str; 2],
    is_read_only: bool,
    input: Option<Endpoint>,
    output: Option<Endpoint>,
    /// Until the device starts.
    buffers: Mutex<Option<[IoBuffer; 2]>>,
    buffer_len: usize,
    state: Mutex<State>,
    /// Held during a call of the disk.
    operation: Mutex<()>,
    /// Counts what ends the transfer that runs, wherever it is.
    epoch: AtomicU32,
    is_configured: AtomicBool,
    was_unconfigured: AtomicBool,
    /// After a command that made no sense, until the host resets the interface.
    is_wedged: AtomicBool,
    /// There may be commands again.
    ready: Signal<()>,
    /// The host had the endpoint go on that sends, or the epoch is over.
    cleared: Signal<()>,
}

impl<D: Disk> Msc<D> {
    /// With two buffers of 16 KiB, so that the disk and the host are served at the
    /// same time.
    pub fn new(disk: D) -> core::result::Result<Self, AllocError> {
        Self::with_buffers(disk, DEFAULT_BUFFER)
    }

    /// With two buffers of `len`, rounded up to a multiple of 512.
    pub fn with_buffers(disk: D, len: usize) -> core::result::Result<Self, AllocError> {
        let len = len.max(1).checked_next_multiple_of(SECTOR).ok_or(AllocError)?;
        Ok(Self {
            disk,
            names: ["", "Disk"],
            is_read_only: false,
            input: None,
            output: None,
            buffers: Mutex::new(Some([IoBuffer::new(len)?, IoBuffer::new(len)?])),
            buffer_len: len,
            state: Mutex::new(State {
                media: None,
                sense: Sense::NONE,
                has_changed: false,
                is_withdrawn: false,
                is_ejected: false,
            }),
            operation: Mutex::new(()),
            epoch: AtomicU32::new(0),
            is_configured: AtomicBool::new(false),
            was_unconfigured: AtomicBool::new(false),
            is_wedged: AtomicBool::new(false),
            ready: Signal::new(),
            cleared: Signal::new(),
        })
    }

    /// What the host may show of the drive: up to 8 and 16 ASCII characters.
    pub fn names(mut self, vendor: &'static str, product: &'static str) -> Self {
        self.names = [vendor, product];
        self
    }

    /// Has the host not write, also if the medium could.
    pub fn read_only(mut self, is_read_only: bool) -> Self {
        self.is_read_only = is_read_only;
        self
    }

    pub fn disk(&self) -> &D {
        &self.disk
    }

    /// Whether the host has the medium.
    pub fn is_in_use(&self) -> bool {
        self.state.lock().media.is_some()
    }

    /// Takes the medium from the host, which loses what it has not written yet.
    /// Returns once the disk was `released`.
    pub async fn eject(&self) {
        self.state.lock().is_withdrawn = true;
        let _operation = self.operation.lock_async().await;
        self.let_go();
    }

    /// Shows the medium to the host again, after `eject` or after the host
    /// ejected it.
    pub fn insert(&self) {
        let mut state = self.state.lock();
        (state.is_withdrawn, state.is_ejected) = (false, false);
    }

    fn let_go(&self) {
        let media = self.state.lock().media.take();
        if media.is_some() {
            self.disk.released();
        }
    }

    /// Ends the transfer that runs.
    fn interrupt(&self) {
        self.epoch.fetch_add(1, Ordering::Relaxed);
        self.cleared.signal(());
        self.ready.signal(());
    }

    async fn serve(&self) {
        /// The task may be dropped anywhere, as the device stops.
        struct LetGo<'a, D: Disk>(&'a Msc<D>);

        impl<D: Disk> Drop for LetGo<'_, D> {
            fn drop(&mut self) {
                self.0.let_go();
            }
        }

        let Some(mut buffers) = self.buffers.lock().take() else { return };
        let _let_go = LetGo(self);
        loop {
            if self.was_unconfigured.swap(false, Ordering::Relaxed) {
                let _operation = self.operation.lock_async().await;
                self.let_go();
            }
            while self.is_configured.load(Ordering::Relaxed) {
                if self.command(&mut buffers).await.is_err() {
                    break;
                }
            }
            self.ready.wait_async().await;
        }
    }

    fn endpoints(&self) -> hal::Result<(&Endpoint, &Endpoint)> {
        self.input.as_ref().zip(self.output.as_ref()).ok_or(hal::Error::Closed)
    }

    fn wedge(&self) {
        if let Ok((input, output)) = self.endpoints() {
            input.set_stall(true);
            output.set_stall(true);
        }
    }
}

impl<D: Disk> Function for Msc<D> {
    fn describe(&mut self, config: &mut ConfigBuilder<'_>) {
        config.interface(CLASS_STORAGE, SUBCLASS_SCSI, PROTOCOL_BULK_ONLY, "");
        let packet = if config.speed() == Speed::High { 512 } else { 64 };
        self.input = Some(config.endpoint(EndpointType::Bulk, true, packet, 0));
        self.output = Some(config.endpoint(EndpointType::Bulk, false, packet, 0));
    }

    fn run(self: Arc<Self>) -> Option<Task> {
        Some(Box::pin(async move { self.serve().await }))
    }

    fn configured(&self) {
        self.is_configured.store(true, Ordering::Relaxed);
        self.is_wedged.store(false, Ordering::Relaxed);
        self.interrupt();
    }

    fn unconfigured(&self) {
        self.is_configured.store(false, Ordering::Relaxed);
        self.was_unconfigured.store(true, Ordering::Relaxed);
        self.state.lock().is_ejected = false;
        self.interrupt();
    }

    fn set_alternate(&self, _interface: u8, alternate: u8) -> bool {
        self.interrupt();
        alternate == 0
    }

    fn halt_cleared(&self, address: u8) {
        if self.is_wedged.load(Ordering::Relaxed) {
            self.wedge();
        } else if address & 0x80 != 0 {
            self.cleared.signal(());
        }
    }

    fn control(&self, request: &Setup, data: &mut [u8]) -> Option<usize> {
        if request.request_type & (REQ_TYPE_MASK | REQ_RECIPIENT_MASK) != REQ_TYPE_CLASS | REQ_RECIPIENT_INTERFACE {
            return None;
        }
        match request.request {
            REQ_GET_MAX_LUN if request.is_in() => {
                *data.first_mut()? = 0;
                Some(1)
            }
            REQ_RESET if !request.is_in() => {
                self.is_wedged.store(false, Ordering::Relaxed);
                let (input, output) = self.endpoints().ok()?;
                input.restart();
                output.restart();
                self.interrupt();
                Some(0)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
