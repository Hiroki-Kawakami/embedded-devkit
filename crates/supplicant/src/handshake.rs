/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The 4-way and group key handshakes with EAPOL-Key frames.
 */

use alloc::vec;
use alloc::vec::Vec;

use devkit_crypto::aes::{self, Aes};
use devkit_crypto::ct;
use devkit_crypto::hash::{Md5, Sha1};
use devkit_crypto::mac::{Cmac, Hmac};
use devkit_crypto::rc4::Rc4;

use crate::ie::{EID_RSN, EID_RSNX, EID_VENDOR, RSN_OUI, WPA_OUI};
use crate::prf::{kdf_sha256, prf_sha1};
use crate::{Akm, Cipher, Error, Network, Proto};

const KI_PAIRWISE: u16 = 1 << 3;
const KI_INDEX: u16 = 3 << 4;
const KI_INSTALL: u16 = 1 << 6;
const KI_ACK: u16 = 1 << 7;
const KI_MIC: u16 = 1 << 8;
const KI_SECURE: u16 = 1 << 9;
const KI_ERROR: u16 = 1 << 10;
const KI_REQUEST: u16 = 1 << 11;
const KI_ENCRYPTED: u16 = 1 << 12;

const DESC_RSN: u8 = 2;
const DESC_WPA: u8 = 254;

const KEY_INFO: usize = 5;
const KEY_LEN: usize = 7;
const REPLAY: usize = 9;
const NONCE: usize = 17;
const IV: usize = 49;
const RSC: usize = 65;
const MIC: usize = 81;
const DATA_LEN: usize = 97;
const DATA: usize = 99;

/// What the driver does, in the order given.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Action {
    /// An 802.1X PDU to send to the AP.
    Send(Vec<u8>),
    /// The temporal key; for TKIP 32 bytes: TK, then the MIC keys of frames from the AP, then to it.
    InstallPairwise { cipher: Cipher, key: Vec<u8> },
    /// The GTK as received; `rsc` as in the frame, little-endian; `tx` as the AP set it.
    InstallGroup { cipher: Cipher, index: u8, key: Vec<u8>, rsc: [u8; 8], tx: bool },
    /// `ipn` as in the KDE, little-endian.
    InstallIgtk { index: u16, key: [u8; 16], ipn: [u8; 6] },
    /// The first 4-way handshake and group key are done.
    Complete,
}

struct Ptk {
    kck: [u8; 16],
    kek: [u8; 16],
    tk: [u8; 32],
}

impl Drop for Ptk {
    fn drop(&mut self) {
        ct::zeroize(&mut self.kck);
        ct::zeroize(&mut self.kek);
        ct::zeroize(&mut self.tk);
    }
}

struct Frame<'a> {
    pdu: &'a [u8],
    info: u16,
    key_len: u16,
    replay: [u8; 8],
    nonce: [u8; 32],
    data: &'a [u8],
}

impl<'a> Frame<'a> {
    fn parse(eapol: &'a [u8], proto: Proto) -> Result<Self, Error> {
        if eapol.len() < DATA || eapol[1] != 3 {
            return Err(Error::Invalid);
        }
        let len = 4 + u16::from_be_bytes([eapol[2], eapol[3]]) as usize;
        if len < DATA || len > eapol.len() {
            return Err(Error::Invalid);
        }
        let pdu = &eapol[..len];
        let desc = if proto == Proto::Rsn { DESC_RSN } else { DESC_WPA };
        if pdu[4] != desc {
            return Err(Error::Invalid);
        }
        let data_len = u16::from_be_bytes([pdu[DATA_LEN], pdu[DATA_LEN + 1]]) as usize;
        if DATA + data_len > len {
            return Err(Error::Invalid);
        }
        Ok(Self {
            pdu,
            info: u16::from_be_bytes([pdu[KEY_INFO], pdu[KEY_INFO + 1]]),
            key_len: u16::from_be_bytes([pdu[KEY_LEN], pdu[KEY_LEN + 1]]),
            replay: pdu[REPLAY..REPLAY + 8].try_into().unwrap(),
            nonce: pdu[NONCE..NONCE + 32].try_into().unwrap(),
            data: &pdu[DATA..DATA + data_len],
        })
    }

    fn iv(&self) -> &[u8] {
        &self.pdu[IV..IV + 16]
    }

