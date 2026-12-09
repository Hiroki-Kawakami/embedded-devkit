/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Peripherals that Espressif's SoCs share: registers and control. The SoC's
 * crate gives them addresses, clocks, pins and interrupts.
 */

#![no_std]
#![feature(allocator_ext)]

extern crate alloc;

pub mod gpio;
pub mod i2c;
pub mod ledc;
pub mod systimer;
pub mod uart;
pub mod usb_serial_jtag;
