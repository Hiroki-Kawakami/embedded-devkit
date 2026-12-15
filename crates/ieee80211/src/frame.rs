/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Building and reading the frames of IEEE 802.11 that a station uses.
 */

use alloc::vec::Vec;

use devkit::device::wireless::wifi::Security;
use devkit::hal::wlan::Rate;

pub const HEADER: usize = 24;
pub const BROADCAST: [u8; 6] = [0xff; 6];

pub const ASSOC_REQUEST: u8 = 0x00;
pub const ASSOC_RESPONSE: u8 = 0x10;
pub const PROBE_REQUEST: u8 = 0x40;
pub const PROBE_RESPONSE: u8 = 0x50;
pub const BEACON: u8 = 0x80;
pub const DISASSOC: u8 = 0xa0;
pub const AUTH: u8 = 0xb0;
pub const DEAUTH: u8 = 0xc0;
pub const ACTION: u8 = 0xd0;
pub const DATA: u8 = 0x08;
pub const QOS_DATA: u8 = 0x88;

pub const TO_DS: u8 = 0x01;
pub const FROM_DS: u8 = 0x02;
pub const PROTECTED: u8 = 0x40;

pub const EID_SSID: u8 = 0;
pub const EID_RATES: u8 = 1;
pub const EID_DS: u8 = 3;
pub const EID_COUNTRY: u8 = 7;
pub const EID_RSN: u8 = 48;
pub const EID_EXT_RATES: u8 = 50;
pub const EID_MMIE: u8 = 76;
pub const EID_VENDOR: u8 = 221;
pub const EID_RSNX: u8 = 244;

const WPA_IE_HEAD: [u8; 4] = [0x00, 0x50, 0xf2, 0x01];
pub const CAP_ESS: u16 = 1 << 0;
pub const CAP_PRIVACY: u16 = 1 << 4;
pub const CAP_SHORT_PREAMBLE: u16 = 1 << 5;
pub const CAP_SHORT_SLOT: u16 = 1 << 10;

pub const ETHERTYPE_EAPOL: u16 = 0x888e;
const LLC_SNAP: [u8; 6] = [0xaa, 0xaa, 0x03, 0x00, 0x00, 0x00];
const LLC_BRIDGE_TUNNEL: [u8; 6] = [0xaa, 0xaa, 0x03, 0x00, 0x00, 0xf8];

pub const AUTH_OPEN: u16 = 0;
pub const AUTH_SAE: u16 = 3;
pub const ACTION_SA_QUERY: u8 = 8;

/// The legacy rates that the station offers, in units of 500 kb/s.
pub const RATES: [u8; 8] = [0x02, 0x04, 0x0b, 0x16, 0x0c, 0x12, 0x18, 0x24];
pub const EXT_RATES: [u8; 4] = [0x30, 0x48, 0x60, 0x6c];

pub fn kind(frame: &[u8]) -> u8 {
    frame.first().map_or(0xff, |fc| fc & 0xfc)
}

pub fn flags(frame: &[u8]) -> u8 {
    frame.get(1).copied().unwrap_or(0)
}

pub fn addr(frame: &[u8], n: usize) -> Option<[u8; 6]> {
    let start = 4 + 6 * n;
    frame.get(start..start + 6)?.try_into().ok()
}

pub fn is_group(address: &[u8; 6]) -> bool {
    address[0] & 1 != 0
}

pub fn header(kind: u8, flags: u8, a1: [u8; 6], a2: [u8; 6], a3: [u8; 6], seq: u16) -> Vec<u8> {
    let mut f = Vec::with_capacity(64);
    f.extend_from_slice(&[kind, flags, 0, 0]);
    f.extend_from_slice(&a1);
    f.extend_from_slice(&a2);
    f.extend_from_slice(&a3);
    f.extend_from_slice(&(seq << 4).to_le_bytes());
    f
}

pub fn element(f: &mut Vec<u8>, id: u8, body: &[u8]) {
    f.push(id);
    f.push(body.len() as u8);
    f.extend_from_slice(body);
}

pub fn rates(f: &mut Vec<u8>) {
    element(f, EID_RATES, &RATES);
    element(f, EID_EXT_RATES, &EXT_RATES);
}

/// Each element as (id, body). Stops at the first that does not fit.
pub fn elements(body: &[u8]) -> impl Iterator<Item = (u8, &[u8])> {
    let mut rest = body;
    core::iter::from_fn(move || {
        let (&id, after) = rest.split_first()?;
        let (&len, after) = after.split_first()?;
        let data = after.get(..len as usize)?;
        rest = &after[len as usize..];
        Some((id, data))
    })
}

