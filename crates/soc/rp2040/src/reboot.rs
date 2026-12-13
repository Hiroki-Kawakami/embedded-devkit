/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Rebooting the chip, into the program in flash or the boot ROM's BOOTSEL mode
 * (RP2040 datasheet, 2.8).
 */

use crate::flash::rom_function;
use crate::regs::{PSM, WATCHDOG};

const WATCHDOG_SCRATCH_BOOT: usize = 4;
const PSM_ALL_BUT_OSCILLATORS: u32 = 0x1fffc;

/// Bits of `disabled` of `into_bootsel`.
pub const DISABLE_MASS_STORAGE: u32 = 1 << 0;
pub const DISABLE_PICOBOOT: u32 = 1 << 1;

/// Into the USB boot of the boot ROM, without the interfaces that `disabled`
/// sets.
pub fn into_bootsel(disabled: u32) -> ! {
    let reset_usb_boot: extern "C" fn(u32, u32) -> ! =
        unsafe { core::mem::transmute(rom_function(*b"UB") as usize) };
    reset_usb_boot(0, disabled)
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
