/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::vec;
use std::vec::Vec;

use devkit_crypto::aes::{self, Aes};
use devkit_crypto::hash::{Md5, Sha1};
use devkit_crypto::mac::{Cmac, Hmac};
use devkit_crypto::rc4::Rc4;

use super::prf::{kdf_sha256, prf_sha1};
use super::sae::testing;
use super::*;

fn h(s: &str) -> Vec<u8> {
    let s: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    s.chunks(2).map(|c| u8::from_str_radix(core::str::from_utf8(c).unwrap(), 16).unwrap()).collect()
}

fn rng(seed: u64) -> impl FnMut(&mut [u8]) {
    let mut state = seed | 1;
    move |out: &mut [u8]| {
        for b in out {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *b = state as u8;
        }
    }
}

const AA: [u8; 6] = [2, 0, 0, 0, 0, 1];
const SPA: [u8; 6] = [2, 0, 0, 0, 0, 2];

#[test]
fn psk_vectors() {
    assert_eq!(
        psk(b"password", b"IEEE").unwrap().to_vec(),
        h("f42c6fc52df0ebef9ebb4b90b38a5f902e83fe1b135a70e23aed762e9710a12e")
    );
    assert_eq!(
        psk(b"ThisIsAPassword", b"ThisIsASSID").unwrap().to_vec(),
        h("0dc0d6eb90555ed6419756b9a15ec3e3209b63df707dd508d14581f8982721af")
    );
    let hex = b"0dc0d6eb90555ed6419756b9a15ec3e3209b63df707dd508d14581f8982721af";
    assert_eq!(psk(hex, b"x").unwrap().to_vec(), h(core::str::from_utf8(hex).unwrap()));
    assert_eq!(psk(b"short", b"IEEE"), Err(Error::Invalid));
    assert_eq!(psk(&[b'g'; 64], b"IEEE"), Err(Error::Invalid));
}

#[test]
fn prf_vectors() {
    let mut out = [0u8; 64];
    prf_sha1(&[0x0b; 20], b"prefix", &[b"Hi ", b"There"], &mut out);
    assert_eq!(
        out.to_vec(),
        h("bcd4c650b30b9684951829e0d75f9d54b862175ed9f00606e17d8da35402ffee\
           75df78c3d31e0f889f012120c0862beb67753e7439ae242edb8373698356cf5a")
    );
    let mut out = [0u8; 32];
    prf_sha1(b"Jefe", b"prefix-2", &[b"what do ya want for nothing?"], &mut out);
    assert_eq!(out.to_vec(), h("47c4908e30c947521ad20be9053450ecbea23d3aa604b77326d8b3825ff7475c"));
}

#[test]
fn select_networks() {
    let wpa2 = h("30140100000fac040100000fac040100000fac020000");
    let n = select(Some(&wpa2), None, None).unwrap();
    assert_eq!(
        n,
        Network {
            proto: Proto::Rsn,
            akm: Akm::Psk,
            pairwise: Cipher::Ccmp,
            group: Cipher::Ccmp,
            mgmt_group: None,
            pmf_required: false,
            h2e: false
        }
    );
    assert_eq!(n.ie(), wpa2);
    assert_eq!(n.rsnxe(), None);

    let transition = h("30180100000fac040100000fac040200000fac02000fac088000");
    let rsnxe = h("f40120");
    let n = select(Some(&transition), None, Some(&rsnxe)).unwrap();
    assert_eq!((n.akm, n.mgmt_group, n.pmf_required, n.h2e), (Akm::Sae, Some(MgmtCipher::BipCmac128), false, true));
    assert_eq!(n.ie(), h("30140100000fac040100000fac040100000fac088000"));
    assert_eq!(n.rsnxe(), Some(rsnxe.clone()));
    let n = select(Some(&transition), None, None).unwrap();
    assert!(!n.h2e);

    let sae_only = h("30140100000fac040100000fac040100000fac08c000");
    let n = select(Some(&sae_only), None, None).unwrap();
    assert!(n.pmf_required);
    assert_eq!(n.ie(), sae_only);

    let sae_no_pmf = h("30140100000fac040100000fac040100000fac080000");
    assert_eq!(select(Some(&sae_no_pmf), None, None), Err(Error::Unsupported));

    let sha256 = h("301a0100000fac040100000fac040100000fac0680000000000fac06");
    let n = select(Some(&sha256), None, None).unwrap();
    assert_eq!((n.akm, n.mgmt_group), (Akm::PskSha256, Some(MgmtCipher::BipCmac128)));

    let bip_gmac = h("301a0100000fac040100000fac040100000fac06c0000000000fac0b");
    assert_eq!(select(Some(&bip_gmac), None, None), Err(Error::Unsupported));

    let mixed = h("30180100000fac020200000fac02000fac040100000fac020000");
    let n = select(Some(&mixed), None, None).unwrap();
    assert_eq!((n.pairwise, n.group), (Cipher::Ccmp, Cipher::Tkip));

    let wpa1 = h("dd160050f20101000050f20201000050f20201000050f202");
    let n = select(None, Some(&wpa1), None).unwrap();
    assert_eq!((n.proto, n.akm, n.pairwise, n.group), (Proto::Wpa, Akm::Psk, Cipher::Tkip, Cipher::Tkip));
    assert_eq!(n.ie(), wpa1);

    let enterprise = h("30140100000fac040100000fac040100000fac010000");
    assert_eq!(select(Some(&enterprise), None, None), Err(Error::Unsupported));
    assert_eq!(select(Some(&enterprise), Some(&wpa1), None).unwrap().proto, Proto::Wpa);
    assert_eq!(select(Some(&h("3002")), None, None), Err(Error::Invalid));
    assert_eq!(select(None, None, None), Err(Error::Unsupported));
}