    fn rsc(&self) -> [u8; 8] {
        self.pdu[RSC..RSC + 8].try_into().unwrap()
    }
}

fn mic(version: u16, kck: &[u8; 16], pdu: &[u8]) -> [u8; 16] {
    match version {
        1 => Hmac::<Md5>::mac(kck, pdu),
        2 => Hmac::<Sha1>::mac(kck, pdu)[..16].try_into().unwrap(),
        _ => Cmac::mac(&Aes::new_128(kck), pdu),
    }
}

fn verify_mic(version: u16, kck: &[u8; 16], pdu: &[u8]) -> bool {
    let mut copy = pdu.to_vec();
    copy[MIC..MIC + 16].fill(0);
    ct::eq(&mic(version, kck, &copy), &pdu[MIC..MIC + 16])
}

#[derive(Default)]
struct KeyData<'a> {
    rsne: Option<&'a [u8]>,
    wpa_ie: Option<&'a [u8]>,
    rsnxe: Option<&'a [u8]>,
    gtk: Option<&'a [u8]>,
    igtk: Option<&'a [u8]>,
}

fn parse_key_data(data: &[u8]) -> Result<KeyData<'_>, Error> {
    let mut kd = KeyData::default();
    let mut rest = data;
    while !rest.is_empty() {
        if rest[0] == EID_VENDOR && rest.get(1).is_none_or(|&len| len == 0) {
            break;
        }
        if rest.len() < 2 || rest.len() < 2 + rest[1] as usize {
            return Err(Error::Invalid);
        }
        let (element, tail) = rest.split_at(2 + rest[1] as usize);
        let body = &element[2..];
        match element[0] {
            EID_RSN if kd.rsne.is_none() => kd.rsne = Some(element),
            EID_RSNX if kd.rsnxe.is_none() => kd.rsnxe = Some(element),
            EID_VENDOR if body.len() >= 4 => match (&body[..3], body[3]) {
                (oui, 1) if oui == WPA_OUI && kd.wpa_ie.is_none() => kd.wpa_ie = Some(element),
                (oui, 1) if oui == RSN_OUI => kd.gtk = Some(&body[4..]),
                (oui, 9) if oui == RSN_OUI => kd.igtk = Some(&body[4..]),
                _ => {}
            },
            _ => {}
        }
        rest = tail;
    }
    Ok(kd)
}

/// The 4-way and group key handshakes with an AP, through the whole association: rekeys of the
/// PTK and GTK too.
pub struct Handshake {
    network: Network,
    pmk: [u8; 32],
    own: [u8; 6],
    ap: [u8; 6],
    own_ie: Vec<u8>,
    ap_ie: Vec<u8>,
    ap_rsnxe: Option<Option<Vec<u8>>>,
    snonce: [u8; 32],
    renew_snonce: bool,
    anonce: Option<[u8; 32]>,
    tptk: Option<Ptk>,
    ptk: Option<Ptk>,
    pairwise_installed: bool,
    replay: Option<[u8; 8]>,
    request_counter: u64,
    gtk: Vec<u8>,
    igtk: Option<[u8; 16]>,
    in_progress: bool,
    complete: bool,
}

impl Handshake {
    /// `own_ie` is what `Network::ie` gave and went into the association request; `ap_ie` the
    /// AP's element of the same protocol from its beacon or probe response, checked against
    /// message 3, or empty if it is not known. `pmk` is 32 bytes.
    pub fn new(network: Network, pmk: &[u8], own: [u8; 6], ap: [u8; 6], own_ie: &[u8], ap_ie: &[u8]) -> Self {
        Self {
            network,
            pmk: pmk.try_into().expect("a PMK of 32 bytes"),
            own,
            ap,
            own_ie: own_ie.to_vec(),
            ap_ie: ap_ie.to_vec(),
            ap_rsnxe: None,
            snonce: [0; 32],
            renew_snonce: true,
            anonce: None,
            tptk: None,
            ptk: None,
            pairwise_installed: false,
            replay: None,
            request_counter: 0,
            gtk: Vec::new(),
            igtk: None,
            in_progress: false,
            complete: false,
        }
    }

    /// Also checks message 3 against the AP's RSNXE from its beacon or probe response, whole,
    /// or against there being none. Without this, message 3's RSNXE is not checked.
    pub fn with_ap_rsnxe(mut self, rsnxe: Option<&[u8]>) -> Self {
        self.ap_rsnxe = Some(rsnxe.map(<[u8]>::to_vec));
        self
    }

