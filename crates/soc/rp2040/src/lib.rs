/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * RP2040.
 */

#![no_std]

/// Where things are in memory on the target.
pub mod config {
    include!(concat!(env!("OUT_DIR"), "/config.rs"));
}