struct Ptk {
    kck: [u8; 16],
    kek: [u8; 16],
    tk: Vec<u8>,
}

/// A small authenticator, written apart from the supplicant's code.
struct Ap {
    network: Network,
    pmk: [u8; 32],
    ie: Vec<u8>,
    anonce: [u8; 32],
    replay: u64,
    ptk: Option<Ptk>,
    gtk: Vec<u8>,
    igtk: [u8; 16],
}

impl Ap {
    fn new(network: Network, pmk: [u8; 32], ie: Vec<u8>) -> Self {
        let gtk = (0..network.group.key_len() as u8).map(|i| 0x40 + i).collect();
        Self { network, pmk, ie, anonce: [0x11; 32], replay: 0, ptk: None, gtk, igtk: [0x77; 16] }
    }

    fn version(&self) -> u16 {
        match (self.network.akm, self.network.pairwise) {
            (Akm::Sae, _) => 0,
            (Akm::PskSha256, _) => 3,
            (Akm::Psk, Cipher::Ccmp) => 2,
            (Akm::Psk, Cipher::Tkip) => 1,
        }
    }

    fn mic(&self, pdu: &[u8], kck: &[u8; 16]) -> [u8; 16] {
        match self.version() {
            1 => Hmac::<Md5>::mac(kck, pdu),
            2 => Hmac::<Sha1>::mac(kck, pdu)[..16].try_into().unwrap(),
            _ => Cmac::mac(&Aes::new_128(kck), pdu),
        }
    }

    fn frame(
        &mut self,
        info: u16,
        key_len: u16,
        nonce: &[u8; 32],
        iv: &[u8; 16],
        rsc: &[u8; 8],
        data: &[u8],
    ) -> Vec<u8> {
        self.replay += 1;
        let mut pdu = vec![0u8; 99 + data.len()];
        pdu[0] = 2;
        pdu[1] = 3;
        pdu[2..4].copy_from_slice(&((95 + data.len()) as u16).to_be_bytes());
        pdu[4] = if self.network.proto == Proto::Rsn { 2 } else { 254 };
        pdu[5..7].copy_from_slice(&(info | self.version()).to_be_bytes());
        pdu[7..9].copy_from_slice(&key_len.to_be_bytes());
        pdu[9..17].copy_from_slice(&self.replay.to_be_bytes());
        pdu[17..49].copy_from_slice(nonce);
        pdu[49..65].copy_from_slice(iv);
        pdu[65..73].copy_from_slice(rsc);
        pdu[97..99].copy_from_slice(&(data.len() as u16).to_be_bytes());
        pdu[99..].copy_from_slice(data);
        if let Some(ptk) = &self.ptk
            && info & (1 << 8) != 0
        {
            let mic = self.mic(&pdu, &ptk.kck);
            pdu[81..97].copy_from_slice(&mic);
        }
        pdu
    }