#[derive(Clone, Debug)]
pub struct Bss {
    pub bssid: [u8; 6],
    pub ssid: Vec<u8>,
    pub channel: u8,
    pub rssi: i8,
    pub capability: u16,
    /// In units of 500 kb/s, with bit 7 for the basic ones.
    pub rates: Vec<u8>,
    /// Whole, with id and length.
    pub rsn: Option<Vec<u8>>,
    pub wpa: Option<Vec<u8>>,
    pub rsnx: Option<Vec<u8>>,
    /// Of the Country element.
    pub country: Option<[u8; 2]>,
}

fn whole(id: u8, data: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(data.len() + 2);
    element(&mut v, id, data);
    v
}

pub fn parse_bss(frame: &[u8], rssi: i8, channel: u8) -> Option<Bss> {
    let bssid = addr(frame, 2)?;
    let body = frame.get(HEADER..)?;
    let fixed = body.get(..12)?;
    let mut bss = Bss {
        bssid,
        ssid: Vec::new(),
        channel,
        rssi,
        capability: u16::from_le_bytes([fixed[10], fixed[11]]),
        rates: Vec::new(),
        rsn: None,
        wpa: None,
        rsnx: None,
        country: None,
    };
    for (id, data) in elements(&body[12..]) {
        match id {
            EID_SSID => bss.ssid = data.to_vec(),
            EID_RATES | EID_EXT_RATES => bss.rates.extend_from_slice(data),
            EID_DS if data.len() == 1 => bss.channel = data[0],
            EID_COUNTRY if data.len() >= 2 => bss.country = Some([data[0], data[1]]),
            EID_RSN => bss.rsn = Some(whole(id, data)),
            EID_RSNX => bss.rsnx = Some(whole(id, data)),
            EID_VENDOR if data.starts_with(&WPA_IE_HEAD) => bss.wpa = Some(whole(id, data)),
            _ => {}
        }
    }
    Some(bss)
}

impl Bss {
    /// Hidden networks send an empty name, or zeros.
    pub fn is_hidden(&self) -> bool {
        self.ssid.iter().all(|&b| b == 0)
    }

    pub fn security(&self) -> Security {
        let akms = |ie: &Option<Vec<u8>>| {
            ie.as_deref().and_then(|ie| devkit_supplicant::parse(ie).ok()).map(|offer| offer.akms)
        };
        if let Some(akms) = akms(&self.rsn) {
            let has = |t: u8| akms.contains(&Some(t));
            return if has(8) {
                Security::Wpa3Personal
            } else if has(2) || has(6) {
                Security::Wpa2Personal
            } else if has(1) || has(5) {
                Security::Enterprise
            } else {
                Security::Other
            };
        }
        if let Some(akms) = akms(&self.wpa) {
            return if akms.contains(&Some(2)) { Security::WpaPersonal } else { Security::Enterprise };
        }
        if self.capability & CAP_PRIVACY != 0 { Security::Wep } else { Security::Open }
    }

    /// The rates both sides have, slowest first, and the slowest basic one.
    pub fn common_rates(&self) -> (Vec<Rate>, Rate) {
        let mut common: Vec<Rate> = self.rates.iter().filter_map(|&r| Rate::from_units(r & 0x7f)).collect();
        common.sort_by_key(|r| r.units());
        common.dedup();
        let basic = self
            .rates
            .iter()
            .filter(|&&r| r & 0x80 != 0)
            .filter_map(|&r| Rate::from_units(r & 0x7f))
            .min_by_key(|r| r.units())
            .unwrap_or(Rate::Mbps1);
        (common, basic)
    }
}

pub fn probe_request(own: [u8; 6], ssid: &[u8], seq: u16) -> Vec<u8> {
    let mut f = header(PROBE_REQUEST, 0, BROADCAST, own, BROADCAST, seq);
    element(&mut f, EID_SSID, ssid);
    rates(&mut f);
    f
}

pub fn auth(own: [u8; 6], bssid: [u8; 6], seq: u16, algorithm: u16, transaction: u16, status: u16, body: &[u8]) -> Vec<u8> {
    let mut f = header(AUTH, 0, bssid, own, bssid, seq);
    f.extend_from_slice(&algorithm.to_le_bytes());
    f.extend_from_slice(&transaction.to_le_bytes());
    f.extend_from_slice(&status.to_le_bytes());
    f.extend_from_slice(body);
    f
}

