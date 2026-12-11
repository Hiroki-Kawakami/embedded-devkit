/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Peripherals that Arm designs and SoC vendors license: registers and control.
 * The SoC's crate gives them addresses, clocks, pins and interrupts.
 */

#![no_std]
#![feature(allocator_ext)]

extern crate alloc;

pub mod pl011;