    fn encrypt(&self, plain: &[u8], iv: &[u8; 16]) -> Vec<u8> {
        let kek = &self.ptk.as_ref().unwrap().kek;
        if self.version() == 1 {
            let mut key = iv.to_vec();
            key.extend_from_slice(kek);
            let mut rc4 = Rc4::new(&key);
            rc4.skip(256);
            let mut data = plain.to_vec();
            rc4.apply(&mut data);
            data
        } else {
            let mut data = plain.to_vec();
            if data.len() % 8 != 0 || data.len() < 16 {
                data.push(0xdd);
                while data.len() % 8 != 0 || data.len() < 16 {
                    data.push(0);
                }
            }
            aes::wrap(&Aes::new_128(kek), &data).unwrap()
        }
    }

    fn msg1(&mut self) -> Vec<u8> {
        self.anonce[0] = self.anonce[0].wrapping_add(1);
        let anonce = self.anonce;
        let key_len = self.network.pairwise.key_len() as u16;
        self.frame((1 << 3) | (1 << 7), key_len, &anonce, &[0; 16], &[0; 8], &[])
    }

    fn take_msg2(&mut self, pdu: &[u8], own_ie: &[u8]) {
        let snonce: [u8; 32] = pdu[17..49].try_into().unwrap();
        let (a1, a2) = if AA < SPA { (AA, SPA) } else { (SPA, AA) };
        let (n1, n2) = if self.anonce < snonce { (self.anonce, snonce) } else { (snonce, self.anonce) };
        let len = 32 + self.network.pairwise.key_len();
        let mut buf = vec![0u8; len];
        let data: [&[u8]; 4] = [&a1, &a2, &n1, &n2];
        match self.network.akm {
            Akm::Psk => prf_sha1(&self.pmk, b"Pairwise key expansion", &data, &mut buf),
            _ => kdf_sha256(&self.pmk, b"Pairwise key expansion", &data, &mut buf),
        }
        let ptk =
            Ptk { kck: buf[..16].try_into().unwrap(), kek: buf[16..32].try_into().unwrap(), tk: buf[32..].to_vec() };
        let mut zeroed = pdu.to_vec();
        zeroed[81..97].fill(0);
        assert_eq!(self.mic(&zeroed, &ptk.kck), pdu[81..97]);
        assert_eq!(u16::from_be_bytes([pdu[5], pdu[6]]), (1 << 3) | (1 << 8) | self.version());
        assert_eq!(pdu[9..17], self.replay.to_be_bytes());
        let data_len = u16::from_be_bytes([pdu[97], pdu[98]]) as usize;
        assert!(pdu[99..99 + data_len].starts_with(own_ie));
        self.ptk = Some(ptk);
    }

    fn gtk_kde(&self, index: u8) -> Vec<u8> {
        let mut kde = vec![0xdd, (6 + self.gtk.len()) as u8, 0x00, 0x0f, 0xac, 1, index, 0];
        kde.extend_from_slice(&self.gtk);
        kde
    }

    fn igtk_kde(&self) -> Vec<u8> {
        let mut kde = vec![0xdd, 28, 0x00, 0x0f, 0xac, 9, 4, 0, 1, 0, 0, 0, 0, 0];
        kde.extend_from_slice(&self.igtk);
        kde
    }

    fn msg3(&mut self) -> Vec<u8> {
        let anonce = self.anonce;
        let key_len = self.network.pairwise.key_len() as u16;
        let rsc = [5, 0, 0, 0, 0, 0, 0, 0];
        let base = (1 << 3) | (1 << 6) | (1 << 7) | (1 << 8);
        if self.network.proto == Proto::Wpa {
            let ie = self.ie.clone();
            return self.frame(base, key_len, &anonce, &[0; 16], &rsc, &ie);
        }
        let mut plain = self.ie.clone();
        plain.extend_from_slice(&self.gtk_kde(1));
        if self.network.mgmt_group.is_some() {
            plain.extend_from_slice(&self.igtk_kde());
        }
        let iv = [0x33; 16];
        let data = self.encrypt(&plain, &iv);
        self.frame(base | (1 << 9) | (1 << 12), key_len, &anonce, &iv, &rsc, &data)
    }

    fn check_reply(&self, pdu: &[u8], info: u16) {
        let kck = &self.ptk.as_ref().unwrap().kck;
        let mut zeroed = pdu.to_vec();
        zeroed[81..97].fill(0);
        assert_eq!(self.mic(&zeroed, kck), pdu[81..97]);
        assert_eq!(u16::from_be_bytes([pdu[5], pdu[6]]), info | (1 << 8) | self.version());
        assert_eq!(pdu[9..17], self.replay.to_be_bytes());
    }

