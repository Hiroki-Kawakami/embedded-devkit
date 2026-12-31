/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * HID: keyboards, mice and whatever else describes its own reports.
 */

pub mod device;
pub mod host;
pub mod report;

const CLASS_HID: u8 = 0x03;
const SUBCLASS_BOOT: u8 = 0x01;

const DESC_HID: u8 = 0x21;
const DESC_REPORT: u8 = 0x22;

const GET_REPORT: u8 = 0x01;
const GET_IDLE: u8 = 0x02;
const GET_PROTOCOL: u8 = 0x03;
const SET_REPORT: u8 = 0x09;
const SET_IDLE: u8 = 0x0a;
const SET_PROTOCOL: u8 = 0x0b;

const PROTOCOL_REPORT: u8 = 1;
