/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The watchdogs that the boot ROM starts.
 */

use crate::regs::{LP_WDT, TIMERG0, TIMERG1};

const WRITE_KEY: u32 = 0x50d8_3aa1;

/// Stops the RTC watchdog and those of both timer groups, and makes the super
/// watchdog feed itself, as it cannot be stopped.
pub fn disable_all() {
    LP_WDT.wprotect().write(|w| w.set_wdt_wkey(WRITE_KEY));
    LP_WDT.config0().modify(|w| {
        w.set_wdt_en(false);
        w.set_wdt_flashboot_mod_en(false);
    });
    LP_WDT.wprotect().write(|w| w.set_wdt_wkey(0));

    LP_WDT.swd_wprotect().write(|w| w.set_swd_wkey(WRITE_KEY));
    LP_WDT.swd_config().modify(|w| w.set_swd_auto_feed_en(true));
    LP_WDT.swd_wprotect().write(|w| w.set_swd_wkey(0));

    for timg in [TIMERG0, TIMERG1] {
        timg.wdtwprotect().write(|w| w.set_wdt_wkey(WRITE_KEY));
        timg.wdtconfig0().modify(|w| {
            w.set_wdt_en(false);
            w.set_wdt_flashboot_mod_en(false);
            w.set_wdt_conf_update_en(true);
        });
        timg.wdtwprotect().write(|w| w.set_wdt_wkey(0));
    }
}
