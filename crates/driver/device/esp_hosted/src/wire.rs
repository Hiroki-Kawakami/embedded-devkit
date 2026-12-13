/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The SDIO wire format of esp-hosted 2.12: packet headers, interfaces and the
 * TLVs of its private events.
 */

pub const HEADER_LEN: usize = 12;
pub const BUF_SIZE: usize = 1536;
pub const MAX_PAYLOAD: usize = BUF_SIZE - HEADER_LEN;
pub const MAX_SERIAL: usize = 8192;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum If {
    Sta = 1,
    Serial = 3,
    Hci = 4,
    Priv = 5,
    Test = 6,
    Log = 8,
}

impl If {
    pub fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            1 => Self::Sta,
            3 => Self::Serial,
            4 => Self::Hci,
            5 => Self::Priv,
            6 => Self::Test,
            8 => Self::Log,
            _ => return None,
        })
    }

    /// RPCs, HCI and the link's own events, which have buffers of their own
    /// and go out first.
    pub fn is_control(self) -> bool {
        matches!(self, Self::Serial | Self::Priv | Self::Hci)
    }
}

pub const FLAG_MORE_FRAGMENT: u8 = 1 << 0;

pub const H2S_OPEN_DATA_PATH: u8 = 0;

pub const PRIV_EVENT_INIT: u8 = 0x22;
pub const PRIV_EVENT_EXT_CTRL: u8 = 0x23;

pub const TLV_CAPABILITY: u8 = 0x11;
pub const TLV_CHIP_ID: u8 = 0x12;
pub const TLV_FW_VERSION: u8 = 0x17;
pub const TLV_EXT_CAPS: u8 = 0x30;

pub const TLV_HOST_CAPABILITIES: u8 = 0x44;
pub const TLV_RCVD_CHIP_ID: u8 = 0x45;
pub const TLV_SLV_TEST_RAW_TP: u8 = 0x46;
pub const TLV_THROTTLE_HIGH: u8 = 0x47;
pub const TLV_THROTTLE_LOW: u8 = 0x48;

pub const TLV_CTRL_LOG: u8 = 0x01;

pub const EXT_CAP_LOG: u32 = 1 << 0;
pub const EXT_CAP_RX_AGGR: u32 = 1 << 2;

pub const SERIAL_TLV_EP: u8 = 0x01;
pub const SERIAL_TLV_DATA: u8 = 0x02;
pub const SERIAL_EP_RSP: &[u8; 6] = b"RPCRsp";

pub const CHIP_ID_C6: u8 = 0x0d;

/// The registers of the slave's function 1.
pub const REG_TOKEN_RDATA: u32 = 0x044;
pub const REG_INT_RAW: u32 = 0x050;
pub const REG_PKT_LEN: u32 = 0x060;
pub const REG_H2S_INT: u32 = 0x08c;
pub const REG_INT_CLR: u32 = 0x0d4;
/// Packets are read and written to end here.
pub const DATA_END_ADDR: u32 = 0x1f800;

pub const S2H_NEW_PACKET: u32 = 1 << 23;
pub const PKT_LEN_MASK: u32 = 0xf_ffff;
pub const TOKEN_MASK: u32 = 0xfff;

#[derive(Clone, Copy, Debug)]
pub struct Header {
    pub if_type: u8,
    pub flags: u8,
    pub len: u16,
    pub offset: u16,
    pub pkt_type: u8,
}

impl Header {
    pub fn write(&self, out: &mut [u8]) {
        out[..HEADER_LEN].fill(0);
        out[0] = self.if_type & 0x0f;
        out[1] = self.flags;
        out[2..4].copy_from_slice(&self.len.to_le_bytes());
        out[4..6].copy_from_slice(&self.offset.to_le_bytes());
        out[11] = self.pkt_type;
    }

    pub fn read(data: &[u8]) -> Self {
        Self {
            if_type: data[0] & 0x0f,
            flags: data[1],
            len: u16::from_le_bytes([data[2], data[3]]),
            offset: u16::from_le_bytes([data[4], data[5]]),
            pkt_type: data[11],
        }
    }
}
