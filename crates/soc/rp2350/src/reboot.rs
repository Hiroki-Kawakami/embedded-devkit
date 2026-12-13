/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Rebooting the chip, into the program in flash or the boot ROM's BOOTSEL mode
 * (RP2350 datasheet, chapter 5).
 */

use crate::flash::rom_function;
use crate::regs::{PSM, WATCHDOG};

const WATCHDOG_SCRATCH_BOOT: usize = 4;
const PSM_ALL_BUT_OSCILLATORS: u32 = 0x01ff_fff3;
const REBOOT_TYPE_BOOTSEL: u32 = 0x0002;
const REBOOT_NO_RETURN_ON_SUCCESS: u32 = 0x0100;
const REBOOT_DELAY_MS: u32 = 10;

/// Bits of `disabled` of `into_bootsel`.
pub const DISABLE_MASS_STORAGE: u32 = 1 << 0;
pub const DISABLE_PICOBOOT: u32 = 1 << 1;

/// Into the USB boot of the boot ROM, without the interfaces that `disabled`
/// sets.
pub fn into_bootsel(disabled: u32) -> ! {
    let reboot: extern "C" fn(u32, u32, u32, u32) -> i32 =
        unsafe { core::mem::transmute(rom_function(*b"RB") as usize) };
    reboot(REBOOT_TYPE_BOOTSEL | REBOOT_NO_RETURN_ON_SUCCESS, REBOOT_DELAY_MS, disabled, 0);
    loop {
        core::hint::spin_loop();
    }
}

/// Resets all but the oscillators, which starts the program in flash.
pub fn into_application() -> ! {
    WATCHDOG.scratch(WATCHDOG_SCRATCH_BOOT).write(|w| *w = 0);
    PSM.wdsel().write(|w| w.0 = PSM_ALL_BUT_OSCILLATORS);
    WATCHDOG.ctrl().write(|w| w.set_trigger(true));
    loop {
        core::hint::spin_loop();
    }
}
