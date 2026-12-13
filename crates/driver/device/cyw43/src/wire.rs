/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What goes over the WLAN function: SDPCM frames of control (CDC), events and
 * data (BDC), and the records of the firmware's ioctls and events.
 */

use devkit::device::wireless::wifi::Security;

pub const SDPCM_HEADER: usize = 12;
const CDC_HEADER: usize = 16;
const BDC_HEADER: usize = 4;
/// Between the SDPCM and BDC headers of data that is sent.
const DATA_PADDING: usize = 2;
pub const CONTROL_HEADERS: usize = SDPCM_HEADER + CDC_HEADER;
pub const DATA_HEADERS: usize = SDPCM_HEADER + DATA_PADDING + BDC_HEADER;

pub const CHANNEL_CONTROL: u8 = 0;
pub const CHANNEL_EVENT: u8 = 1;
pub const CHANNEL_DATA: u8 = 2;

const CDC_SET: u16 = 2;
const BDC_VERSION: u8 = 2 << 4;

pub const IOCTL_UP: u32 = 2;
pub const IOCTL_DOWN: u32 = 3;
pub const IOCTL_SET_INFRA: u32 = 20;
pub const IOCTL_SET_AUTH: u32 = 22;
pub const IOCTL_SET_SSID: u32 = 26;
pub const IOCTL_DISASSOC: u32 = 52;
pub const IOCTL_SET_ANTDIV: u32 = 64;
pub const IOCTL_SET_PM: u32 = 86;
pub const IOCTL_SET_GMODE: u32 = 110;
pub const IOCTL_GET_RSSI: u32 = 127;
pub const IOCTL_SET_WSEC: u32 = 134;
pub const IOCTL_SET_BAND: u32 = 142;
pub const IOCTL_SET_WPA_AUTH: u32 = 165;
pub const IOCTL_GET_VAR: u32 = 262;
pub const IOCTL_SET_VAR: u32 = 263;
pub const IOCTL_SET_WSEC_PMK: u32 = 268;

pub const EVENT_SET_SSID: u32 = 0;
pub const EVENT_JOIN: u32 = 1;
pub const EVENT_AUTH: u32 = 3;
pub const EVENT_DEAUTH: u32 = 5;
pub const EVENT_DEAUTH_IND: u32 = 6;
pub const EVENT_DISASSOC: u32 = 11;
pub const EVENT_DISASSOC_IND: u32 = 12;
pub const EVENT_LINK: u32 = 16;
pub const EVENT_PSK_SUP: u32 = 46;
pub const EVENT_ESCAN_RESULT: u32 = 69;
pub const EVENTS: [u32; 10] = [
    EVENT_SET_SSID,
    EVENT_JOIN,
    EVENT_AUTH,
    EVENT_DEAUTH,
    EVENT_DEAUTH_IND,
    EVENT_DISASSOC,
    EVENT_DISASSOC_IND,
    EVENT_LINK,
    EVENT_PSK_SUP,
    EVENT_ESCAN_RESULT,
];

pub const STATUS_SUCCESS: u32 = 0;
pub const STATUS_FAIL: u32 = 1;
pub const STATUS_NO_NETWORKS: u32 = 3;
pub const STATUS_UNSOLICITED: u32 = 6;
pub const STATUS_PARTIAL: u32 = 8;

const ETHER_TYPE_LINK_CTL: u16 = 0x886c;
const BROADCOM_OUI: [u8; 3] = [0x00, 0x10, 0x18];
const SUBTYPE_VENDOR_LONG: u16 = 32769;
const USER_SUBTYPE_EVENT: u16 = 1;
const EVENT_PACKET: usize = 72;

fn le16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn be16(b: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([b[at], b[at + 1]])
}

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn sdpcm_header(out: &mut [u8], len: usize, sequence: u8, channel: u8, header_len: usize) {
    out[0..2].copy_from_slice(&(len as u16).to_le_bytes());
    out[2..4].copy_from_slice(&(!(len as u16)).to_le_bytes());
    out[4] = sequence;
    out[5] = channel;
    out[6] = 0;
    out[7] = header_len as u8;
    out[8..12].fill(0);
}

