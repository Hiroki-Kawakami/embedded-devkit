/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What Raspberry Pi's SoCs share beyond their peripherals: how their boot ROM
 * starts core 1. The SoC's crate gives the addresses.
 */

#![no_std]

use core::arch::asm;

use driver_raspberrypi::fifo::Fifo;

#[cfg(target_arch = "arm")]
fn send_event() {
    unsafe { asm!("sev", options(nostack, preserves_flags)) };
}

/// Hazard3's `h3.unblock`.
#[cfg(target_arch = "riscv32")]
fn send_event() {
    unsafe { asm!("slt x0, x0, x1", options(nostack, preserves_flags)) };
}

/// Has the boot ROM, which core 1 runs after a reset, start it at `entry`
/// with `stack_end` and `vector_table`. Leaves the FIFOs empty.
///
/// # Safety
/// Core 1 must have just been reset, and `fifo` be the calling core's, which
/// nothing else uses meanwhile.
pub unsafe fn launch_core1(fifo: Fifo, vector_table: usize, stack_end: usize, entry: usize) {
    // It answers each word with the same, and waits for the first again if it
    // did not expect one.
    let words = [0, 0, 1, vector_table, stack_end, entry];
    let mut next = 0;
    while next < words.len() {
        let word = words[next] as u32;
        if word == 0 {
            fifo.drain();
            send_event();
        }
        fifo.push(word);
        send_event();
        next = if fifo.pop() == word { next + 1 } else { 0 };
    }
}
