/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Peripherals that Raspberry Pi designs and its SoCs share: registers and
 * control. The SoC's crate gives them addresses, clocks, pins and interrupts.
 */

#![no_std]

extern crate alloc;

mod alias;
pub mod fifo;
pub mod gpio;
pub mod pio;
pub mod pll;
pub mod timer;
pub mod usb;
pub mod xosc;

pub use alias::AliasBits;
