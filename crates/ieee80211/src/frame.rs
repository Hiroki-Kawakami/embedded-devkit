/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Building and reading the frames of IEEE 802.11 that a station uses.
 */

use alloc::vec::Vec;

use devkit::device::wireless::wifi::Security;
use devkit::hal::wlan::{Contention, HeCapabilities, HtCapabilities, LegacyRate, Secondary};

pub const HEADER: usize = 24;
pub const BROADCAST: [u8; 6] = [0xff; 6];

pub const ASSOC_REQUEST: u8 = 0x00;
pub const ASSOC_RESPONSE: u8 = 0x10;
pub const REASSOC_REQUEST: u8 = 0x20;
pub const REASSOC_RESPONSE: u8 = 0x30;
pub const PROBE_REQUEST: u8 = 0x40;
pub const PROBE_RESPONSE: u8 = 0x50;
pub const BEACON: u8 = 0x80;
pub const DISASSOC: u8 = 0xa0;
pub const AUTH: u8 = 0xb0;
pub const DEAUTH: u8 = 0xc0;
pub const ACTION: u8 = 0xd0;
pub const DATA: u8 = 0x08;
pub const NULL: u8 = 0x48;
pub const QOS_DATA: u8 = 0x88;
pub const QOS_NULL: u8 = 0xc8;
pub const BLOCK_ACK_REQUEST: u8 = 0x84;
/// Of the first byte of the QoS Control field.
pub const QOS_AMSDU: u8 = 0x80;
pub const QOS_TID: u8 = 0x0f;

pub const TO_DS: u8 = 0x01;
pub const FROM_DS: u8 = 0x02;
pub const POWER_MANAGEMENT: u8 = 0x10;
pub const MORE_DATA: u8 = 0x20;
pub const PROTECTED: u8 = 0x40;

pub const EID_SSID: u8 = 0;
pub const EID_RATES: u8 = 1;
pub const EID_DS: u8 = 3;
pub const EID_TIM: u8 = 5;
pub const EID_COUNTRY: u8 = 7;
pub const EID_HT_CAPABILITIES: u8 = 45;
pub const EID_MEASUREMENT_REQUEST: u8 = 38;
pub const EID_MEASUREMENT_REPORT: u8 = 39;
pub const EID_RSN: u8 = 48;
pub const EID_EXT_RATES: u8 = 50;
pub const EID_AP_CHANNEL_REPORT: u8 = 51;
pub const EID_NEIGHBOR_REPORT: u8 = 52;
pub const EID_TIMEOUT_INTERVAL: u8 = 56;
pub const EID_HT_OPERATION: u8 = 61;
pub const EID_RRM_CAPABILITIES: u8 = 70;
pub const EID_COEXISTENCE: u8 = 72;
pub const EID_INTOLERANT_REPORT: u8 = 73;
pub const EID_OBSS_SCAN: u8 = 74;
pub const EID_MMIE: u8 = 76;
pub const EID_EXT_CAPABILITIES: u8 = 127;
pub const EID_EXTENSION: u8 = 255;
pub const EXT_HE_CAPABILITIES: u8 = 35;
pub const EXT_HE_OPERATION: u8 = 36;
pub const EID_VENDOR: u8 = 221;
pub const EID_RSNX: u8 = 244;

const WPA_IE_HEAD: [u8; 4] = [0x00, 0x50, 0xf2, 0x01];
const WMM_HEAD: [u8; 4] = [0x00, 0x50, 0xf2, 0x02];
const WMM_INFO: u8 = 0;
const WMM_PARAMETER: u8 = 1;
pub const CAP_ESS: u16 = 1 << 0;
pub const CAP_PRIVACY: u16 = 1 << 4;
pub const CAP_SHORT_PREAMBLE: u16 = 1 << 5;
pub const CAP_SHORT_SLOT: u16 = 1 << 10;
pub const CAP_RADIO_MEASUREMENT: u16 = 1 << 12;

pub const ETHERTYPE_EAPOL: u16 = 0x888e;
const LLC_SNAP: [u8; 6] = [0xaa, 0xaa, 0x03, 0x00, 0x00, 0x00];
const LLC_BRIDGE_TUNNEL: [u8; 6] = [0xaa, 0xaa, 0x03, 0x00, 0x00, 0xf8];