/// Of an authentication frame: algorithm, transaction, status and what follows.
pub fn parse_auth(frame: &[u8]) -> Option<(u16, u16, u16, &[u8])> {
    let b = frame.get(HEADER..HEADER + 6)?;
    let word = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    Some((word(0), word(2), word(4), &frame[HEADER + 6..]))
}

pub fn assoc_request(own: [u8; 6], bss: &Bss, seq: u16, security: &[u8]) -> Vec<u8> {
    let mut f = header(ASSOC_REQUEST, 0, bss.bssid, own, bss.bssid, seq);
    let mut capability = CAP_ESS | CAP_SHORT_SLOT & bss.capability | CAP_SHORT_PREAMBLE & bss.capability;
    if bss.capability & CAP_PRIVACY != 0 {
        capability |= CAP_PRIVACY;
    }
    f.extend_from_slice(&capability.to_le_bytes());
    f.extend_from_slice(&10u16.to_le_bytes());
    element(&mut f, EID_SSID, &bss.ssid);
    rates(&mut f);
    f.extend_from_slice(security);
    f
}

/// Of an association response: status and AID.
pub fn parse_assoc_response(frame: &[u8]) -> Option<(u16, u16)> {
    let b = frame.get(HEADER..HEADER + 6)?;
    Some((u16::from_le_bytes([b[2], b[3]]), u16::from_le_bytes([b[4], b[5]]) & 0x3fff))
}

pub fn reason(frame: &[u8]) -> Option<u16> {
    let b = frame.get(HEADER..HEADER + 2)?;
    Some(u16::from_le_bytes([b[0], b[1]]))
}

pub fn data_header(own: [u8; 6], bssid: [u8; 6], destination: [u8; 6], seq: u16) -> Vec<u8> {
    header(DATA, TO_DS, bssid, own, destination, seq)
}

pub fn llc(f: &mut Vec<u8>, ethertype: u16) {
    f.extend_from_slice(&LLC_SNAP);
    f.extend_from_slice(&ethertype.to_be_bytes());
}

pub fn data_header_len(frame: &[u8]) -> usize {
    let mut len = HEADER;
    if kind(frame) & 0x80 != 0 {
        len += 2;
    }
    if flags(frame) & (TO_DS | FROM_DS) == TO_DS | FROM_DS {
        len += 6;
    }
    len
}

/// Of a plaintext data frame from the AP: the ethertype and payload after its
/// LLC/SNAP header.
pub fn payload(frame: &[u8], header_len: usize) -> Option<(u16, &[u8])> {
    let body = frame.get(header_len..)?;
    let head = body.get(..8)?;
    if head[..6] != LLC_SNAP && head[..6] != LLC_BRIDGE_TUNNEL {
        return None;
    }
    Some((u16::from_be_bytes([head[6], head[7]]), &body[8..]))
}

pub fn to_ethernet(frame: &[u8], ethertype: u16, payload: &[u8]) -> Option<Vec<u8>> {
    let destination = addr(frame, 0)?;
    let source = if flags(frame) & FROM_DS != 0 { addr(frame, 2)? } else { addr(frame, 1)? };
    let mut eth = Vec::with_capacity(14 + payload.len());
    eth.extend_from_slice(&destination);
    eth.extend_from_slice(&source);
    eth.extend_from_slice(&ethertype.to_be_bytes());
    eth.extend_from_slice(payload);
    Some(eth)
}

/// Verifies the MMIE of a group management frame with BIP-CMAC-128, and
/// returns its IPN, little-endian as in the frame, if the MIC checks.
pub fn bip_verify(igtk: &[u8; 16], frame: &[u8]) -> Option<[u8; 6]> {
    if frame.len() < HEADER + 18 {
        return None;
    }
    let mmie = &frame[frame.len() - 18..];
    if mmie[0] != EID_MMIE || mmie[1] != 16 {
        return None;
    }
    let mut aad = [0u8; 20];
    aad[0] = frame[0];
    aad[1] = frame[1] & !(0x08 | 0x10 | 0x20);
    aad[2..20].copy_from_slice(&frame[4..22]);
    let mut cmac = devkit_crypto::mac::Cmac::new(devkit_crypto::aes::Aes::new_128(igtk));
    cmac.update(&aad);
    cmac.update(&frame[HEADER..frame.len() - 8]);
    cmac.update(&[0; 8]);
    let mic = cmac.finalize();
    if !devkit_crypto::ct::eq(&mic[..8], &mmie[10..18]) {
        return None;
    }
    mmie[4..10].try_into().ok()
}
