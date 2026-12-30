/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The standard requests, and the parts of the type of any request.
 */

use crate::Setup;

pub const REQ_GET_STATUS: u8 = 0x00;
pub const REQ_CLEAR_FEATURE: u8 = 0x01;
pub const REQ_SET_FEATURE: u8 = 0x03;
pub const REQ_SET_ADDRESS: u8 = 0x05;
pub const REQ_GET_DESCRIPTOR: u8 = 0x06;
pub const REQ_GET_CONFIGURATION: u8 = 0x08;
pub const REQ_SET_CONFIGURATION: u8 = 0x09;
pub const REQ_GET_INTERFACE: u8 = 0x0a;
pub const REQ_SET_INTERFACE: u8 = 0x0b;

/// The data stage, if any, goes to the host.
pub const REQ_TYPE_IN: u8 = 0x80;
pub const REQ_TYPE_MASK: u8 = 0x60;
pub const REQ_TYPE_STANDARD: u8 = 0x00;
pub const REQ_TYPE_CLASS: u8 = 0x20;
pub const REQ_RECIPIENT_MASK: u8 = 0x1f;
pub const REQ_RECIPIENT_DEVICE: u8 = 0x00;
pub const REQ_RECIPIENT_INTERFACE: u8 = 0x01;
pub const REQ_RECIPIENT_ENDPOINT: u8 = 0x02;

pub const FEATURE_ENDPOINT_HALT: u16 = 0x00;

pub(crate) fn standard(request_type: u8, request: u8, value: u16, index: u16, length: u16) -> Setup {
    Setup { request_type: request_type | REQ_TYPE_STANDARD, request, value, index, length }
}