    fn group1(&mut self, index: u8) -> Vec<u8> {
        let iv = [0x44; 16];
        let rsc = [9, 0, 0, 0, 0, 0, 0, 0];
        if self.network.proto == Proto::Wpa {
            let data = self.encrypt(&self.gtk.clone(), &iv);
            let key_len = self.gtk.len() as u16;
            let info = ((index as u16) << 4) | (1 << 7) | (1 << 8) | (1 << 9);
            return self.frame(info, key_len, &[0; 32], &iv, &rsc, &data);
        }
        let mut plain = self.gtk_kde(index);
        if self.network.mgmt_group.is_some() {
            plain.extend_from_slice(&self.igtk_kde());
        }
        let data = self.encrypt(&plain, &iv);
        self.frame((1 << 7) | (1 << 8) | (1 << 9) | (1 << 12), 0, &[0; 32], &iv, &rsc, &data)
    }
}

fn run_handshake(network: Network, pmk: [u8; 32]) -> (Ap, Handshake) {
    let own_ie = network.ie();
    let ap_ie = match network.proto {
        Proto::Rsn => h("30140100000fac040100000fac040100000fac020000"),
        Proto::Wpa => h("dd160050f20101000050f20201000050f20201000050f202"),
    };
    let mut ap = Ap::new(network, pmk, ap_ie.clone());
    let mut sta = Handshake::new(network, &pmk, SPA, AA, &own_ie, &ap_ie);
    let mut rng = rng(7);

    let actions = sta.receive(&ap.msg1(), &mut rng).unwrap();
    assert!(sta.in_progress());
    let [Action::Send(msg2)] = &actions[..] else { panic!("{actions:?}") };
    ap.take_msg2(msg2, &own_ie);

    let actions = sta.receive(&ap.msg3(), &mut rng).unwrap();
    assert!(!sta.in_progress());
    let Action::Send(msg4) = &actions[0] else { panic!("{actions:?}") };
    let secure = if network.proto == Proto::Rsn { 1 << 9 } else { 0 };
    ap.check_reply(msg4, (1 << 3) | secure);
    let tk = ap.ptk.as_ref().unwrap().tk.clone();
    assert_eq!(actions[1], Action::InstallPairwise { cipher: network.pairwise, key: tk });

    if network.proto == Proto::Rsn {
        let mut want = vec![Action::InstallGroup {
            cipher: network.group,
            index: 1,
            key: ap.gtk.clone(),
            rsc: [5, 0, 0, 0, 0, 0, 0, 0],
            tx: false,
        }];
        if network.mgmt_group.is_some() {
            want.push(Action::InstallIgtk { index: 4, key: ap.igtk, ipn: [1, 0, 0, 0, 0, 0] });
        }
        want.push(Action::Complete);
        assert_eq!(actions[2..], want);
    } else {
        assert_eq!(actions.len(), 2);
        assert!(!sta.is_complete());
        let actions = sta.receive(&ap.group1(1), &mut rng).unwrap();
        let Action::Send(reply) = &actions[0] else { panic!("{actions:?}") };
        ap.check_reply(reply, (1 << 4) | (1 << 9));
        let group = Action::InstallGroup {
            cipher: network.group,
            index: 1,
            key: ap.gtk.clone(),
            rsc: [9, 0, 0, 0, 0, 0, 0, 0],
            tx: false,
        };
        assert_eq!(actions[1..], [group, Action::Complete]);
    }
    assert!(sta.is_complete());
    (ap, sta)
}

fn network(proto: Proto, akm: Akm, pairwise: Cipher, group: Cipher, pmf: bool) -> Network {
    Network {
        proto,
        akm,
        pairwise,
        group,
        mgmt_group: pmf.then_some(MgmtCipher::BipCmac128),
        pmf_required: false,
        h2e: false,
    }
}

fn rekey_group(ap: &mut Ap, sta: &mut Handshake) {
    let mut rng = rng(9);
    for b in ap.gtk.iter_mut() {
        *b ^= 0xff;
    }
    ap.igtk = [0x78; 16];
    let actions = sta.receive(&ap.group1(2), &mut rng).unwrap();
    let Action::Send(reply) = &actions[0] else { panic!("{actions:?}") };
    let index = if ap.network.proto == Proto::Wpa { 2 << 4 } else { 0 };
    ap.check_reply(reply, index | (1 << 9));
    let Action::InstallGroup { index, key, .. } = &actions[1] else { panic!("{actions:?}") };
    assert_eq!((*index, key), (2, &ap.gtk));
    assert_eq!(actions.len(), if ap.network.mgmt_group.is_some() { 3 } else { 2 });

    let actions = sta.receive(&ap.group1(2), &mut rng).unwrap();
    assert_eq!(actions.len(), 1);
}