    /// PTK and GTK installed.
    pub fn is_complete(&self) -> bool {
        self.complete
    }

    /// Between message 1 and message 4 of a 4-way handshake.
    pub fn in_progress(&self) -> bool {
        self.in_progress
    }

    fn version(&self) -> u16 {
        match self.network.akm {
            Akm::Sae => 0,
            Akm::PskSha256 => 3,
            Akm::Psk if self.network.pairwise == Cipher::Ccmp => 2,
            Akm::Psk => 1,
        }
    }

    fn accepts_version(&self, version: u16, pairwise: bool) -> bool {
        let expected = self.version();
        version == expected
            || (expected == 2 && version == 3)
            || (expected == 2 && version == 1 && !pairwise && self.network.group == Cipher::Tkip)
    }

    fn derive_ptk(&self, anonce: &[u8; 32]) -> Ptk {
        let (a1, a2) = if self.own < self.ap { (&self.own, &self.ap) } else { (&self.ap, &self.own) };
        let (n1, n2) = if self.snonce < *anonce { (&self.snonce, anonce) } else { (anonce, &self.snonce) };
        let len = 32 + self.network.pairwise.key_len();
        let mut buf = [0u8; 64];
        let label = b"Pairwise key expansion";
        let data: [&[u8]; 4] = [a1, a2, n1, n2];
        match self.network.akm {
            Akm::Psk => prf_sha1(&self.pmk, label, &data, &mut buf[..len]),
            Akm::PskSha256 | Akm::Sae => kdf_sha256(&self.pmk, label, &data, &mut buf[..len]),
        }
        let mut ptk = Ptk { kck: [0; 16], kek: [0; 16], tk: [0; 32] };
        ptk.kck.copy_from_slice(&buf[..16]);
        ptk.kek.copy_from_slice(&buf[16..32]);
        ptk.tk[..len - 32].copy_from_slice(&buf[32..len]);
        ct::zeroize(&mut buf);
        ptk
    }

    /// `info` includes the descriptor version.
    fn build(
        &self,
        info: u16,
        key_len: u16,
        replay: &[u8; 8],
        nonce: &[u8; 32],
        data: &[u8],
        kck: &[u8; 16],
    ) -> Vec<u8> {
        let mut pdu = vec![0u8; DATA + data.len()];
        pdu[0] = 1;
        pdu[1] = 3;
        pdu[2..4].copy_from_slice(&((DATA - 4 + data.len()) as u16).to_be_bytes());
        pdu[4] = if self.network.proto == Proto::Rsn { DESC_RSN } else { DESC_WPA };
        pdu[KEY_INFO..KEY_INFO + 2].copy_from_slice(&info.to_be_bytes());
        pdu[KEY_LEN..KEY_LEN + 2].copy_from_slice(&key_len.to_be_bytes());
        pdu[REPLAY..REPLAY + 8].copy_from_slice(replay);
        pdu[NONCE..NONCE + 32].copy_from_slice(nonce);
        pdu[DATA_LEN..DATA_LEN + 2].copy_from_slice(&(data.len() as u16).to_be_bytes());
        pdu[DATA..].copy_from_slice(data);
        let m = mic(info & 7, kck, &pdu);
        pdu[MIC..MIC + 16].copy_from_slice(&m);
        pdu
    }

    fn reply_key_len(&self, frame: &Frame) -> u16 {
        if self.network.proto == Proto::Rsn { 0 } else { frame.key_len }
    }

    fn decrypt(&self, version: u16, frame: &Frame) -> Result<Vec<u8>, Error> {
        let kek = &self.ptk.as_ref().ok_or(Error::Unexpected)?.kek;
        if version == 1 {
            let mut key = [0u8; 32];
            key[..16].copy_from_slice(frame.iv());
            key[16..].copy_from_slice(kek);
            let mut rc4 = Rc4::new(&key);
            ct::zeroize(&mut key);
            rc4.skip(256);
            let mut data = frame.data.to_vec();
            rc4.apply(&mut data);
            Ok(data)
        } else {
            aes::unwrap(&Aes::new_128(kek), frame.data).map_err(|_| Error::Invalid)
        }
    }