pub const AUTH_OPEN: u16 = 0;
pub const AUTH_SAE: u16 = 3;
pub const ACTION_BLOCK_ACK: u8 = 3;
pub const ACTION_PUBLIC: u8 = 4;
pub const ACTION_RADIO_MEASUREMENT: u8 = 5;
pub const ACTION_SA_QUERY: u8 = 8;
pub const ACTION_WNM: u8 = 10;
pub const MEASUREMENT_REQUEST: u8 = 0;
pub const MEASUREMENT_REPORT: u8 = 1;
pub const NEIGHBOR_REQUEST: u8 = 4;
pub const NEIGHBOR_RESPONSE: u8 = 5;
pub const BTM_QUERY: u8 = 6;
pub const BTM_REQUEST: u8 = 7;
pub const BTM_RESPONSE: u8 = 8;
pub const MEASUREMENT_BEACON: u8 = 5;
pub const BEACON_PASSIVE: u8 = 0;
pub const BEACON_TABLE: u8 = 2;
/// Of the Measurement Request Mode field: it enables or disables reports
/// that we would send by ourselves, rather than asking for one.
pub const REQUEST_ENABLE: u8 = 1 << 1;
/// Of the Measurement Report Mode field.
pub const REPORT_INCAPABLE: u8 = 1 << 1;
pub const REPORT_REFUSED: u8 = 1 << 2;
pub const BTM_ACCEPT: u8 = 0;
pub const BTM_REJECT: u8 = 1;
pub const BTM_NO_CANDIDATES: u8 = 7;
pub const BTM_REASON_BETTER_AP: u8 = 6;
pub const BTM_REASON_LOW_RSSI: u8 = 16;
pub const ADDBA_REQUEST: u8 = 0;
pub const ADDBA_RESPONSE: u8 = 1;
pub const DELBA: u8 = 2;
pub const PUBLIC_COEXISTENCE: u8 = 0;
pub const STATUS_SUCCESS: u16 = 0;
pub const STATUS_DECLINED: u16 = 37;
/// Associated already with PMF: the AP checks the old association first.
pub const STATUS_COMEBACK: u16 = 30;
const TIMEOUT_COMEBACK: u8 = 3;

const HT_CAP_WIDTH_40: u16 = 1 << 1;
const HT_CAP_SM_POWER_SAVE_OFF: u16 = 3 << 2;
const HT_CAP_SHORT_GI_20: u16 = 1 << 5;
const HT_CAP_SHORT_GI_40: u16 = 1 << 6;
const HT_CAP_RX_STBC_1: u16 = 1 << 8;
const HT_CAP_DSSS_40: u16 = 1 << 12;
pub const HT_CAP_INTOLERANT_40: u16 = 1 << 14;
const EXT_CAP_COEXISTENCE: u8 = 1 << 0;
/// Of the third byte.
const EXT_CAP_BSS_TRANSITION: u8 = 1 << 3;
/// Of the first byte of the RRM Enabled Capabilities element.
const RRM_NEIGHBOR_REPORT: u8 = 1 << 1;
const RRM_BEACON_PASSIVE: u8 = 1 << 4;
const RRM_BEACON_ACTIVE: u8 = 1 << 5;
const RRM_BEACON_TABLE: u8 = 1 << 6;
/// Of the BSS Transition Management Request.
const BTM_CANDIDATES: u8 = 1 << 0;
pub const BTM_DISASSOC_IMMINENT: u8 = 1 << 2;
const BTM_TERMINATION: u8 = 1 << 3;
const BTM_URL: u8 = 1 << 4;
const SUB_CANDIDATE_PREFERENCE: u8 = 3;
const SUB_SSID: u8 = 0;
const SUB_REPORTING_DETAIL: u8 = 2;
const SUB_REQUEST: u8 = 10;
const SUB_FRAME_BODY: u8 = 1;
/// The BSSID Information of a neighbor that we name: reachable, with the same
/// security.
const NEIGHBOR_INFO: u32 = 3 | 1 << 2;
const PHY_ERP: u8 = 6;
const PHY_HT: u8 = 7;
const PHY_HE: u8 = 14;
/// The longest Reported Frame Body subelement.
const FRAME_BODY_MAX: usize = 224;
/// Of the 20/40 BSS Coexistence element.
const COEXISTENCE_INTOLERANT: u8 = 1 << 1;
const COEXISTENCE_WIDTH_REQUEST: u8 = 1 << 2;
/// The operating class of 2.4 GHz with 20 MHz channels.
const OPERATING_CLASS_2G4: u8 = 81;

/// The legacy rates that the station offers, in units of 500 kb/s.
pub const RATES: [u8; 8] = [0x02, 0x04, 0x0b, 0x16, 0x0c, 0x12, 0x18, 0x24];
pub const EXT_RATES: [u8; 4] = [0x30, 0x48, 0x60, 0x6c];

pub fn kind(frame: &[u8]) -> u8 {
    frame.first().map_or(0xff, |fc| fc & 0xfc)
}

