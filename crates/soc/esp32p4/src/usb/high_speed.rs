/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The high-speed controller, whose UTMI PHY has pins of its own. The registers
 * of the PHY are as components/soc/esp32p4/register/hw_ver1/soc/
 * usb_utmi_struct.h of ESP-IDF v6.1 describes them.
 */

use devkit::claim::{Claim, Claims};
use devkit::hal;
use devkit::hal::usb::Speed;
use devkit::reg::{reg_block, reg_fields};
use devkit::time::Duration;
use driver_synopsys::dwc2::{Parameters, Phy, device, host};

use super::{Handler, Port, Role};
use crate::interrupt::{Interrupt, Source};
use crate::regs::{HP_SYS_CLKRST, HP_SYSTEM, LP_AON_CLKRST};

reg_block! {
    struct Utmi {
        0x18 fc_06: RW Fc06,
    }
}

reg_fields! {
    struct Fc06 {
        ls_parallel_en[0],
        ls_keep_alive_en[3],
    }
}

const UTMI: Utmi = unsafe { Utmi::new(0x5009_c000) };

const ADDRESS: usize = 0x5000_0000;
const PARAMETERS: Parameters = Parameters { phy: Phy::Utmi16, endpoints: 16, tx_fifos: 8, fifo_words: 1024 };

static CLAIMS: Claims = Claims::new();
static DEVICE: device::Controller = unsafe { device::Controller::new(ADDRESS, PARAMETERS) };
static HOST: host::Controller = unsafe { host::Controller::new(ADDRESS, PARAMETERS.phy) };

pub struct HighSpeed {
    _interrupt: Interrupt,
    _claim: Claim,
}

impl HighSpeed {
    pub(super) fn new((handler, arg): Handler) -> hal::Result<Self> {
        let claim = CLAIMS.claim(0)?;
        let interrupt = unsafe { Interrupt::new(Source::UsbOtg, None, handler, arg) }?;
        set_clocks(true);
        LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| {
            w.set_rst_en_usb_otg20(true);
            w.set_rst_en_usb_otg20_phy(true);
        });
        LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| w.set_rst_en_usb_otg20_phy(false));
        LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| w.set_rst_en_usb_otg20(false));
        // Without it, a host does not see a device leave.
        HP_SYSTEM.usbotg20_ctrl().modify(|w| w.set_otg_suspendm(true));
        UTMI.fc_06().modify(|w| {
            w.set_ls_parallel_en(true);
            w.set_ls_keep_alive_en(true);
        });
        interrupt.enable();
        Ok(Self { _interrupt: interrupt, _claim: claim })
    }
}

fn set_clocks(on: bool) {
    HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_usb_otg20_sys_clk_en(on));
    LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| w.set_usb_otg20_phyref_clk_en(on));
}

impl Drop for HighSpeed {
    fn drop(&mut self) {
        LP_AON_CLKRST.hp_usb_clkrst_ctrl1().modify(|w| w.set_rst_en_usb_otg20(true));
        set_clocks(false);
    }
}

impl Port for HighSpeed {
    const SPEED: Speed = Speed::High;
    const DMA_BYTES: usize = 16384;
    const UNPLUGGED: Duration = Duration::ZERO;

    fn device() -> &'static device::Controller {
        &DEVICE
    }

    fn host() -> &'static host::Controller {
        &HOST
    }

    fn attach(&self, _role: Role) {}

    fn detach(&self) {}
}