    /// `eapol` is the 802.1X PDU (version, type, length, body) as received from the AP. On
    /// error, nothing is to be done and the state is as it was, apart from a new PTK candidate
    /// after a message 1.
    pub fn receive(&mut self, eapol: &[u8], rng: &mut dyn FnMut(&mut [u8])) -> Result<Vec<Action>, Error> {
        let frame = Frame::parse(eapol, self.network.proto)?;
        let version = frame.info & 7;
        let pairwise = frame.info & KI_PAIRWISE != 0;
        if !self.accepts_version(version, pairwise) {
            return Err(Error::Invalid);
        }
        if self.replay.is_some_and(|r| frame.replay <= r) {
            return Err(Error::Replay);
        }
        if frame.info & KI_ACK == 0 || frame.info & KI_REQUEST != 0 || (pairwise && frame.info & KI_INDEX != 0) {
            return Err(Error::Invalid);
        }
        match (pairwise, frame.info & KI_MIC != 0) {
            (true, false) => Ok(self.message_1(&frame, version, rng)),
            (true, true) => self.message_3(&frame, version),
            (false, true) => self.group_message_1(&frame, version),
            (false, false) => Err(Error::Invalid),
        }
    }

    fn message_1(&mut self, frame: &Frame, version: u16, rng: &mut dyn FnMut(&mut [u8])) -> Vec<Action> {
        if self.renew_snonce {
            rng(&mut self.snonce);
            self.renew_snonce = false;
        }
        let tptk = self.derive_ptk(&frame.nonce);
        let mut data = self.own_ie.clone();
        if self.network.proto == Proto::Rsn
            && let Some(rsnxe) = self.network.rsnxe()
        {
            data.extend_from_slice(&rsnxe);
        }
        let info = version | KI_PAIRWISE | KI_MIC;
        let msg2 = self.build(info, self.reply_key_len(frame), &frame.replay, &self.snonce, &data, &tptk.kck);
        self.anonce = Some(frame.nonce);
        self.tptk = Some(tptk);
        self.in_progress = true;
        vec![Action::Send(msg2)]
    }

    fn message_3(&mut self, frame: &Frame, version: u16) -> Result<Vec<Action>, Error> {
        if self.anonce != Some(frame.nonce) {
            return Err(Error::Unexpected);
        }
        let with_tptk = self.tptk.as_ref().is_some_and(|p| verify_mic(version, &p.kck, frame.pdu));
        if with_tptk {
            self.ptk = self.tptk.take();
            self.pairwise_installed = false;
        } else if !self.ptk.as_ref().is_some_and(|p| verify_mic(version, &p.kck, frame.pdu)) {
            return Err(Error::Mic);
        }
        self.replay = Some(frame.replay);

        let rsn = self.network.proto == Proto::Rsn;
        if rsn && frame.info & KI_ENCRYPTED == 0 {
            return Err(Error::Invalid);
        }
        let data = if rsn { self.decrypt(version, frame)? } else { frame.data.to_vec() };
        let kd = parse_key_data(&data)?;
        let ie = if rsn { kd.rsne } else { kd.wpa_ie };
        if ie.is_none() || !self.ap_ie.is_empty() && ie != Some(&self.ap_ie[..]) {
            return Err(Error::Mismatch);
        }
        if rsn
            && let Some(expected) = &self.ap_rsnxe
            && expected.as_deref() != kd.rsnxe
        {
            return Err(Error::Mismatch);
        }
        let cipher = self.network.pairwise;
        if frame.key_len as usize != cipher.key_len() {
            return Err(Error::Invalid);
        }
        let group = if rsn { Some(self.parse_gtk(kd.gtk.ok_or(Error::Invalid)?, frame.rsc())?) } else { None };
        let igtk = match (rsn && self.network.mgmt_group.is_some(), kd.igtk) {
            (true, Some(igtk)) => Some(parse_igtk(igtk)?),
            _ => None,
        };

        let ptk = self.ptk.as_ref().unwrap();
        let info = version | (frame.info & KI_SECURE) | KI_PAIRWISE | KI_MIC;
        let msg4 = self.build(info, self.reply_key_len(frame), &frame.replay, &[0; 32], &[], &ptk.kck);
        let mut actions = vec![Action::Send(msg4)];
        if frame.info & KI_INSTALL != 0 && !self.pairwise_installed {
            actions.push(Action::InstallPairwise { cipher, key: ptk.tk[..cipher.key_len()].to_vec() });
            self.pairwise_installed = true;
        }
        self.in_progress = false;
        self.renew_snonce = true;
        if let Some(group) = group {
            self.install_group(group, igtk, &mut actions);
        }
        Ok(actions)
    }

