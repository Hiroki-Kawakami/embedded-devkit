/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ptr::null_mut;
use core::sync::atomic::{Ordering, fence};

use devkit::device::usb::{Controller, DeviceInfo, DevicePort, DeviceRole, Driver, Info};
use devkit::hal::usb::{DeviceController, EndpointType, Event, Setup, Speed};
use devkit::hal::{Error, Result};
use devkit::reg::{R, RW, Reg, W};
use devkit::sync::Signal;
use soc::interrupt::Interrupt;

#[allow(dead_code)]
mod protocol;

const fn reg<A>(offset: usize) -> Reg<u32, A> {
    unsafe { Reg::new(protocol::ADDRESS + offset) }
}

const fn endpoint(slot: usize, offset: usize) -> Reg<u32, RW> {
    reg(protocol::ENDPOINTS + slot * protocol::ENDPOINT_STRIDE + offset)
}

const HIGH_SPEED: Reg<u32, W> = reg(protocol::HIGH_SPEED);
const CONNECT: Reg<u32, W> = reg(protocol::CONNECT);
const ATTACHED: Reg<u32, R> = reg(protocol::ATTACHED);
const EVENTS: Reg<u32, RW> = reg(protocol::EVENTS);
const BUS: Reg<u32, R> = reg(protocol::BUS);
const SETUP_LOW: Reg<u32, R> = reg(protocol::SETUP_LOW);
const SETUP_HIGH: Reg<u32, R> = reg(protocol::SETUP_HIGH);
const DONE: Reg<u32, R> = reg(protocol::DONE);
const CONTROL: Reg<u32, W> = reg(protocol::CONTROL);

const EP0_OUT: usize = 0;
const EP0_IN: usize = protocol::IN;

static BUS_CHANGED: Signal<()> = Signal::new();
static TRANSFER_DONE: [Signal<()>; protocol::ENDPOINT_COUNT] = [const { Signal::new() }; protocol::ENDPOINT_COUNT];

pub struct SimUsb {
    info: Info,
    device: DeviceRole,
    device_info: DeviceInfo,
}

impl SimUsb {
    /// Without `detects_attach`, the program is not told that a host is gone,
    /// but that the bus is suspended.
    pub fn new(device: DeviceRole, device_info: DeviceInfo) -> Self {
        Self { info: Info { device: Some(device.clone()), host: None }, device, device_info }
    }
}

impl Driver for SimUsb {
    fn info(&self) -> &Info {
        &self.info
    }

    fn device(&self) -> Result<DevicePort> {
        let detects_attach = self.device.detects_attach;
        let controller = match self.device.speed {
            Speed::Low => return Err(Error::Unsupported),
            Speed::Full => Controller::new(SimController::<false>::new(detects_attach)?),
            Speed::High => Controller::new(SimController::<true>::new(detects_attach)?),
        };
        Ok(DevicePort { controller, info: self.device_info.clone() })
    }
}

struct SimController<const HIGH: bool> {
    detects_attach: bool,
    _interrupt: Interrupt,
}

impl<const HIGH: bool> SimController<HIGH> {
    /// `InUse` if there is one already.
    fn new(detects_attach: bool) -> Result<Self> {
        let interrupt = unsafe { Interrupt::new(protocol::INTERRUPT, None, something_happened, null_mut()) }?;
        HIGH_SPEED.write_value(HIGH.into());
        interrupt.enable();
        Ok(Self { detects_attach, _interrupt: interrupt })
    }
}

impl<const HIGH: bool> Drop for SimController<HIGH> {
    fn drop(&mut self) {
        CONNECT.write_value(0);
    }
}

fn slot(address: u8) -> usize {
    let number = address as usize & 0x0f;
    if address & 0x80 != 0 { number + protocol::IN } else { number }
}

/// Returns how much the host sent. The buffer stays there until this is dropped.
async fn transfer(slot: usize, buffer: usize, length: usize, command: u32) -> Result<usize> {
    struct Transfer(usize);

    impl Drop for Transfer {
        fn drop(&mut self) {
            endpoint(self.0, protocol::ENDPOINT_COMMAND).write_value(protocol::COMMAND_CANCEL);
        }
    }

    endpoint(slot, protocol::ENDPOINT_BUFFER).write_value(buffer as u32);
    endpoint(slot, protocol::ENDPOINT_LENGTH).write_value(length as u32);
    let _transfer = Transfer(slot);
    fence(Ordering::SeqCst);
    endpoint(slot, protocol::ENDPOINT_COMMAND).write_value(command);
    loop {
        match endpoint(slot, protocol::ENDPOINT_STATUS).read() {
            protocol::STATUS_RUNNING => TRANSFER_DONE[slot].wait_async().await,
            protocol::STATUS_OK => {
                fence(Ordering::SeqCst);
                return Ok(endpoint(slot, protocol::ENDPOINT_RECEIVED).read() as usize);
            }
            _ => return Err(Error::Closed),
        }
    }
}

