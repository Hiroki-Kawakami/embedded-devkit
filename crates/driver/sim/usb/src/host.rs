/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ptr::null_mut;
use core::sync::atomic::{Ordering, fence};

use devkit::device::usb::{AnyHostController, Driver, HostPort, HostRole, Info};
use devkit::hal::usb::{ControlData, EndpointType, HostController, HostEvent, Pipe, PipeConfig, Setup, Speed};
use devkit::hal::{Error, Result};
use devkit::reg::{R, RW, Reg, W};
use devkit::sync::{Semaphore, Signal, Spinlock};
use devkit::{IoSlice, IoSliceMut};
use soc::interrupt::Interrupt;

#[allow(dead_code)]
mod protocol;

const fn reg<A>(offset: usize) -> Reg<u32, A> {
    unsafe { Reg::new(protocol::ADDRESS + offset) }
}

const fn slot(slot: usize, offset: usize) -> Reg<u32, RW> {
    reg(protocol::SLOTS + slot * protocol::SLOT_STRIDE + offset)
}

const ENABLE: Reg<u32, W> = reg(protocol::ENABLE);
const CONNECTED: Reg<u32, R> = reg(protocol::CONNECTED);
const EVENTS: Reg<u32, RW> = reg(protocol::EVENTS);
const PORT: Reg<u32, R> = reg(protocol::PORT);
const RESET: Reg<u32, RW> = reg(protocol::RESET);
const SPEED: Reg<u32, R> = reg(protocol::SPEED);
const DONE: Reg<u32, R> = reg(protocol::DONE);

const PIPES: usize = 32;
const IN: u8 = 0x80;

static PORT_CHANGED: Signal<()> = Signal::new();
static TRANSFER_DONE: [Signal<()>; protocol::SLOT_COUNT] = [const { Signal::new() }; protocol::SLOT_COUNT];
static FREE_SLOTS: Semaphore = Semaphore::new(protocol::SLOT_COUNT as u32, protocol::SLOT_COUNT as u32);
/// A bit for each slot that has a transfer.
static USED_SLOTS: Spinlock<u32> = Spinlock::new(0);

/// A port for devices, at up to high speed.
pub struct SimUsbHost {
    info: Info,
}

impl SimUsbHost {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self { info: Info { device: None, host: Some(HostRole { speed: SimHostController::SPEED }) } }
    }
}

impl Driver for SimUsbHost {
    fn info(&self) -> &Info {
        &self.info
    }

    fn host(&self) -> Result<HostPort> {
        Ok(HostPort { controller: AnyHostController::new(SimHostController::new()?) })
    }
}

#[derive(Clone, Copy)]
struct OpenPipe {
    endpoint: u8,
    /// Since the last reset.
    is_usable: bool,
}

struct SimHostController {
    pipes: Spinlock<[Option<OpenPipe>; PIPES]>,
    _interrupt: Interrupt,
}

impl SimHostController {
    /// `InUse` if there is one already.
    fn new() -> Result<Self> {
        let interrupt = unsafe { Interrupt::new(protocol::INTERRUPT, None, something_happened, null_mut()) }?;
        interrupt.enable();
        Ok(Self { pipes: Spinlock::new([None; PIPES]), _interrupt: interrupt })
    }

    fn endpoint(&self, pipe: Pipe) -> Result<u8> {
        let pipe = self.pipes.with(|pipes| pipes[usize::from(pipe.0)]);
        pipe.filter(|pipe| pipe.is_usable).map(|pipe| pipe.endpoint).ok_or(Error::Closed)
    }
}

impl Drop for SimHostController {
    fn drop(&mut self) {
        ENABLE.write_value(0);
    }
}

/// A slot of the controller, whose transfer ends with this.
struct Transfer(usize);

impl Transfer {
    async fn new() -> Self {
        FREE_SLOTS.take_async().await;
        Self(USED_SLOTS.with(|used| {
            let slot = used.trailing_ones();
            *used |= 1 << slot;
            slot as usize
        }))
    }

    /// Returns how much was moved. The buffer stays there until this is dropped.
    async fn run(&self, endpoint: u8, setup: Option<&Setup>, buffer: usize, length: usize, zlp: bool) -> Result<usize> {
        let set = |register, value| slot(self.0, register).write_value(value);
        set(protocol::SLOT_ENDPOINT, endpoint.into());
        set(protocol::SLOT_BUFFER, buffer as u32);
        set(protocol::SLOT_LENGTH, length as u32);
        if let Some(setup) = setup {
            let words = u64::from_le_bytes(setup.to_bytes());
            set(protocol::SLOT_SETUP_LOW, words as u32);
            set(protocol::SLOT_SETUP_HIGH, (words >> 32) as u32);
        }
        fence(Ordering::SeqCst);
        set(protocol::SLOT_COMMAND, if zlp { protocol::COMMAND_START_ZERO } else { protocol::COMMAND_START });
        loop {
            match slot(self.0, protocol::SLOT_STATUS).read() {
                protocol::STATUS_RUNNING => TRANSFER_DONE[self.0].wait_async().await,
                protocol::STATUS_OK => break,
                protocol::STATUS_STALL => return Err(Error::Stall),
                protocol::STATUS_OVERFLOW => return Err(Error::Overflow),
                protocol::STATUS_CLOSED => return Err(Error::Closed),
                _ => return Err(Error::Bus),
            }
        }
        fence(Ordering::SeqCst);
        Ok(slot(self.0, protocol::SLOT_MOVED).read() as usize)
    }
}