    fn parse_gtk(&self, kde: &[u8], rsc: [u8; 8]) -> Result<Action, Error> {
        let cipher = self.network.group;
        if kde.len() != 2 + cipher.key_len() {
            return Err(Error::Invalid);
        }
        Ok(Action::InstallGroup { cipher, index: kde[0] & 3, key: kde[2..].to_vec(), rsc, tx: kde[0] & 4 != 0 })
    }

    fn install_group(&mut self, group: Action, igtk: Option<Action>, actions: &mut Vec<Action>) {
        if let Action::InstallGroup { key, .. } = &group
            && *key != self.gtk
        {
            self.gtk.clone_from(key);
            actions.push(group);
        }
        if let Some(Action::InstallIgtk { key, .. }) = &igtk
            && self.igtk != Some(*key)
        {
            self.igtk = Some(*key);
            actions.push(igtk.unwrap());
        }
        if !self.complete {
            self.complete = true;
            actions.push(Action::Complete);
        }
    }

    fn group_message_1(&mut self, frame: &Frame, version: u16) -> Result<Vec<Action>, Error> {
        if !self.ptk.as_ref().is_some_and(|p| verify_mic(version, &p.kck, frame.pdu)) {
            return Err(if self.ptk.is_some() { Error::Mic } else { Error::Unexpected });
        }
        self.replay = Some(frame.replay);
        if frame.info & KI_SECURE == 0 {
            return Err(Error::Invalid);
        }
        let (group, igtk) = if self.network.proto == Proto::Rsn {
            if frame.info & KI_ENCRYPTED == 0 {
                return Err(Error::Invalid);
            }
            let data = self.decrypt(version, frame)?;
            let kd = parse_key_data(&data)?;
            let group = self.parse_gtk(kd.gtk.ok_or(Error::Invalid)?, frame.rsc())?;
            let igtk = match (self.network.mgmt_group.is_some(), kd.igtk) {
                (true, Some(igtk)) => Some(parse_igtk(igtk)?),
                _ => None,
            };
            (group, igtk)
        } else {
            let cipher = self.network.group;
            if frame.key_len as usize != cipher.key_len() {
                return Err(Error::Invalid);
            }
            let data = self.decrypt(version, frame)?;
            let key = data.get(..cipher.key_len()).ok_or(Error::Invalid)?.to_vec();
            let index = ((frame.info & KI_INDEX) >> 4) as u8;
            let tx = frame.info & KI_INSTALL != 0;
            (Action::InstallGroup { cipher, index, key, rsc: frame.rsc(), tx }, None)
        };
        let kck = &self.ptk.as_ref().unwrap().kck;
        let info = version | (frame.info & KI_INDEX) | KI_MIC | KI_SECURE;
        let reply = self.build(info, self.reply_key_len(frame), &frame.replay, &[0; 32], &[], kck);
        let mut actions = vec![Action::Send(reply)];
        self.install_group(group, igtk, &mut actions);
        Ok(actions)
    }

    /// After a TKIP Michael MIC failure: the EAPOL-Key request (802.1X PDU) to send. `None`
    /// before there is a PTK.
    pub fn michael_mic_failure(&mut self, unicast: bool) -> Option<Vec<u8>> {
        let kck = &self.ptk.as_ref()?.kck;
        let mut info = self.version() | KI_REQUEST | KI_ERROR | KI_MIC | KI_SECURE;
        if unicast {
            info |= KI_PAIRWISE;
        }
        let replay = self.request_counter.to_be_bytes();
        let pdu = self.build(info, 0, &replay, &[0; 32], &[], kck);
        self.request_counter += 1;
        Some(pdu)
    }
}

fn parse_igtk(kde: &[u8]) -> Result<Action, Error> {
    if kde.len() != 2 + 6 + 16 {
        return Err(Error::Invalid);
    }
    Ok(Action::InstallIgtk {
        index: u16::from_le_bytes([kde[0], kde[1]]),
        ipn: kde[2..8].try_into().unwrap(),
        key: kde[8..].try_into().unwrap(),
    })
}

impl Drop for Handshake {
    fn drop(&mut self) {
        ct::zeroize(&mut self.pmk);
        ct::zeroize(&mut self.gtk);
    }
}