#[test]
fn handshake_wpa_tkip() {
    let pmk = psk(b"password", b"IEEE").unwrap();
    let (mut ap, mut sta) = run_handshake(network(Proto::Wpa, Akm::Psk, Cipher::Tkip, Cipher::Tkip, false), pmk);
    assert_eq!(ap.ptk.as_ref().unwrap().tk.len(), 32);
    rekey_group(&mut ap, &mut sta);
}

#[test]
fn handshake_wpa_ccmp() {
    let pmk = psk(b"password", b"IEEE").unwrap();
    let (mut ap, mut sta) = run_handshake(network(Proto::Wpa, Akm::Psk, Cipher::Ccmp, Cipher::Tkip, false), pmk);
    rekey_group(&mut ap, &mut sta);
}

#[test]
fn handshake_rsn_tkip() {
    let pmk = psk(b"password", b"IEEE").unwrap();
    let (mut ap, mut sta) = run_handshake(network(Proto::Rsn, Akm::Psk, Cipher::Tkip, Cipher::Tkip, false), pmk);
    rekey_group(&mut ap, &mut sta);
}

#[test]
fn handshake_rsn_ccmp() {
    let pmk = psk(b"password", b"IEEE").unwrap();
    let (mut ap, mut sta) = run_handshake(network(Proto::Rsn, Akm::Psk, Cipher::Ccmp, Cipher::Ccmp, false), pmk);
    rekey_group(&mut ap, &mut sta);
}

#[test]
fn handshake_psk_sha256() {
    let pmk = psk(b"password", b"IEEE").unwrap();
    let (mut ap, mut sta) = run_handshake(network(Proto::Rsn, Akm::PskSha256, Cipher::Ccmp, Cipher::Ccmp, true), pmk);
    rekey_group(&mut ap, &mut sta);
}

#[test]
fn ptk_matches_reference() {
    let pmk = psk(b"password", b"IEEE").unwrap();
    for (akm, want) in
        [(Akm::Psk, "5b88694a8268c05bfe4c53de87b97d81"), (Akm::PskSha256, "0a5701c9830b73fbca77025e360984a0")]
    {
        let net = network(Proto::Rsn, akm, Cipher::Ccmp, Cipher::Ccmp, false);
        let ie = net.ie();
        let mut sta = Handshake::new(net, &pmk, SPA, AA, &ie, &ie);
        let mut ap = Ap::new(net, pmk, ie.clone());
        let mut constant = |out: &mut [u8]| out.fill(0x22);
        let msg1 = ap.msg1();
        ap.anonce = [0x11; 32];
        let mut msg1 = msg1;
        msg1[17..49].fill(0x11);
        let actions = sta.receive(&msg1, &mut constant).unwrap();
        let [Action::Send(msg2)] = &actions[..] else { panic!() };
        ap.take_msg2(msg2, &ie);
        assert_eq!(ap.ptk.as_ref().unwrap().tk, h(want));
        let actions = sta.receive(&ap.msg3(), &mut constant).unwrap();
        assert_eq!(actions[1], Action::InstallPairwise { cipher: Cipher::Ccmp, key: h(want) });
    }
}

