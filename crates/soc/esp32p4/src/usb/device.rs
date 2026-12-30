/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ptr;

use devkit::cache;
use devkit::hal::usb::{DeviceController, EndpointType, Event, Speed};
use devkit::hal::{self, Error};
use devkit::heap::Caps;
use devkit::{IoBuffer, thread};
use driver_synopsys::dwc2::Memory;
use driver_synopsys::dwc2::device::handler;

use super::{FullSpeed, Handler, HighSpeed, Pins, Port, Role};

const NON_CACHEABLE: usize = 0x4000_0000;

/// A controller as a device, not connected at first. It has its PHY only while
/// it is connected, and stops when dropped.
pub struct UsbDevice<P: Port> {
    // Dropped first, which stops the DMA to the memory.
    port: P,
    _memory: IoBuffer,
}

impl UsbDevice<FullSpeed> {
    /// Handles the interrupt on the calling core. From a thread.
    pub fn full_speed(pins: Pins) -> hal::Result<Self> {
        Self::new(FullSpeed::new(pins, handler_of::<FullSpeed>())?)
    }
}

impl UsbDevice<HighSpeed> {
    /// Handles the interrupt on the calling core. From a thread.
    pub fn high_speed() -> hal::Result<Self> {
        Self::new(HighSpeed::new(handler_of::<HighSpeed>())?)
    }
}

fn handler_of<P: Port>() -> Handler {
    (handler, ptr::from_ref(P::device()).cast_mut().cast())
}

impl<P: Port> UsbDevice<P> {
    fn new(port: P) -> hal::Result<Self> {
        let mut memory = IoBuffer::new_in(P::DMA_BYTES, Caps::INTERNAL).map_err(|_| {
            devkit::error!("USB: no memory for the DMA");
            Error::Unsupported
        })?;
        let start = memory.as_mut_ptr();
        cache::writeback(start, P::DMA_BYTES);
        unsafe { cache::invalidate(start, P::DMA_BYTES) };
        P::device().init(Memory {
            cpu: (start.addr() + NON_CACHEABLE) as *mut u8,
            dma: start.addr() as u32,
            len: P::DMA_BYTES,
        })?;
        Ok(Self { port, _memory: memory })
    }
}

impl<P: Port> Drop for UsbDevice<P> {
    fn drop(&mut self) {
        self.disconnect();
    }
}

impl<P: Port> DeviceController for UsbDevice<P> {
    const SPEED: Speed = P::SPEED;

    /// Blocks the calling thread for `Port::UNPLUGGED`.
    fn connect(&self) {
        self.port.attach(Role::Device);
        thread::sleep(P::UNPLUGGED);
        P::device().connect();
    }

    /// Blocks the calling thread for `Port::UNPLUGGED`.
    fn disconnect(&self) {
        P::device().disconnect();
        thread::sleep(P::UNPLUGGED);
        self.port.detach();
    }

    async fn event(&self) -> Event {
        P::device().event().await
    }

    async fn control_in(&self, data: &[u8], zlp: bool) -> hal::Result<()> {
        P::device().control_in(data, zlp).await
    }

    async fn control_out(&self, buffer: &mut [u8]) -> hal::Result<usize> {
        P::device().control_out(buffer).await
    }

    fn control_ack(&self) {
        P::device().control_ack();
    }

    fn control_stall(&self) {
        P::device().control_stall();
    }

    fn set_address(&self, address: u8) {
        P::device().set_address(address);
    }

    fn open(&self, address: u8, kind: EndpointType, max_packet: u16, _interval: u8) -> hal::Result<()> {
        P::device().open(address, kind, max_packet)
    }

    fn close(&self, address: u8) {
        P::device().close(address);
    }

    fn set_stall(&self, address: u8, stall: bool) {
        P::device().set_stall(address, stall);
    }

    fn is_stalled(&self, address: u8) -> bool {
        P::device().is_stalled(address)
    }

    async fn write(&self, address: u8, data: &[u8], zlp: bool) -> hal::Result<()> {
        P::device().write(address, data, zlp).await
    }

    async fn read(&self, address: u8, buffer: &mut [u8]) -> hal::Result<usize> {
        P::device().read(address, buffer).await
    }
}