/// QoS Data or QoS Null, of a `kind`.
pub fn is_qos_data(kind: u8) -> bool {
    kind & 0x8c == 0x88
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
    /// It has a WMM element.
    pub wmm: bool,
    /// Of best effort, from the WMM Parameter element.
    pub best_effort: Option<Contention>,
    pub ht: Option<Ht>,
    /// The BSS Width Trigger Scan Interval of its OBSS Scan Parameters, in
    /// seconds.
    pub obss_scan_interval: Option<u16>,
    /// It asks that no BSS around use 40 MHz.
    pub forbids_40: bool,
    pub he: Option<He>,
    /// It answers Neighbor Report Requests (802.11k).
    pub neighbor_reports: bool,
    /// It manages BSS transitions (802.11v).
    pub bss_transition: bool,
    /// Of the frame it came in, after the header.
    pub body: Vec<u8>,
}

/// Of the HE Capabilities and HE Operation elements of a BSS.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct He {
    /// The highest HE-MCS of one spatial stream that it receives.
    pub max_mcs: u8,
    /// The packet extension that it needs, in µs.
    pub padding_us: u8,
    pub operation: HeOperation,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct HeOperation {
    /// `None` while disabled.
    pub color: Option<u8>,
    pub partial_color: bool,
    /// In units of 4 µs.
    pub default_pe: u8,
    pub er_su_disabled: bool,
}

/// Of the HE Capabilities element, after its extension ID.
fn parse_he_capabilities(data: &[u8]) -> Option<He> {
    let phy = data.get(6..17)?;
    let map = u16::from_le_bytes(data.get(17..19)?.try_into().ok()?);
    let max_mcs = match map & 3 {
        0 => 7,
        1 => 9,
        2 => 11,
        _ => return None,
    };
    let padding_us = if phy[6] & 0x80 != 0 { 16 } else { 8 * (phy[9] >> 6).min(2) };
    Some(He { max_mcs, padding_us, operation: HeOperation::default() })
}

/// Of the HE Operation element, after its extension ID.
pub fn parse_he_operation(data: &[u8]) -> Option<HeOperation> {
    let b = data.get(..4)?;
    let parameters = u32::from_le_bytes([b[0], b[1], b[2], 0]);
    Some(HeOperation {
        color: (b[3] & 0x80 == 0).then_some(b[3] & 0x3f),
        partial_color: b[3] & 0x40 != 0,
        default_pe: (parameters & 7) as u8,
        er_su_disabled: parameters & 1 << 16 != 0,
    })
}

pub fn he_operation(frame: &[u8]) -> Option<HeOperation> {
    elements(frame.get(HEADER + 12..)?)
        .find(|&(id, data)| id == EID_EXTENSION && data.first() == Some(&EXT_HE_OPERATION))
        .and_then(|(_, data)| parse_he_operation(&data[1..]))
}

pub fn he_capabilities(own: &HeCapabilities) -> Vec<u8> {
    let ss1: u16 = match own.max_mcs {
        11.. => 2,
        9 | 10 => 1,
        _ => 0,
    };
    let map = (0xfffc | ss1).to_le_bytes();
    let mut body = Vec::with_capacity(22);
    body.push(EXT_HE_CAPABILITIES);
    body.extend_from_slice(&own.mac);
    body.extend_from_slice(&own.phy);
    body.extend_from_slice(&[map[0], map[1], map[0], map[1]]);
    whole(EID_EXTENSION, &body)
}

/// Of the HT Capabilities element of a BSS, and its HT Operation element.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ht {
    pub capabilities: u16,
    /// The Maximum A-MPDU Length Exponent in [1:0], the Minimum MPDU Start
    /// Spacing in [4:2].
    pub ampdu: u8,
    /// Of MCS 0 to 7, those it receives.
    pub mcs: u8,
    /// Where its secondary channel is, if its stations may use 40 MHz.
    pub secondary: Secondary,
}

impl Ht {
    pub fn short_gi(&self, wide: bool) -> bool {
        self.capabilities & if wide { HT_CAP_SHORT_GI_40 } else { HT_CAP_SHORT_GI_20 } != 0
    }

    /// The most it takes in an A-MPDU, in bytes.
    pub fn max_ampdu(&self) -> u32 {
        (1 << (13 + (self.ampdu & 3))) - 1
    }

    pub fn spacing(&self) -> u8 {
        self.ampdu >> 2 & 7
    }
}

fn parse_ht_capabilities(data: &[u8]) -> Option<Ht> {
    let b = data.get(..4)?;
    Some(Ht { capabilities: u16::from_le_bytes([b[0], b[1]]), ampdu: b[2], mcs: b[3], secondary: Secondary::None })
}