#[test]
fn handshake_rejections() {
    let pmk = psk(b"password", b"IEEE").unwrap();
    let net = network(Proto::Rsn, Akm::Psk, Cipher::Ccmp, Cipher::Ccmp, false);
    let ie = net.ie();
    let mut ap = Ap::new(net, pmk, ie.clone());
    let mut sta = Handshake::new(net, &pmk, SPA, AA, &ie, &ie).with_ap_rsnxe(None);
    let mut rng = rng(3);

    let msg1 = ap.msg1();
    let actions = sta.receive(&msg1, &mut rng).unwrap();
    let [Action::Send(msg2)] = &actions[..] else { panic!() };
    ap.take_msg2(msg2, &ie);

    let mut bad = ap.msg3();
    bad[81] ^= 1;
    assert_eq!(sta.receive(&bad, &mut rng), Err(Error::Mic));
    assert!(sta.in_progress());

    let mut wrong_ie = ap.ie.clone();
    wrong_ie[13] = 2;
    let good_ie = core::mem::replace(&mut ap.ie, wrong_ie);
    assert_eq!(sta.receive(&ap.msg3(), &mut rng), Err(Error::Mismatch));
    ap.ie = good_ie.clone();

    ap.ie.extend_from_slice(&h("f40120"));
    assert_eq!(sta.receive(&ap.msg3(), &mut rng), Err(Error::Mismatch));
    ap.ie = good_ie;

    let msg3 = ap.msg3();
    let actions = sta.receive(&msg3, &mut rng).unwrap();
    assert_eq!(actions.len(), 4);
    assert_eq!(sta.receive(&msg3, &mut rng), Err(Error::Replay));
    assert_eq!(sta.receive(&msg1, &mut rng), Err(Error::Replay));

    let actions = sta.receive(&ap.msg3(), &mut rng).unwrap();
    let [Action::Send(msg4)] = &actions[..] else { panic!("{actions:?}") };
    ap.check_reply(msg4, (1 << 3) | (1 << 9));

    let mut short = ap.msg3();
    short.truncate(98);
    assert_eq!(sta.receive(&short, &mut rng), Err(Error::Invalid));

    let request = sta.michael_mic_failure(true).unwrap();
    let mut zeroed = request.clone();
    zeroed[81..97].fill(0);
    assert_eq!(ap.mic(&zeroed, &ap.ptk.as_ref().unwrap().kck), request[81..97]);
    assert_eq!(u16::from_be_bytes([request[5], request[6]]), 0x0f0a);
    assert_eq!(sta.michael_mic_failure(false).unwrap()[9..17], 1u64.to_be_bytes());
}

#[test]
fn ptk_rekey() {
    let pmk = psk(b"password", b"IEEE").unwrap();
    let net = network(Proto::Rsn, Akm::Psk, Cipher::Ccmp, Cipher::Ccmp, false);
    let (mut ap, mut sta) = run_handshake(net, pmk);
    let first_tk = ap.ptk.as_ref().unwrap().tk.clone();
    let mut rng = rng(5);
    let actions = sta.receive(&ap.msg1(), &mut rng).unwrap();
    let [Action::Send(msg2)] = &actions[..] else { panic!() };
    ap.take_msg2(msg2, &net.ie());
    let actions = sta.receive(&ap.msg3(), &mut rng).unwrap();
    let Action::InstallPairwise { key, .. } = &actions[1] else { panic!("{actions:?}") };
    assert_ne!(*key, first_tk);
    assert_eq!(actions.len(), 2);
}

#[test]
fn no_handshake_without_msg1() {
    let pmk = [1u8; 32];
    let net = network(Proto::Rsn, Akm::Psk, Cipher::Ccmp, Cipher::Ccmp, false);
    let ie = net.ie();
    let mut ap = Ap::new(net, pmk, ie.clone());
    let mut sta = Handshake::new(net, &pmk, SPA, AA, &ie, &ie);
    let mut rng = rng(1);
    ap.ptk = Some(Ptk { kck: [0; 16], kek: [0; 16], tk: vec![] });
    assert_eq!(sta.receive(&ap.group1(1), &mut rng), Err(Error::Unexpected));
    assert_eq!(sta.michael_mic_failure(true), None);
}

const ADDR1: [u8; 6] = [0x4d, 0x3f, 0x2f, 0xff, 0xe3, 0x87];
const ADDR2: [u8; 6] = [0xa5, 0xd8, 0xaa, 0x95, 0x8e, 0x3c];

