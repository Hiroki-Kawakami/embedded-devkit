/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The USB controller as a device of the HAL, from clk_usb.
 */

use core::ptr;

use devkit::claim::{Claim, Claims};
use devkit::hal::usb::{DeviceController, EndpointType, Event, Speed};
use devkit::hal::{self, Error};
use devkit_config::soc_rp2040::SYS_CLOCK_HZ;
use driver_raspberrypi::usb::{Controller, handler};

use crate::clocks::{self, USB_CLOCK_HZ};
use crate::interrupt::{Interrupt, Irq};
use crate::resets;

static CLAIMS: Claims = Claims::new();
static CONTROLLER: Controller = unsafe { Controller::new(0x5011_0000, 0x5010_0000, SYS_CLOCK_HZ) };

/// The controller, not connected at first. It stops when dropped.
pub struct Usb {
    _interrupt: Interrupt,
    _claim: Claim,
}

impl Usb {
    /// Starts clk_usb, and handles the interrupt on the calling core.
    /// `Unsupported` if clk_sys is not fast enough.
    pub fn new() -> hal::Result<Self> {
        // RP2040-E16: the controller's events are lost unless clk_sys runs at
        // least 10% faster than clk_usb.
        if SYS_CLOCK_HZ < USB_CLOCK_HZ + USB_CLOCK_HZ / 10 {
            return Err(Error::Unsupported);
        }
        let claim = CLAIMS.claim(0)?;
        let arg = ptr::from_ref(&CONTROLLER).cast_mut().cast();
        let interrupt = unsafe { Interrupt::new(Irq::Usbctrl, None, handler, arg) }?;
        clocks::start_usb();
        resets::cycle(|w| w.set_usbctrl(true));
        CONTROLLER.init();
        interrupt.enable();
        Ok(Self { _interrupt: interrupt, _claim: claim })
    }
}

impl Drop for Usb {
    fn drop(&mut self) {
        CONTROLLER.disconnect();
        resets::hold(|w| w.set_usbctrl(true));
    }
}

impl DeviceController for Usb {
    const SPEED: Speed = Speed::Full;

    fn connect(&self) {
        CONTROLLER.connect();
    }

    fn disconnect(&self) {
        CONTROLLER.disconnect();
    }

    async fn event(&self) -> Event {
        CONTROLLER.event().await
    }

    async fn control_in(&self, data: &[u8], zlp: bool) -> hal::Result<()> {
        CONTROLLER.control_in(data, zlp).await
    }

    async fn control_out(&self, buffer: &mut [u8]) -> hal::Result<usize> {
        CONTROLLER.control_out(buffer).await
    }

    fn control_ack(&self) {
        CONTROLLER.control_ack();
    }

    fn control_stall(&self) {
        CONTROLLER.control_stall();
    }

    fn set_address(&self, address: u8) {
        CONTROLLER.set_address(address);
    }

    fn open(&self, address: u8, kind: EndpointType, max_packet: u16, _interval: u8) -> hal::Result<()> {
        CONTROLLER.open(address, kind, max_packet)
    }

    fn close(&self, address: u8) {
        CONTROLLER.close(address);
    }

    fn set_stall(&self, address: u8, stall: bool) {
        CONTROLLER.set_stall(address, stall);
    }

    fn is_stalled(&self, address: u8) -> bool {
        CONTROLLER.is_stalled(address)
    }

    async fn write(&self, address: u8, data: &[u8], zlp: bool) -> hal::Result<()> {
        CONTROLLER.write(address, data, zlp).await
    }

    async fn read(&self, address: u8, buffer: &mut [u8]) -> hal::Result<usize> {
        CONTROLLER.read(address, buffer).await
    }
}