/// Of the HT Operation element: where the secondary channel is, if 40 MHz
/// may be used.
fn parse_ht_operation(data: &[u8]) -> Option<Secondary> {
    let info = *data.get(1)?;
    if info & 1 << 2 == 0 {
        return Some(Secondary::None);
    }
    Some(match info & 3 {
        1 => Secondary::Above,
        3 => Secondary::Below,
        _ => Secondary::None,
    })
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
        wmm: false,
        best_effort: None,
        ht: None,
        obss_scan_interval: None,
        forbids_40: forbids_40(frame),
        he: None,
        neighbor_reports: false,
        bss_transition: false,
        body: body.to_vec(),
    };
    let mut secondary = None;
    let mut he_operation = None;
    for (id, data) in elements(&body[12..]) {
        match id {
            EID_HT_CAPABILITIES => bss.ht = parse_ht_capabilities(data),
            EID_HT_OPERATION => secondary = parse_ht_operation(data),
            EID_OBSS_SCAN if data.len() >= 6 => bss.obss_scan_interval = Some(u16::from_le_bytes([data[4], data[5]])),
            EID_RRM_CAPABILITIES => bss.neighbor_reports = data.first().is_some_and(|b| b & RRM_NEIGHBOR_REPORT != 0),
            EID_EXT_CAPABILITIES => bss.bss_transition = data.get(2).is_some_and(|b| b & EXT_CAP_BSS_TRANSITION != 0),
            EID_EXTENSION => match data.split_first() {
                Some((&EXT_HE_CAPABILITIES, rest)) => bss.he = parse_he_capabilities(rest),
                Some((&EXT_HE_OPERATION, rest)) => he_operation = parse_he_operation(rest),
                _ => {}
            },
            EID_SSID => bss.ssid = data.to_vec(),
            EID_RATES | EID_EXT_RATES => bss.rates.extend_from_slice(data),
            EID_DS if data.len() == 1 => bss.channel = data[0],
            EID_COUNTRY if data.len() >= 2 => bss.country = Some([data[0], data[1]]),
            EID_RSN => bss.rsn = Some(whole(id, data)),
            EID_RSNX => bss.rsnx = Some(whole(id, data)),
            EID_VENDOR if data.starts_with(&WPA_IE_HEAD) => bss.wpa = Some(whole(id, data)),
            EID_VENDOR if data.starts_with(&WMM_HEAD) => match data.get(4) {
                Some(&WMM_INFO) => bss.wmm = true,
                Some(&WMM_PARAMETER) => {
                    bss.wmm = true;
                    bss.best_effort = best_effort(data);
                }
                _ => {}
            },
            _ => {}
        }
    }
    if let Some(ht) = bss.ht.as_mut() {
        ht.secondary = secondary.unwrap_or(Secondary::None);
    }
    match (bss.he.as_mut(), he_operation) {
        (Some(he), Some(operation)) => he.operation = operation,
        _ => bss.he = None,
    }
    Some(bss)
}

/// The record of AC_BE: ACI/AIFSN, then ECWmin and ECWmax, after the
/// version, QoS Info and a reserved byte.
fn best_effort(data: &[u8]) -> Option<Contention> {
    data.get(8..24)?.chunks(4).find(|r| r[0] >> 5 & 3 == 0).map(|r| Contention {
        aifsn: r[0] & 0x0f,
        cw_min: (1 << (r[1] & 0x0f)) - 1,
        cw_max: (1 << (r[1] >> 4)) - 1,
    })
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
    pub fn common_rates(&self) -> (Vec<LegacyRate>, LegacyRate) {
        let mut common: Vec<LegacyRate> = self.rates.iter().filter_map(|&r| LegacyRate::from_units(r & 0x7f)).collect();
        common.sort_by_key(|r| r.units());
        common.dedup();
        let basic = self
            .rates
            .iter()
            .filter(|&&r| r & 0x80 != 0)
            .filter_map(|&r| LegacyRate::from_units(r & 0x7f))
            .min_by_key(|r| r.units())
            .unwrap_or(LegacyRate::Mbps1);
        (common, basic)
    }
}

/// Our HT Capabilities element, with 40 MHz if `wide`.
pub fn ht_capabilities(own: &HtCapabilities, wide: bool) -> Vec<u8> {
    let mut info = HT_CAP_SM_POWER_SAVE_OFF | HT_CAP_DSSS_40;
    if own.short_gi_20 {
        info |= HT_CAP_SHORT_GI_20;
    }
    if own.rx_stbc {
        info |= HT_CAP_RX_STBC_1;
    }
    if wide {
        info |= HT_CAP_WIDTH_40;
        if own.short_gi_40 {
            info |= HT_CAP_SHORT_GI_40;
        }
    }
    let mut body = [0u8; 26];
    body[..2].copy_from_slice(&info.to_le_bytes());
    body[2] = own.max_ampdu_exponent & 3 | (own.min_mpdu_spacing & 7) << 2;
    body[3] = 0xff;
    body[15] = 1;
    whole(EID_HT_CAPABILITIES, &body)
}