fn start(zlp: bool) -> u32 {
    if zlp { protocol::COMMAND_START_ZERO } else { protocol::COMMAND_START }
}

impl<const HIGH: bool> DeviceController for SimController<HIGH> {
    const SPEED: Speed = if HIGH { Speed::High } else { Speed::Full };

    fn connect(&self) {
        CONNECT.write_value(1);
    }

    fn disconnect(&self) {
        CONNECT.write_value(0);
    }

    fn is_attached(&self) -> Option<bool> {
        self.detects_attach.then(|| ATTACHED.read() != 0)
    }

    async fn event(&self) -> Event {
        loop {
            match BUS.read() {
                protocol::BUS_ATTACHED if self.detects_attach => return Event::Attached,
                protocol::BUS_ATTACHED => {}
                protocol::BUS_DETACHED if self.detects_attach => {
                    for slot in 0..protocol::ENDPOINT_COUNT {
                        endpoint(slot, protocol::ENDPOINT_MAX_PACKET).write_value(0);
                    }
                    return Event::Detached;
                }
                protocol::BUS_DETACHED => return Event::Suspend,
                protocol::BUS_RESET => return Event::Reset(Self::SPEED),
                protocol::BUS_SETUP => {
                    let words = u64::from(SETUP_HIGH.read()) << 32 | u64::from(SETUP_LOW.read());
                    return Event::Setup(Setup::from_bytes(words.to_le_bytes()));
                }
                _ => BUS_CHANGED.wait_async().await,
            }
        }
    }

    async fn control_in(&self, data: &[u8], zlp: bool) -> Result<()> {
        transfer(EP0_IN, data.as_ptr().addr(), data.len(), start(zlp)).await.map(|_| ())
    }

    async fn control_out(&self, buffer: &mut [u8]) -> Result<usize> {
        transfer(EP0_OUT, buffer.as_mut_ptr().addr(), buffer.len(), protocol::COMMAND_START).await
    }

    fn control_ack(&self) {
        CONTROL.write_value(protocol::CONTROL_ACK);
    }

    fn control_stall(&self) {
        CONTROL.write_value(protocol::CONTROL_STALL);
    }

    /// Nothing: there is only one device on the bus.
    fn set_address(&self, _address: u8) {}

    fn open(&self, address: u8, kind: EndpointType, max_packet: u16, _interval: u8) -> Result<()> {
        if address & 0x0f == 0 || max_packet == 0 {
            return Err(Error::InvalidArgument);
        }
        if !matches!(kind, EndpointType::Bulk | EndpointType::Interrupt) {
            return Err(Error::Unsupported);
        }
        endpoint(slot(address), protocol::ENDPOINT_MAX_PACKET).write_value(max_packet.into());
        Ok(())
    }

    fn close(&self, address: u8) {
        endpoint(slot(address), protocol::ENDPOINT_MAX_PACKET).write_value(0);
    }

    fn set_stall(&self, address: u8, stall: bool) {
        endpoint(slot(address), protocol::ENDPOINT_STALL).write_value(stall.into());
    }

    fn is_stalled(&self, address: u8) -> bool {
        endpoint(slot(address), protocol::ENDPOINT_STALL).read() != 0
    }

    async fn write(&self, address: u8, data: &[u8], zlp: bool) -> Result<()> {
        if address & 0x80 == 0 || address & 0x0f == 0 {
            return Err(Error::InvalidArgument);
        }
        transfer(slot(address), data.as_ptr().addr(), data.len(), start(zlp)).await.map(|_| ())
    }

    async fn read(&self, address: u8, buffer: &mut [u8]) -> Result<usize> {
        if address & 0x80 != 0 || address & 0x0f == 0 || buffer.is_empty() {
            return Err(Error::InvalidArgument);
        }
        let max_packet = endpoint(slot(address), protocol::ENDPOINT_MAX_PACKET).read() as usize;
        if max_packet == 0 {
            return Err(Error::Closed);
        }
        if !buffer.len().is_multiple_of(max_packet) {
            return Err(Error::InvalidArgument);
        }
        transfer(slot(address), buffer.as_mut_ptr().addr(), buffer.len(), protocol::COMMAND_START).await
    }
}

unsafe fn something_happened(_: *mut ()) {
    let events = EVENTS.read();
    EVENTS.write_value(events);
    if events & protocol::EVENT_BUS != 0 {
        BUS_CHANGED.signal(());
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
