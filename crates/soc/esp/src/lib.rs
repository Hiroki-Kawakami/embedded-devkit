/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What Espressif's SoCs share beyond their peripherals: calls to the boot ROM,
 * and the boot flash. The SoC's crate gives the addresses.
 */

#![no_std]

pub mod flash;
pub mod rom;
