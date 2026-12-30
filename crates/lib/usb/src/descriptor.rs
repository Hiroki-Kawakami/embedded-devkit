/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The standard descriptors, of chapter 9 of USB 2.0.
 */

pub const DESC_DEVICE: u8 = 0x01;
pub const DESC_CONFIG: u8 = 0x02;
pub const DESC_STRING: u8 = 0x03;
pub const DESC_INTERFACE: u8 = 0x04;
pub const DESC_ENDPOINT: u8 = 0x05;
pub const DESC_DEVICE_QUALIFIER: u8 = 0x06;
pub const DESC_OTHER_SPEED_CONFIG: u8 = 0x07;
pub const DESC_INTERFACE_ASSOCIATION: u8 = 0x0b;

pub const DEVICE_DESC_BYTES: usize = 18;
pub const CONFIG_DESC_BYTES: usize = 9;
pub const INTERFACE_DESC_BYTES: usize = 9;