/// An ioctl in `out`, which has room for it and up to 3 bytes of padding;
/// returns the length to send, padded to whole words.
pub fn control(out: &mut [u8], sequence: u8, id: u16, set: bool, cmd: u32, data: &[u8]) -> usize {
    let len = CONTROL_HEADERS + data.len();
    sdpcm_header(out, len, sequence, CHANNEL_CONTROL, SDPCM_HEADER);
    let cdc = &mut out[SDPCM_HEADER..CONTROL_HEADERS];
    cdc[0..4].copy_from_slice(&cmd.to_le_bytes());
    cdc[4..8].copy_from_slice(&(data.len() as u32).to_le_bytes());
    cdc[8..10].copy_from_slice(&(if set { CDC_SET } else { 0 }).to_le_bytes());
    cdc[10..12].copy_from_slice(&id.to_le_bytes());
    cdc[12..16].fill(0);
    out[CONTROL_HEADERS..len].copy_from_slice(data);
    let padded = len.next_multiple_of(4);
    out[len..padded].fill(0);
    padded
}

/// An Ethernet frame in `out`, as `control` puts an ioctl.
pub fn data(out: &mut [u8], sequence: u8, frame: &[u8]) -> usize {
    let len = DATA_HEADERS + frame.len();
    sdpcm_header(out, len, sequence, CHANNEL_DATA, SDPCM_HEADER + DATA_PADDING);
    out[SDPCM_HEADER..SDPCM_HEADER + DATA_PADDING].fill(0);
    out[SDPCM_HEADER + DATA_PADDING..DATA_HEADERS].copy_from_slice(&[BDC_VERSION, 0, 0, 0]);
    out[DATA_HEADERS..len].copy_from_slice(frame);
    let padded = len.next_multiple_of(4);
    out[len..padded].fill(0);
    padded
}

pub struct Sdpcm<'a> {
    pub channel: u8,
    pub credit: u8,
    pub payload: &'a [u8],
}

pub fn sdpcm(packet: &[u8]) -> Option<Sdpcm<'_>> {
    if packet.len() < SDPCM_HEADER {
        return None;
    }
    let len = le16(packet, 0);
    if len != !le16(packet, 2) || len as usize > packet.len() {
        return None;
    }
    let header_len = packet[7] as usize;
    if header_len < SDPCM_HEADER || header_len > len as usize {
        return None;
    }
    Some(Sdpcm { channel: packet[5] & 0x0f, credit: packet[9], payload: &packet[header_len..len as usize] })
}

pub struct Response<'a> {
    pub id: u16,
    pub status: u32,
    pub data: &'a [u8],
}

pub fn response(payload: &[u8]) -> Option<Response<'_>> {
    if payload.len() < CDC_HEADER {
        return None;
    }
    let len = (le32(payload, 4) as usize).min(payload.len() - CDC_HEADER);
    Some(Response { id: le16(payload, 10), status: le32(payload, 12), data: &payload[CDC_HEADER..CDC_HEADER + len] })
}

/// What follows the BDC header of an event or data.
pub fn bdc(payload: &[u8]) -> Option<&[u8]> {
    let offset = BDC_HEADER + 4 * *payload.get(3)? as usize;
    payload.get(offset..)
}

pub struct Event<'a> {
    pub kind: u32,
    pub status: u32,
    pub reason: u32,
    pub flags: u16,
    pub addr: [u8; 6],
    pub data: &'a [u8],
}

pub fn event(packet: &[u8]) -> Option<Event<'_>> {
    if packet.len() < EVENT_PACKET
        || be16(packet, 12) != ETHER_TYPE_LINK_CTL
        || be16(packet, 14) != SUBTYPE_VENDOR_LONG
        || packet[19..22] != BROADCOM_OUI
        || be16(packet, 22) != USER_SUBTYPE_EVENT
    {
        return None;
    }
    let message = &packet[24..];
    let len = be32(message, 20) as usize;
    Some(Event {
        kind: be32(message, 4),
        status: be32(message, 8),
        reason: be32(message, 12),
        flags: be16(message, 2),
        addr: message[24..30].try_into().ok()?,
        data: packet.get(EVENT_PACKET..EVENT_PACKET + len)?,
    })
}