#[test]
fn sae_ieee_vector() {
    let rand = h("992465fd3daa3c60aa6565b7f62a2a7f2e12dd12f198faf4fbed89d7ff1ace94");
    let mask = h("9507a90f777a044d6a0830b91ea3d5dd70bece44e1acffb86983b5e1bf9fb322");
    let mut sae =
        testing::with_secrets(b"mekmitasdigoat", ADDR1, ADDR2, &rand.try_into().unwrap(), &mask.try_into().unwrap());
    let local_commit = h(
        "13002e2c0f0db52440ad146d967114ce005ce1eab0aa2c2e5c2871b774f6c2575c65d5ad9e00829707aa36ba8b8597\
                          38fc961d08243505f47c035376d7ac4bc8d7b95083bf43827d0fc31ed778dd3671fd21a46d1091d64b6f9a1e127262\
                          1325dbe1",
    );
    assert_eq!(sae.commit(None), local_commit);
    let peer_commit =
        h("1300591b96f3397fb9451008 48e7b550543b6720d88337ee93fc49fd6df7e08b5223e71b9bb048d3873f20556953a96c\
                         91536fd8ee6ca9b4a68a148b056a909be03e83ae208f60f8ef5537858074db06687032399862999b511e0a1552a5fe\
                         a317c2");
    assert_eq!(sae.receive_commit(0, &peer_commit), Ok(SaeCommit::Accepted));
    assert_eq!(testing::kck(&sae).to_vec(), h("1e733f6d9bd532562873043388 31b09a39406d121017073a5c30db36f36cb81a"));
    let (pmk, pmkid) = testing::pmk(&sae);
    assert_eq!(pmk.to_vec(), h("4e4dfab1a2dd8ac1a91790f953faaa452ae5c6873ab75b63605ba663f8a7fe59"));
    assert_eq!(pmkid.to_vec(), h("8747a600eea3f9f22475df58ca1e5498"));
}

#[test]
fn sae_h2e_pwe_vector() {
    let mut password = b"mekmitasdigoat".to_vec();
    password.extend_from_slice(b"psk4internet");
    let pwe = testing::h2e_pwe(
        b"byteme",
        &password,
        [0x00, 0x09, 0x5b, 0x66, 0xec, 0x1e],
        [0x00, 0x0b, 0x6b, 0xd9, 0x02, 0x46],
    );
    assert_eq!(
        pwe.to_vec(),
        h("c93049b9e64000f848201649e999f2b5c22dea69b5632c9df4d633b8aa1f6c1e\
           73634e94b53d82e7383a8d258199d9dc1a5ee8269d060382ccbf33e614ff59a0")
    );
}

fn sae_exchange(h2e: bool, sta_password: &[u8]) -> Result<([u8; 32], [u8; 16]), Error> {
    let mut rng = rng(11);
    let mut sta = Sae::new(sta_password, b"ssid", ADDR1, ADDR2, h2e, &mut rng).unwrap();
    let mut ap = Sae::new(b"correct horse", b"ssid", ADDR2, ADDR1, h2e, &mut rng).unwrap();
    let status = sta.status();
    assert_eq!(status, if h2e { 126 } else { 0 });
    assert_eq!(ap.receive_commit(status, &sta.commit(None))?, SaeCommit::Accepted);
    assert_eq!(sta.receive_commit(status, &ap.commit(None))?, SaeCommit::Accepted);
    let ap_keys = ap.receive_confirm(&sta.confirm())?;
    let sta_keys = sta.receive_confirm(&ap.confirm())?;
    assert_eq!(ap_keys, sta_keys);
    Ok(sta_keys)
}

#[test]
fn sae_between_peers() {
    let (pmk, _) = sae_exchange(false, b"correct horse").unwrap();
    let (pmk2, _) = sae_exchange(true, b"correct horse").unwrap();
    assert_ne!(pmk, pmk2);
    assert_eq!(sae_exchange(false, b"wrong horse"), Err(Error::Sae));
    assert_eq!(sae_exchange(true, b"wrong horse"), Err(Error::Sae));
}

#[test]
fn sae_commit_handling() {
    let mut rng = rng(13);
    for h2e in [false, true] {
        let mut sta = Sae::new(b"password", b"ssid", ADDR1, ADDR2, h2e, &mut rng).unwrap();
        let status = sta.status();
        let commit = sta.commit(None);
        assert_eq!(commit.len(), 98);
        assert_eq!(sta.receive_commit(status, &commit), Ok(SaeCommit::Discard));

        let token = [0x5a; 32];
        let request = if h2e {
            let mut r = vec![19, 0, 255, 33, 93];
            r.extend_from_slice(&token);
            r
        } else {
            let mut r = vec![19, 0];
            r.extend_from_slice(&token);
            r
        };
        assert_eq!(sta.receive_commit(76, &request), Ok(SaeCommit::Token(token.to_vec())));
        let with_token = sta.commit(Some(&token));
        if h2e {
            assert_eq!(with_token[..98], commit[..]);
            assert_eq!(with_token[98..101], [255, 33, 93]);
            assert_eq!(with_token[101..], token);
        } else {
            assert_eq!(with_token[2..34], token);
            assert_eq!(with_token[34..], commit[2..]);
        }

        let mut ap = Sae::new(b"password", b"ssid", ADDR2, ADDR1, h2e, &mut rng).unwrap();
        let peer = ap.commit(None);
        let mut zero = peer.clone();
        zero[2..34].fill(0);
        assert_eq!(sta.receive_commit(status, &zero), Err(Error::Sae));
        let mut order = peer.clone();
        order[2..34].copy_from_slice(&devkit_crypto::p256::ORDER);
        assert_eq!(sta.receive_commit(status, &order), Err(Error::Sae));
        let mut off_curve = peer.clone();
        off_curve[97] ^= 1;
        assert_eq!(sta.receive_commit(status, &off_curve), Err(Error::Sae));
        let mut group = peer.clone();
        group[0] = 20;
        assert_eq!(sta.receive_commit(status, &group), Err(Error::Sae));
        assert_eq!(sta.receive_commit(77, &peer), Err(Error::Sae));
        assert_eq!(sta.receive_commit(if h2e { 0 } else { 126 }, &peer), Err(Error::Sae));
        assert_eq!(sta.receive_confirm(&[0; 34]), Err(Error::Sae));
        assert_eq!(sta.receive_commit(status, &peer), Ok(SaeCommit::Accepted));
    }
}