/// With `coexistence`, it takes part in 20/40 BSS coexistence management;
/// with `bss_transition`, in BSS transition management.
pub fn extended_capabilities(coexistence: bool, bss_transition: bool) -> Vec<u8> {
    let first = if coexistence { EXT_CAP_COEXISTENCE } else { 0 };
    if bss_transition {
        whole(EID_EXT_CAPABILITIES, &[first, 0, EXT_CAP_BSS_TRANSITION])
    } else {
        whole(EID_EXT_CAPABILITIES, &[first])
    }
}

/// Neighbor reports, and beacon reports of each mode.
pub fn rrm_capabilities() -> Vec<u8> {
    whole(EID_RRM_CAPABILITIES, &[RRM_NEIGHBOR_REPORT | RRM_BEACON_PASSIVE | RRM_BEACON_ACTIVE | RRM_BEACON_TABLE, 0, 0, 0, 0])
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

/// A Reassociation Request with `current`, the AP that we leave. `security`
/// and `capabilities` are whole elements; with `rrm`, `capabilities` has our
/// RRM Enabled Capabilities.
pub fn assoc_request(
    own: [u8; 6],
    bss: &Bss,
    seq: u16,
    current: Option<[u8; 6]>,
    rrm: bool,
    security: &[u8],
    capabilities: &[u8],
) -> Vec<u8> {
    let kind = if current.is_some() { REASSOC_REQUEST } else { ASSOC_REQUEST };
    let mut f = header(kind, 0, bss.bssid, own, bss.bssid, seq);
    let mut capability = CAP_ESS | CAP_SHORT_SLOT & bss.capability | CAP_SHORT_PREAMBLE & bss.capability;
    if bss.capability & CAP_PRIVACY != 0 {
        capability |= CAP_PRIVACY;
    }
    if rrm {
        capability |= CAP_RADIO_MEASUREMENT;
    }
    f.extend_from_slice(&capability.to_le_bytes());
    f.extend_from_slice(&10u16.to_le_bytes());
    if let Some(current) = current {
        f.extend_from_slice(&current);
    }
    element(&mut f, EID_SSID, &bss.ssid);
    rates(&mut f);
    f.extend_from_slice(security);
    f.extend_from_slice(capabilities);
    if bss.wmm {
        element(&mut f, EID_VENDOR, &[WMM_HEAD[0], WMM_HEAD[1], WMM_HEAD[2], WMM_HEAD[3], WMM_INFO, 1, 0]);
    }
    f
}

/// Of an association response: status and AID.
pub fn parse_assoc_response(frame: &[u8]) -> Option<(u16, u16)> {
    let b = frame.get(HEADER..HEADER + 6)?;
    Some((u16::from_le_bytes([b[2], b[3]]), u16::from_le_bytes([b[4], b[5]]) & 0x3fff))
}

/// Of an association response with status 30: the Association Comeback
/// Time of its Timeout Interval element, in TUs.
pub fn comeback(frame: &[u8]) -> Option<u32> {
    elements(frame.get(HEADER + 6..)?)
        .find(|&(id, data)| id == EID_TIMEOUT_INTERVAL && data.first() == Some(&TIMEOUT_COMEBACK))
        .and_then(|(_, data)| Some(u32::from_le_bytes(data.get(1..5)?.try_into().ok()?)))
}

pub fn reason(frame: &[u8]) -> Option<u16> {
    let b = frame.get(HEADER..HEADER + 2)?;
    Some(u16::from_le_bytes([b[0], b[1]]))
}

/// The body of an ADDBA Request, Response or DELBA frame, after the category
/// and action.
pub fn block_ack_action(action: u8, token: u8, fields: &[u16]) -> Vec<u8> {
    let mut body = Vec::with_capacity(3 + 2 * fields.len());
    body.extend_from_slice(&[ACTION_BLOCK_ACK, action]);
    if action != DELBA {
        body.push(token);
    }
    for field in fields {
        body.extend_from_slice(&field.to_le_bytes());
    }
    body
}

/// The Block Ack Parameter Set: immediate, without A-MSDUs.
pub fn block_ack_parameters(tid: u8, buffer: u16) -> u16 {
    1 << 1 | u16::from(tid & QOS_TID) << 2 | buffer << 6
}

/// Of a Block Ack Parameter Set: TID and buffer size.
pub fn parse_block_ack_parameters(parameters: u16) -> (u8, u16) {
    ((parameters >> 2 & 0xf) as u8, parameters >> 6)
}

pub fn block_ack_request(own: [u8; 6], bssid: [u8; 6], tid: u8, start: u16) -> Vec<u8> {
    let mut f = Vec::with_capacity(20);
    f.extend_from_slice(&[BLOCK_ACK_REQUEST, 0, 0, 0]);
    f.extend_from_slice(&bssid);
    f.extend_from_slice(&own);
    f.extend_from_slice(&(u16::from(tid & QOS_TID) << 12 | 1 << 2).to_le_bytes());
    f.extend_from_slice(&(start << 4).to_le_bytes());
    f
}

/// Of a Block Ack Request: transmitter, TID and starting sequence number.
pub fn parse_block_ack_request(frame: &[u8]) -> Option<([u8; 6], u8, u16)> {
    let b = frame.get(16..20)?;
    Some((addr(frame, 1)?, (u16::from_le_bytes([b[0], b[1]]) >> 12) as u8, u16::from_le_bytes([b[2], b[3]]) >> 4))
}

/// The body of a 20/40 BSS Coexistence Management frame: channels with
/// networks without HT, and whether one forbids 40 MHz.
pub fn coexistence(intolerant: bool, channels: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(8 + channels.len());
    body.extend_from_slice(&[ACTION_PUBLIC, PUBLIC_COEXISTENCE]);
    let info = if intolerant { COEXISTENCE_WIDTH_REQUEST } else { 0 };
    element(&mut body, EID_COEXISTENCE, &[info]);
    if !channels.is_empty() {
        let mut report = Vec::with_capacity(1 + channels.len());
        report.push(OPERATING_CLASS_2G4);
        report.extend_from_slice(channels);
        element(&mut body, EID_INTOLERANT_REPORT, &report);
    }
    body
}

/// An AP of a Neighbor Report element.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Neighbor {
    pub bssid: [u8; 6],
    pub channel: u8,
    /// Of BSS transition: 0 excludes it, 255 is the most preferred.
    pub preference: Option<u8>,
}