/// An access point that a scan found, with what joining it takes.
#[derive(Clone)]
pub struct Bss {
    pub ssid: [u8; 32],
    pub ssid_len: u8,
    pub bssid: [u8; 6],
    pub channel: u8,
    pub rssi: i16,
    pub security: Security,
    pub psk: bool,
    pub sae: bool,
}

impl Bss {
    pub fn ssid(&self) -> &[u8] {
        &self.ssid[..self.ssid_len as usize]
    }
}

const SCAN_RESULTS: usize = 12;
const BSS_INFO: usize = 128;
const CAPABILITY_PRIVACY: u16 = 1 << 4;
const IE_RSN: u8 = 48;
const IE_VENDOR: u8 = 221;
const WPA_OUI_TYPE: [u8; 4] = [0x00, 0x50, 0xf2, 0x01];
const RSN_OUI: [u8; 3] = [0x00, 0x0f, 0xac];

/// The record of an ESCAN_RESULT event that is partial.
pub fn bss(data: &[u8]) -> Option<Bss> {
    let info = data.get(SCAN_RESULTS..)?;
    if info.len() < BSS_INFO {
        return None;
    }
    let ssid_len = info[18].min(32);
    let mut ssid = [0; 32];
    ssid[..ssid_len as usize].copy_from_slice(&info[19..19 + ssid_len as usize]);
    let chanspec = le16(info, 72);
    let channel = match info[88] {
        0 => chanspec as u8,
        control => control,
    };
    let ie_offset = le16(info, 116) as usize;
    let ie_len = le32(info, 120) as usize;
    let ies = info.get(ie_offset..ie_offset.checked_add(ie_len)?).unwrap_or(&[]);
    let (mut psk, mut sae, mut enterprise, mut rsn, mut wpa) = (false, false, false, false, false);
    let mut rest = ies;
    while rest.len() >= 2 {
        let (id, len) = (rest[0], rest[1] as usize);
        let Some(body) = rest.get(2..2 + len) else { break };
        match id {
            IE_RSN => {
                rsn = true;
                for akm in akms(body) {
                    match akm {
                        2 | 6 => psk = true,
                        8 | 24 => sae = true,
                        1 | 3 | 5 => enterprise = true,
                        _ => {}
                    }
                }
            }
            IE_VENDOR if body.len() >= 4 && body[..4] == WPA_OUI_TYPE => wpa = true,
            _ => {}
        }
        rest = &rest[2 + len..];
    }
    let security = if sae {
        Security::Wpa3Personal
    } else if psk {
        Security::Wpa2Personal
    } else if enterprise {
        Security::Enterprise
    } else if rsn {
        Security::Other
    } else if wpa {
        Security::WpaPersonal
    } else if le16(info, 16) & CAPABILITY_PRIVACY != 0 {
        Security::Wep
    } else {
        Security::Open
    };
    Some(Bss {
        ssid,
        ssid_len,
        bssid: info[8..14].try_into().ok()?,
        channel,
        rssi: le16(info, 78) as i16,
        security,
        psk: psk || (wpa && !rsn),
        sae,
    })
}

/// The AKM suites of an RSN element, of the IEEE OUI.
fn akms(rsn: &[u8]) -> impl Iterator<Item = u8> + '_ {
    let pairwise = rsn.get(6..8).map_or(0, |c| u16::from_le_bytes([c[0], c[1]]) as usize);
    let at = 8 + 4 * pairwise;
    let count = rsn.get(at..at + 2).map_or(0, |c| u16::from_le_bytes([c[0], c[1]]) as usize);
    (0..count).filter_map(move |i| {
        let suite = rsn.get(at + 2 + 4 * i..at + 6 + 4 * i)?;
        (suite[..3] == RSN_OUI).then_some(suite[3])
    })
}

#[cfg(test)]
mod tests;
