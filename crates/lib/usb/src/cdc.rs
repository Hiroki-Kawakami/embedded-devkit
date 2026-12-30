/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * CDC ACM: serial ports over USB.
 */

pub mod device;

const CLASS_COMM: u8 = 0x02;
const SUBCLASS_ACM: u8 = 0x02;
const CLASS_DATA: u8 = 0x0a;
const CS_INTERFACE: u8 = 0x24;
const FUNCTIONAL_HEADER: u8 = 0x00;
const FUNCTIONAL_CALL_MANAGEMENT: u8 = 0x01;
const FUNCTIONAL_ACM: u8 = 0x02;
const FUNCTIONAL_UNION: u8 = 0x06;

const SET_LINE_CODING: u8 = 0x20;
const GET_LINE_CODING: u8 = 0x21;
const SET_CONTROL_LINE_STATE: u8 = 0x22;
const SEND_BREAK: u8 = 0x23;

/// What the host set for the port, which only matters to a bridge to a UART.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LineCoding {
    pub baud_rate: u32,
    /// 0 for 1 stop bit, 1 for 1.5, 2 for 2.
    pub stop_bits: u8,
    /// 0 none, 1 odd, 2 even, 3 mark, 4 space.
    pub parity: u8,
    pub data_bits: u8,
}

impl LineCoding {
    fn from_bytes(bytes: [u8; 7]) -> Self {
        let [a, b, c, d, stop_bits, parity, data_bits] = bytes;
        Self { baud_rate: u32::from_le_bytes([a, b, c, d]), stop_bits, parity, data_bits }
    }

    fn to_bytes(self) -> [u8; 7] {
        let [a, b, c, d] = self.baud_rate.to_le_bytes();
        [a, b, c, d, self.stop_bits, self.parity, self.data_bits]
    }
}