fn parse_neighbor(data: &[u8]) -> Option<Neighbor> {
    let bssid = data.get(..6)?.try_into().ok()?;
    let channel = *data.get(11)?;
    let preference = elements(data.get(13..)?)
        .find(|&(id, _)| id == SUB_CANDIDATE_PREFERENCE)
        .and_then(|(_, d)| d.first().copied());
    Some(Neighbor { bssid, channel, preference })
}

/// Of the Neighbor Report elements among `body`.
pub fn neighbors(body: &[u8]) -> Vec<Neighbor> {
    elements(body).filter(|&(id, _)| id == EID_NEIGHBOR_REPORT).filter_map(|(_, data)| parse_neighbor(data)).collect()
}

fn operating_class(channel: u8) -> u8 {
    if channel == 14 { OPERATING_CLASS_2G4 + 1 } else { OPERATING_CLASS_2G4 }
}

fn phy_type(bss: &Bss) -> u8 {
    if bss.he.is_some() {
        PHY_HE
    } else if bss.ht.is_some() {
        PHY_HT
    } else {
        PHY_ERP
    }
}

pub fn neighbor_request(token: u8) -> Vec<u8> {
    alloc::vec![ACTION_RADIO_MEASUREMENT, NEIGHBOR_REQUEST, token]
}

/// Of a BSS Transition Management Request, after the category and action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BtmRequest {
    pub token: u8,
    pub mode: u8,
    pub candidates: Vec<Neighbor>,
}

pub fn parse_btm_request(body: &[u8]) -> Option<BtmRequest> {
    let token = *body.get(2)?;
    let mode = *body.get(3)?;
    let mut at = 7;
    if mode & BTM_TERMINATION != 0 {
        at += 12;
    }
    if mode & BTM_URL != 0 {
        at += 1 + usize::from(*body.get(at)?);
    }
    let candidates = if mode & BTM_CANDIDATES != 0 { neighbors(body.get(at..)?) } else { Vec::new() };
    Some(BtmRequest { token, mode, candidates })
}

/// With `target`, where we go, if we accept.
pub fn btm_response(token: u8, status: u8, target: Option<[u8; 6]>) -> Vec<u8> {
    let mut body = alloc::vec![ACTION_WNM, BTM_RESPONSE, token, status, 0];
    if let Some(target) = target {
        body.extend_from_slice(&target);
    }
    body
}

