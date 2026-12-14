/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The RSN element, the WPA vendor element and the RSNXE: what an AP offers and what we take.
 */

use alloc::vec;
use alloc::vec::Vec;

use crate::Error;

pub(crate) const RSN_OUI: [u8; 3] = [0x00, 0x0f, 0xac];
pub(crate) const WPA_OUI: [u8; 3] = [0x00, 0x50, 0xf2];
pub(crate) const EID_RSN: u8 = 48;
pub(crate) const EID_VENDOR: u8 = 221;
pub(crate) const EID_RSNX: u8 = 244;
const RSNX_SAE_H2E: u8 = 1 << 5;
const CAP_MFPR: u16 = 1 << 6;
const CAP_MFPC: u16 = 1 << 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Proto {
    /// WPA, in the vendor element.
    Wpa,
    /// WPA2 and WPA3, in the RSN element.
    Rsn,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Akm {
    Psk,
    PskSha256,
    Sae,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cipher {
    Tkip,
    Ccmp,
}

impl Cipher {
    /// The length of its temporal key.
    pub fn key_len(self) -> usize {
        match self {
            Cipher::Tkip => 32,
            Cipher::Ccmp => 16,
        }
    }

    fn suite_type(self) -> u8 {
        match self {
            Cipher::Tkip => 2,
            Cipher::Ccmp => 4,
        }
    }

    fn from_suite_type(t: u8) -> Option<Self> {
        match t {
            2 => Some(Cipher::Tkip),
            4 => Some(Cipher::Ccmp),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MgmtCipher {
    BipCmac128,
}

/// What is used with an AP.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Network {
    pub proto: Proto,
    pub akm: Akm,
    pub pairwise: Cipher,
    pub group: Cipher,
    /// Management frame protection, if it is used.
    pub mgmt_group: Option<MgmtCipher>,
    pub pmf_required: bool,
    /// SAE with hash-to-element rather than hunting and pecking.
    pub h2e: bool,
}

impl Akm {
    fn suite_type(self) -> u8 {
        match self {
            Akm::Psk => 2,
            Akm::PskSha256 => 6,
            Akm::Sae => 8,
        }
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        if self.0.len() < n {
            return Err(Error::Invalid);
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }

    fn u16(&mut self) -> Result<u16, Error> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn suites(&mut self, oui: [u8; 3]) -> Result<Vec<Option<u8>>, Error> {
        let count = self.u16()? as usize;
        let mut suites = Vec::with_capacity(count.min(8));
        for _ in 0..count {
            let s = self.take(4)?;
            suites.push((s[..3] == oui).then_some(s[3]));
        }
        Ok(suites)
    }
}

/// What an AP offers in its RSN or WPA element, with the defaults of the
/// standard where the element ends early. Suites are by their type, `None` for
/// those of another OUI than the protocol's.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Offer {
    pub proto: Proto,
    pub group: Option<u8>,
    pub pairwise: Vec<Option<u8>>,
    pub akms: Vec<Option<u8>>,
    pub caps: u16,
    /// `None` if the element has no group management cipher.
    pub mgmt_group: Option<Option<u8>>,
}

/// An RSN element or WPA vendor element, whole, with id and length.
pub fn parse(ie: &[u8]) -> Result<Offer, Error> {
    match ie.first() {
        Some(&EID_RSN) => parse_rsne(ie),
        Some(&EID_VENDOR) => parse_wpa_ie(ie),
        _ => Err(Error::Invalid),
    }
}

fn element_body(ie: &[u8], id: u8) -> Result<&[u8], Error> {
    if ie.len() < 2 || ie[0] != id || ie.len() != 2 + ie[1] as usize {
        return Err(Error::Invalid);
    }
    Ok(&ie[2..])
}

fn parse_rsne(ie: &[u8]) -> Result<Offer, Error> {
    let mut r = Reader(element_body(ie, EID_RSN)?);
    if r.u16()? != 1 {
        return Err(Error::Unsupported);
    }
    let mut offer = Offer {
        proto: Proto::Rsn,
        group: Some(4),
        pairwise: vec![Some(4)],
        akms: vec![Some(1)],
        caps: 0,
        mgmt_group: None,
    };
    if r.0.is_empty() {
        return Ok(offer);
    }
    let g = r.take(4)?;
    offer.group = (g[..3] == RSN_OUI).then_some(g[3]);
    if r.0.is_empty() {
        return Ok(offer);
    }
    offer.pairwise = r.suites(RSN_OUI)?;
    if r.0.is_empty() {
        return Ok(offer);
    }
    offer.akms = r.suites(RSN_OUI)?;
    if r.0.is_empty() {
        return Ok(offer);
    }
    offer.caps = r.u16()?;
    if r.0.is_empty() {
        return Ok(offer);
    }
    let pmkids = r.u16()? as usize;
    r.take(16 * pmkids)?;
    if r.0.len() >= 4 {
        let m = r.take(4)?;
        offer.mgmt_group = Some((m[..3] == RSN_OUI).then_some(m[3]));
    }
    Ok(offer)
}

fn parse_wpa_ie(ie: &[u8]) -> Result<Offer, Error> {
    let body = element_body(ie, EID_VENDOR)?;
    if body.len() < 4 || body[..3] != WPA_OUI || body[3] != 1 {
        return Err(Error::Invalid);
    }
    let mut r = Reader(&body[4..]);
    if r.u16()? != 1 {
        return Err(Error::Unsupported);
    }
    let mut offer = Offer {
        proto: Proto::Wpa,
        group: Some(2),
        pairwise: vec![Some(2)],
        akms: vec![Some(1)],
        caps: 0,
        mgmt_group: None,
    };
    if r.0.is_empty() {
        return Ok(offer);
    }
    let g = r.take(4)?;
    offer.group = (g[..3] == WPA_OUI).then_some(g[3]);
    if r.0.is_empty() {
        return Ok(offer);
    }
    offer.pairwise = r.suites(WPA_OUI)?;
    if r.0.is_empty() {
        return Ok(offer);
    }
    offer.akms = r.suites(WPA_OUI)?;
    Ok(offer)
}

fn ciphers(offer: &Offer) -> Result<(Cipher, Cipher), Error> {
    let group = offer.group.and_then(Cipher::from_suite_type).ok_or(Error::Unsupported)?;
    let has = |c: Cipher| offer.pairwise.contains(&Some(c.suite_type()));
    let pairwise = if has(Cipher::Ccmp) {
        Cipher::Ccmp
    } else if has(Cipher::Tkip) && group == Cipher::Tkip {
        Cipher::Tkip
    } else {
        return Err(Error::Unsupported);
    };
    Ok((pairwise, group))
}

fn select_rsn(rsne: &[u8], rsnxe: Option<&[u8]>) -> Result<Network, Error> {
    let offer = parse_rsne(rsne)?;
    let (pairwise, group) = ciphers(&offer)?;
    let mgmt_ok = offer.mgmt_group.is_none_or(|m| m == Some(6));
    let pmf = pairwise == Cipher::Ccmp && offer.caps & CAP_MFPC != 0 && mgmt_ok;
    if offer.caps & CAP_MFPR != 0 && !pmf {
        return Err(Error::Unsupported);
    }
    let has = |a: Akm| offer.akms.contains(&Some(a.suite_type()));
    let akm = if has(Akm::Sae) && pmf {
        Akm::Sae
    } else if has(Akm::PskSha256) {
        Akm::PskSha256
    } else if has(Akm::Psk) {
        Akm::Psk
    } else {
        return Err(Error::Unsupported);
    };
    let sae_only = akm == Akm::Sae && !has(Akm::Psk) && !has(Akm::PskSha256);
    let h2e = akm == Akm::Sae
        && rsnxe
            .and_then(|ie| element_body(ie, EID_RSNX).ok())
            .is_some_and(|b| b.first().is_some_and(|f| f & RSNX_SAE_H2E != 0));
    Ok(Network {
        proto: Proto::Rsn,
        akm,
        pairwise,
        group,
        mgmt_group: pmf.then_some(MgmtCipher::BipCmac128),
        pmf_required: pmf && (offer.caps & CAP_MFPR != 0 || sae_only),
        h2e,
    })
}

fn select_wpa(wpa_ie: &[u8]) -> Result<Network, Error> {
    let offer = parse_wpa_ie(wpa_ie)?;
    let (pairwise, group) = ciphers(&offer)?;
    if !offer.akms.contains(&Some(2)) {
        return Err(Error::Unsupported);
    }
    Ok(Network { proto: Proto::Wpa, akm: Akm::Psk, pairwise, group, mgmt_group: None, pmf_required: false, h2e: false })
}

/// Picks what to use with an AP from its RSN element, WPA vendor element and RSNXE (each whole,
/// with id and length), preferring RSN, SAE > PSK-SHA256 > PSK and CCMP > TKIP. See the README
/// for PMF and H2E.
pub fn select(rsne: Option<&[u8]>, wpa_ie: Option<&[u8]>, rsnxe: Option<&[u8]>) -> Result<Network, Error> {
    match (rsne, wpa_ie) {
        (Some(rsne), wpa_ie) => select_rsn(rsne, rsnxe).or_else(|e| wpa_ie.map_or(Err(e), select_wpa)),
        (None, Some(wpa_ie)) => select_wpa(wpa_ie),
        (None, None) => Err(Error::Unsupported),
    }
}

impl Network {
    /// Our RSN element, or WPA vendor element for `Proto::Wpa`, whole, for the association request.
    pub fn ie(&self) -> Vec<u8> {
        let (oui, mut ie) = match self.proto {
            Proto::Rsn => (RSN_OUI, vec![EID_RSN, 0]),
            Proto::Wpa => (WPA_OUI, vec![EID_VENDOR, 0, WPA_OUI[0], WPA_OUI[1], WPA_OUI[2], 1]),
        };
        let akm = match self.proto {
            Proto::Rsn => self.akm.suite_type(),
            Proto::Wpa => 2,
        };
        ie.extend_from_slice(&[1, 0]);
        ie.extend_from_slice(&oui);
        ie.push(self.group.suite_type());
        ie.extend_from_slice(&[1, 0]);
        ie.extend_from_slice(&oui);
        ie.push(self.pairwise.suite_type());
        ie.extend_from_slice(&[1, 0]);
        ie.extend_from_slice(&oui);
        ie.push(akm);
        if self.proto == Proto::Rsn {
            let mut caps = 0u16;
            if self.mgmt_group.is_some() {
                caps |= CAP_MFPC;
                if self.pmf_required {
                    caps |= CAP_MFPR;
                }
            }
            ie.extend_from_slice(&caps.to_le_bytes());
        }
        ie[1] = (ie.len() - 2) as u8;
        ie
    }

    /// Our RSNXE (H2E bit) when h2e, whole.
    pub fn rsnxe(&self) -> Option<Vec<u8>> {
        self.h2e.then(|| vec![EID_RSNX, 1, RSNX_SAE_H2E])
    }
}
