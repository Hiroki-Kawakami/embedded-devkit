/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The full-speed USB OTG controller as a device of the HAL, on either of the
 * two full-speed PHYs, which the other has the USB Serial/JTAG controller of.
 */

use core::cell::UnsafeCell;
use core::ptr;

use devkit::cache;
use devkit::claim::{Claim, Claims};
use devkit::hal::usb::{DeviceController, EndpointType, Event, Speed};
use devkit::hal;
use devkit::thread;
use devkit::time::Duration;
use driver_synopsys::dwc2::device::{Controller, handler};
use driver_synopsys::dwc2::{Memory, Parameters};

use crate::gpio::{GPIO, Pin};
use crate::interrupt::{Interrupt, Source};
use crate::regs::{HP_SYS_CLKRST, LP_AON_CLKRST, LP_SYS, USB_WRAP};

const PARAMETERS: Parameters = Parameters { endpoints: 7, tx_fifos: 5, fifo_words: 256 };
const MEMORY_BYTES: usize = 4096;
const NON_CACHEABLE: usize = 0x4000_0000;
const DRIVE: u32 = 3;
/// How long no device is at the pads as the PHY changes: the host does not see
/// one that takes over at once, and stays with the one before.
const UNPLUGGED: Duration = Duration::from_millis(100);

static CLAIMS: Claims = Claims::new();
static CONTROLLER: Controller = unsafe { Controller::new(0x5004_0000, PARAMETERS) };

#[repr(C, align(64))]
struct Buffers(UnsafeCell<[u8; MEMORY_BYTES]>);

unsafe impl Sync for Buffers {}

/// Only used by the controller, under the claim.
static BUFFERS: Buffers = Buffers(UnsafeCell::new([0; MEMORY_BYTES]));

/// The pins of the device's PHY.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pins {
    /// D- on GPIO24 and D+ on GPIO25, those of the USB Serial/JTAG controller
    /// until the device connects: it moves to GPIO26 and GPIO27.
    Gpio24And25,
    /// D- on GPIO26 and D+ on GPIO27.
    Gpio26And27,
}

impl Pins {
    fn numbers(self) -> [usize; 2] {
        match self {
            Self::Gpio24And25 => [24, 25],
            Self::Gpio26And27 => [26, 27],
        }
    }
}

/// Gives the PHYs back to what the eFuse says: the USB Serial/JTAG controller
/// on GPIO24 and GPIO25. Only a power cycle does it otherwise, not a reset.
pub(crate) fn restore_phys() {
    LP_SYS.usb_ctrl().modify(|w| {
        w.set_sw_hw_usb_phy_sel(false);
        w.set_sw_usb_phy_sel(false);
    });
}

/// The controller, not connected at first. It has its PHY only while it is
/// connected, and stops when dropped.
pub struct Usb {
    pins: Pins,
    _owned: [Pin; 2],
    _interrupt: Interrupt,
    _claim: Claim,
}

impl Usb {
    /// Starts the controller, and handles the interrupt on the calling core.
    /// From a thread.
    pub fn new(pins: Pins) -> hal::Result<Self> {
        let claim = CLAIMS.claim(0)?;
        let [dm, dp] = pins.numbers();
        let owned = [Pin::new(dm)?, Pin::new(dp)?];
        let arg = ptr::from_ref(&CONTROLLER).cast_mut().cast();
        let interrupt = unsafe { Interrupt::new(Source::UsbOtg11Ch0, None, handler, arg) }?;

        HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_usb_otg11_sys_clk_en(true));
        LP_AON_CLKRST.hp_usb_clkrst_ctrl0().modify(|w| w.set_usb_otg11_48m_clk_en(true));
        LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| w.set_rst_en_usb_otg11(true));
        LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| w.set_rst_en_usb_otg11(false));
        USB_WRAP.otg_conf().modify(|w| w.set_usb_pad_enable(true));
        GPIO.set_drive_strength(dm, DRIVE);
        GPIO.set_drive_strength(dp, DRIVE);

        let buffers = BUFFERS.0.get().cast::<u8>();
        cache::writeback(buffers, MEMORY_BYTES);
        unsafe { cache::invalidate(buffers, MEMORY_BYTES) };
        CONTROLLER.init(Memory {
            cpu: (buffers.addr() + NON_CACHEABLE) as *mut u8,
            dma: buffers.addr() as u32,
            len: MEMORY_BYTES,
        })?;
        interrupt.enable();
        Ok(Self { pins, _owned: owned, _interrupt: interrupt, _claim: claim })
    }
}

impl Drop for Usb {
    fn drop(&mut self) {
        self.disconnect();
        LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| w.set_rst_en_usb_otg11(true));
    }
}

impl DeviceController for Usb {
    const SPEED: Speed = Speed::Full;

    /// Blocks the calling thread for `UNPLUGGED`.
    fn connect(&self) {
        LP_SYS.usb_ctrl().modify(|w| {
            w.set_sw_hw_usb_phy_sel(true);
            w.set_sw_usb_phy_sel(self.pins == Pins::Gpio24And25);
        });
        thread::sleep(UNPLUGGED);
        CONTROLLER.connect();
    }

    /// Blocks the calling thread for `UNPLUGGED`.
    fn disconnect(&self) {
        CONTROLLER.disconnect();
        thread::sleep(UNPLUGGED);
        restore_phys();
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