impl Drop for Transfer {
    fn drop(&mut self) {
        slot(self.0, protocol::SLOT_COMMAND).write_value(protocol::COMMAND_CANCEL);
        USED_SLOTS.with(|used| *used &= !(1 << self.0));
        FREE_SLOTS.give();
    }
}

impl HostController for SimHostController {
    const SPEED: Speed = Speed::High;

    async fn start(&self) -> Result<()> {
        ENABLE.write_value(1);
        Ok(())
    }

    async fn stop(&self) {
        ENABLE.write_value(0);
    }

    async fn event(&self) -> HostEvent {
        loop {
            match PORT.read() {
                protocol::PORT_CONNECTED => return HostEvent::Connected,
                protocol::PORT_DISCONNECTED => return HostEvent::Disconnected,
                _ => PORT_CHANGED.wait_async().await,
            }
        }
    }

    fn is_connected(&self) -> bool {
        CONNECTED.read() != 0
    }

    async fn reset(&self) -> Result<Speed> {
        self.pipes.with(|pipes| pipes.iter_mut().flatten().for_each(|pipe| pipe.is_usable = false));
        RESET.write_value(1);
        loop {
            match RESET.read() {
                protocol::RESET_RUNNING => PORT_CHANGED.wait_async().await,
                protocol::RESET_OK => break,
                _ => return Err(Error::Closed),
            }
        }
        Ok(match SPEED.read() {
            protocol::SPEED_LOW => Speed::Low,
            protocol::SPEED_FULL => Speed::Full,
            _ => Speed::High,
        })
    }

    fn open(&self, config: &PipeConfig) -> Result<Pipe> {
        if config.kind == EndpointType::Isochronous {
            return Err(Error::Unsupported);
        }
        self.pipes.with(|pipes| {
            let free = pipes.iter().position(Option::is_none).ok_or(Error::InUse)?;
            pipes[free] = Some(OpenPipe { endpoint: config.endpoint, is_usable: true });
            Ok(Pipe(free as u8))
        })
    }

    fn close(&self, pipe: Pipe) {
        self.pipes.with(|pipes| pipes[usize::from(pipe.0)] = None);
    }

    /// Nothing: the other side of the bus keeps the data toggles.
    fn clear(&self, _pipe: Pipe) {}

    async fn control(&self, pipe: Pipe, setup: &Setup, data: ControlData<'_>) -> Result<usize> {
        let (buffer, length) = match &data {
            ControlData::None => (0, 0),
            ControlData::In(buffer) => (buffer.as_ptr().addr(), buffer.len()),
            ControlData::Out(data) => (data.as_ptr().addr(), data.len()),
        };
        if length != usize::from(setup.length) || length != 0 && setup.is_in() != matches!(data, ControlData::In(_)) {
            return Err(Error::InvalidArgument);
        }
        let transfer = Transfer::new().await;
        let endpoint = self.endpoint(pipe)? | if setup.is_in() { IN } else { 0 };
        transfer.run(endpoint, Some(setup), buffer, length, false).await
    }

    async fn write(&self, pipe: Pipe, data: IoSlice<'_>, zlp: bool) -> Result<()> {
        let transfer = Transfer::new().await;
        let endpoint = self.endpoint(pipe)?;
        if endpoint & IN != 0 {
            return Err(Error::InvalidArgument);
        }
        transfer.run(endpoint, None, data.as_ptr().addr(), data.len(), zlp).await.map(|_| ())
    }

    async fn read(&self, pipe: Pipe, buffer: IoSliceMut<'_>) -> Result<usize> {
        let transfer = Transfer::new().await;
        let endpoint = self.endpoint(pipe)?;
        if endpoint & IN == 0 {
            return Err(Error::InvalidArgument);
        }
        transfer.run(endpoint, None, buffer.as_ptr().addr(), buffer.len(), false).await
    }
}

unsafe fn something_happened(_: *mut ()) {
    let events = EVENTS.read();
    EVENTS.write_value(events);
    if events & protocol::EVENT_PORT != 0 {
        PORT_CHANGED.signal(());
    }
    if events & protocol::EVENT_DONE != 0 {
        let done = DONE.read();
        for (slot, signal) in TRANSFER_DONE.iter().enumerate() {
            if done & 1 << slot != 0 {
                signal.signal(());
            }
        }
    }
}