#[test]
fn sae_then_handshake() {
    let (pmk, _) = sae_exchange(true, b"correct horse").unwrap();
    let net =
        Network { pmf_required: true, h2e: true, ..network(Proto::Rsn, Akm::Sae, Cipher::Ccmp, Cipher::Ccmp, true) };
    let (mut ap, mut sta) = run_handshake(net, pmk);
    rekey_group(&mut ap, &mut sta);
}

#[test]
fn ccmp_vector() {
    let tk: [u8; 16] = h("c97c1f67ce371185514a8a19f2bdd52f").try_into().unwrap();
    let pn: [u8; 6] = h("b5039776e70c").try_into().unwrap();
    let frame = h("08 48 c3 2c 0f d2 e1 28 a5 7c 50 30 f1 84 44 08 ab ae a5 b8 fc ba 80 33 \
                   f8 ba 1a 55 d0 2f 85 ae 96 7b b6 2f b6 cd a8 eb 7e 78 a0 50");
    let encrypted = ccmp::encrypt(&tk, &frame, 24, pn, 0);
    assert_eq!(
        encrypted,
        h("08 48 c3 2c 0f d2 e1 28 a5 7c 50 30 f1 84 44 08 ab ae a5 b8 fc ba 80 33 0c e7 00 20 76 97 03 b5 \
           f3 d0 a2 fe 9a 3d bf 23 42 a6 43 e4 32 46 e8 0c 3c 04 d0 19 78 45 ce 0b 16 f9 76 23")
    );
    assert_eq!(ccmp::pn(&encrypted, 24), Some(pn));
    let mut plain = frame.clone();
    plain[1] &= !0x40;
    assert_eq!(ccmp::decrypt(&tk, &encrypted, 24), Some(plain));
}

#[test]
fn ccmp_round_trips() {
    let tk = [0x42u8; 16];
    let pn = [0, 0, 0, 0, 1, 2];
    let mut qos = h("8801 0000 020000000001 020000000002 020000000003 1000 0500");
    qos.extend_from_slice(b"payload of a qos data frame");
    let mut wds = h("0803 0000 020000000001 020000000002 020000000003 1000 020000000004");
    wds.extend_from_slice(b"four addresses");
    let mut mgmt = h("d000 0000 020000000001 020000000002 020000000003 1000");
    mgmt.extend_from_slice(b"action");
    for (frame, header_len) in [(qos, 26), (wds, 30), (mgmt, 24)] {
        let encrypted = ccmp::encrypt(&tk, &frame, header_len, pn, 1);
        assert_eq!(encrypted.len(), frame.len() + 16);
        assert_eq!(encrypted[header_len + 3], 0x60);
        assert_eq!(ccmp::decrypt(&tk, &encrypted, header_len).unwrap(), frame);
        let mut retried = encrypted.clone();
        retried[1] |= 0x08;
        assert!(ccmp::decrypt(&tk, &retried, header_len).is_some());
        let mut tampered = encrypted.clone();
        tampered[header_len + 9] ^= 1;
        assert_eq!(ccmp::decrypt(&tk, &tampered, header_len), None);
        let mut moved = encrypted;
        moved[10] ^= 1;
        assert_eq!(ccmp::decrypt(&tk, &moved, header_len), None);
    }
}