/// `candidates` go most preferred first.
pub fn btm_query(token: u8, reason: u8, candidates: &[&Bss]) -> Vec<u8> {
    let mut body = alloc::vec![ACTION_WNM, BTM_QUERY, token, reason];
    for (i, bss) in candidates.iter().enumerate() {
        let mut data = Vec::with_capacity(16);
        data.extend_from_slice(&bss.bssid);
        data.extend_from_slice(&NEIGHBOR_INFO.to_le_bytes());
        data.extend_from_slice(&[operating_class(bss.channel), bss.channel, phy_type(bss)]);
        data.extend_from_slice(&[SUB_CANDIDATE_PREFERENCE, 1, 255u8.saturating_sub(i as u8)]);
        element(&mut body, EID_NEIGHBOR_REPORT, &data);
    }
    body
}

/// Of a Measurement Request element: its token, mode, type and request.
pub fn measurement_requests(body: &[u8]) -> impl Iterator<Item = (u8, u8, u8, &[u8])> {
    elements(body).filter(|&(id, data)| id == EID_MEASUREMENT_REQUEST && data.len() >= 3).map(|(_, d)| (d[0], d[1], d[2], &d[3..]))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeaconRequest {
    pub channel: u8,
    /// In TUs.
    pub duration: u16,
    pub mode: u8,
    pub bssid: [u8; 6],
    pub ssid: Option<Vec<u8>>,
    /// 0 without the frame body, 1 with the elements in `requested`, 2 with
    /// all of them.
    pub detail: u8,
    pub requested: Vec<u8>,
    /// Of its AP Channel Reports, those of 2.4 GHz.
    pub channels: Vec<u8>,
    /// It asks about 2.4 GHz.
    pub ours: bool,
}

fn is_2g4(class: u8) -> bool {
    (OPERATING_CLASS_2G4..=OPERATING_CLASS_2G4 + 3).contains(&class)
}

pub fn parse_beacon_request(data: &[u8]) -> Option<BeaconRequest> {
    let fixed = data.get(..13)?;
    let mut request = BeaconRequest {
        channel: fixed[1],
        duration: u16::from_le_bytes([fixed[4], fixed[5]]),
        mode: fixed[6],
        bssid: fixed[7..13].try_into().ok()?,
        ssid: None,
        detail: 2,
        requested: Vec::new(),
        channels: Vec::new(),
        ours: is_2g4(fixed[0]),
    };
    for (id, sub) in elements(&data[13..]) {
        match id {
            SUB_SSID => request.ssid = Some(sub.to_vec()),
            SUB_REPORTING_DETAIL => request.detail = sub.first().copied().unwrap_or(2),
            SUB_REQUEST => request.requested = sub.to_vec(),
            EID_AP_CHANNEL_REPORT => {
                if let Some((&class, channels)) = sub.split_first()
                    && is_2g4(class)
                {
                    request.channels.extend_from_slice(channels);
                    request.ours = true;
                }
            }
            _ => {}
        }
    }
    Some(request)
}

/// A Measurement Report element without a report, with `mode` saying why.
pub fn empty_report(token: u8, mode: u8, kind: u8) -> Vec<u8> {
    whole(EID_MEASUREMENT_REPORT, &[token, mode, kind])
}

/// A Measurement Report element of `bss`. `start` is the TSF of the serving AP
/// when the measurement began.
pub fn beacon_report(token: u8, request: &BeaconRequest, bss: &Bss, start: u64) -> Vec<u8> {
    let mut data = Vec::with_capacity(255);
    data.extend_from_slice(&[token, 0, MEASUREMENT_BEACON, operating_class(bss.channel), bss.channel]);
    data.extend_from_slice(&start.to_le_bytes());
    data.extend_from_slice(&request.duration.to_le_bytes());
    let rcpi = ((i16::from(bss.rssi) + 110) * 2).clamp(0, 220) as u8;
    data.extend_from_slice(&[phy_type(bss), rcpi, 255]);
    data.extend_from_slice(&bss.bssid);
    data.push(0);
    data.extend_from_slice(&(start as u32).to_le_bytes());
    if request.detail > 0
        && let Some(fixed) = bss.body.get(..12)
    {
        let mut frame_body = fixed.to_vec();
        let wanted = |id: u8| request.detail >= 2 || request.requested.contains(&id);
        for (id, element_data) in elements(&bss.body[12..]).filter(|&(id, _)| wanted(id)) {
            if frame_body.len() + 2 + element_data.len() > FRAME_BODY_MAX {
                break;
            }
            element(&mut frame_body, id, element_data);
        }
        element(&mut data, SUB_FRAME_BODY, &frame_body);
    }
    whole(EID_MEASUREMENT_REPORT, &data)
}

/// The body of a Radio Measurement Report frame.
pub fn measurement_report(dialog: u8, reports: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(3 + reports.len());
    body.extend_from_slice(&[ACTION_RADIO_MEASUREMENT, MEASUREMENT_REPORT, dialog]);
    body.extend_from_slice(reports);
    body
}

/// Of a beacon: where the secondary channel is, if 40 MHz may be used, from
/// its HT Operation element.
pub fn ht_secondary(frame: &[u8]) -> Option<Secondary> {
    elements(frame.get(HEADER + 12..)?).find(|&(id, _)| id == EID_HT_OPERATION).and_then(|(_, data)| parse_ht_operation(data))
}

/// Of a beacon or probe response: it asks that no BSS around use 40 MHz.
pub fn forbids_40(frame: &[u8]) -> bool {
    let Some(body) = frame.get(HEADER + 12..) else { return false };
    elements(body).any(|(id, data)| match id {
        EID_HT_CAPABILITIES => data.len() >= 2 && u16::from_le_bytes([data[0], data[1]]) & HT_CAP_INTOLERANT_40 != 0,
        EID_COEXISTENCE => data.first().is_some_and(|&info| info & COEXISTENCE_INTOLERANT != 0),
        _ => false,
    })
}

/// The MSDUs of an A-MSDU, each as destination, source and the LLC/SNAP
/// header with what follows.
pub fn msdus(body: &[u8]) -> impl Iterator<Item = ([u8; 6], [u8; 6], &[u8])> {
    let mut rest = body;
    core::iter::from_fn(move || {
        let head = rest.get(..14)?;
        let length = usize::from(u16::from_be_bytes([head[12], head[13]]));
        let msdu = rest.get(14..14 + length)?;
        let destination = head[..6].try_into().ok()?;
        let source = head[6..12].try_into().ok()?;
        rest = rest.get((14 + length).next_multiple_of(4)..).unwrap_or(&[]);
        Some((destination, source, msdu))
    })
}

/// With `qos`, QoS Data of best effort.
pub fn data_header(own: [u8; 6], bssid: [u8; 6], destination: [u8; 6], seq: u16, qos: bool) -> Vec<u8> {
    let mut f = header(if qos { QOS_DATA } else { DATA }, TO_DS, bssid, own, destination, seq);
    if qos {
        f.extend_from_slice(&[0, 0]);
    }
    f
}

/// A Null frame, or a QoS Null of best effort, which tells the AP whether we
/// doze.
pub fn null(own: [u8; 6], bssid: [u8; 6], seq: u16, doze: bool, qos: bool) -> Vec<u8> {
    let mut f = header(if qos { QOS_NULL } else { NULL }, TO_DS | if doze { POWER_MANAGEMENT } else { 0 }, bssid, own, bssid, seq);
    if qos {
        f.extend_from_slice(&[0, 0]);
    }
    f
}

/// Of a beacon: its TSF, and the beacon interval in microseconds.
pub fn beacon_timing(frame: &[u8]) -> Option<(u64, u64)> {
    let fixed = frame.get(HEADER..HEADER + 10)?;
    let tsf = u64::from_le_bytes(fixed[..8].try_into().ok()?);
    let interval = u64::from(u16::from_le_bytes([fixed[8], fixed[9]])) * 1024;
    (interval > 0).then_some((tsf, interval))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tim {
    /// Beacons until the next DTIM, 0 for this one.
    pub dtim_count: u8,
    pub dtim_period: u8,
    /// Group frames follow this DTIM beacon.
    pub group: bool,
    /// Frames to `aid` wait at the AP.
    pub ours: bool,
}

pub fn tim(frame: &[u8], aid: u16) -> Option<Tim> {
    let (_, data) = elements(frame.get(HEADER + 12..)?).find(|&(id, _)| id == EID_TIM)?;
    let (&dtim_count, rest) = data.split_first()?;
    let (&dtim_period, rest) = rest.split_first()?;
    let (&control, bitmap) = rest.split_first()?;
    let first = usize::from(control & 0xfe);
    let byte = usize::from(aid / 8);
    let ours = aid != 0
        && byte >= first
        && bitmap.get(byte - first).is_some_and(|b| b & 1 << (aid % 8) != 0);
    Some(Tim { dtim_count, dtim_period, group: control & 1 != 0, ours })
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
    Some(ethernet(destination, source, ethertype, payload))
}

pub fn ethernet(destination: [u8; 6], source: [u8; 6], ethertype: u16, payload: &[u8]) -> Vec<u8> {
    let mut eth = Vec::with_capacity(14 + payload.len());
    eth.extend_from_slice(&destination);
    eth.extend_from_slice(&source);
    eth.extend_from_slice(&ethertype.to_be_bytes());
    eth.extend_from_slice(payload);
    eth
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
