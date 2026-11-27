/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

#![no_std]
#![no_main]

devkit::entry!(main);

#[unsafe(no_mangle)]
static mut COUNTER: u32 = 0;

fn main() -> ! {
    let mut n: u32 = 0;
    loop {
        n = n.wrapping_add(1);
        unsafe { core::ptr::write_volatile(&raw mut COUNTER, n) };
    }
}
