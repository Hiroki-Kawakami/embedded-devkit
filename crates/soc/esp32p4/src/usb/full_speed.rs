/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The full-speed controller, on either of the two full-speed PHYs, which the
 * other has the USB Serial/JTAG controller of.
 */

use devkit::claim::{Claim, Claims};
use devkit::hal;
use devkit::hal::usb::Speed;
use devkit::time::Duration;
use driver_synopsys::dwc2::{Parameters, Phy, device, host};

use super::{Handler, Port, Role};
use crate::gpio::{GPIO, Pin};
use crate::interrupt::{Interrupt, Source};
use crate::regs::{HP_SYS_CLKRST, LP_AON_CLKRST, LP_SYS, USB_WRAP};

const ADDRESS: usize = 0x5004_0000;
const PARAMETERS: Parameters = Parameters { phy: Phy::FullSpeed, endpoints: 7, tx_fifos: 5, fifo_words: 256 };
const DRIVE: u32 = 3;

static CLAIMS: Claims = Claims::new();
static DEVICE: device::Controller = unsafe { device::Controller::new(ADDRESS, PARAMETERS) };
static HOST: host::Controller = unsafe { host::Controller::new(ADDRESS, PARAMETERS.phy) };

/// The pins of the controller's PHY.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pins {
    /// D- on GPIO24 and D+ on GPIO25, those of the USB Serial/JTAG controller
    /// until the device connects or the host starts: it moves to GPIO26 and
    /// GPIO27.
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

pub struct FullSpeed {
    pins: Pins,
    _owned: [Pin; 2],
    _interrupt: Interrupt,
    _claim: Claim,
}

impl FullSpeed {
    pub(super) fn new(pins: Pins, (handler, arg): Handler) -> hal::Result<Self> {
        let claim = CLAIMS.claim(0)?;
        let [dm, dp] = pins.numbers();
        let owned = [Pin::new(dm)?, Pin::new(dp)?];
        let interrupt = unsafe { Interrupt::new(Source::UsbOtg11Ch0, None, handler, arg) }?;
        HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_usb_otg11_sys_clk_en(true));
        LP_AON_CLKRST.hp_usb_clkrst_ctrl0().modify(|w| w.set_usb_otg11_48m_clk_en(true));
        LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| w.set_rst_en_usb_otg11(true));
        LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| w.set_rst_en_usb_otg11(false));
        USB_WRAP.otg_conf().modify(|w| w.set_usb_pad_enable(true));
        GPIO.set_drive_strength(dm, DRIVE);
        GPIO.set_drive_strength(dp, DRIVE);
        interrupt.enable();
        Ok(Self { pins, _owned: owned, _interrupt: interrupt, _claim: claim })
    }
}

impl Drop for FullSpeed {
    fn drop(&mut self) {
        LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| w.set_rst_en_usb_otg11(true));
    }
}

impl Port for FullSpeed {
    const SPEED: Speed = Speed::Full;
    const DMA_BYTES: usize = 4096;
    /// The host does not see a device that takes over at once, and stays with
    /// the one before.
    const UNPLUGGED: Duration = Duration::from_millis(100);

    fn device() -> &'static device::Controller {
        &DEVICE
    }

    fn host() -> &'static host::Controller {
        &HOST
    }

    fn attach(&self, role: Role) {
        let is_host = role == Role::Host;
        USB_WRAP.otg_conf().modify(|w| {
            w.set_dp_pullup(false);
            w.set_dm_pullup(false);
            w.set_dp_pulldown(is_host);
            w.set_dm_pulldown(is_host);
            w.set_pad_pull_override(is_host);
        });
        LP_SYS.usb_ctrl().modify(|w| {
            w.set_sw_hw_usb_phy_sel(true);
            w.set_sw_usb_phy_sel(self.pins == Pins::Gpio24And25);
        });
    }

    fn detach(&self) {
        restore_phys();
    }
}
