/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec::Vec;

use devkit::device::wireless::wifi::{Country, Security};
use devkit::hal::wlan::{Contention, Rate};

use crate::frame::{self, Bss};
use crate::regulatory::{self, Rules};
use crate::tkip;

fn hex(s: &str) -> Vec<u8> {
    let s: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    s.chunks(2).map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap()).collect()
}

const AP: [u8; 6] = [0x02, 0x11, 0x22, 0x33, 0x44, 0x55];
const STA: [u8; 6] = [0x02, 0x66, 0x77, 0x88, 0x99, 0xaa];

fn beacon(elements: &[u8], capability: u16) -> Vec<u8> {
    let mut f = frame::header(frame::BEACON, 0, frame::BROADCAST, AP, AP, 7);
    f.extend_from_slice(&[0; 8]);
    f.extend_from_slice(&100u16.to_le_bytes());
    f.extend_from_slice(&capability.to_le_bytes());
    f.extend_from_slice(elements);
    f
}

const RSN_PSK_SAE: &str = "30 18 0100 000fac04 0100 000fac04 0200 000fac02 000fac08 8000";

#[test]
fn beacon_fields() {
    let mut e = Vec::new();
    frame::element(&mut e, frame::EID_SSID, b"net");
    frame::element(&mut e, frame::EID_RATES, &[0x82, 0x84, 0x8b, 0x96, 0x0c, 0x12, 0x18, 0x24]);
    frame::element(&mut e, frame::EID_DS, &[6]);
    frame::element(&mut e, frame::EID_EXT_RATES, &[0x30, 0x48, 0x60, 0x6c]);
    e.extend_from_slice(&hex(RSN_PSK_SAE));
    let bss = frame::parse_bss(&beacon(&e, frame::CAP_ESS | frame::CAP_PRIVACY), -40, 1).unwrap();
    assert_eq!(bss.bssid, AP);
    assert_eq!(bss.ssid, b"net");
    assert_eq!(bss.channel, 6);
    assert_eq!(bss.security(), Security::Wpa3Personal);
    let (rates, basic) = bss.common_rates();
    assert_eq!(rates.len(), 12);
    assert_eq!(rates[0], Rate::Mbps1);
    assert_eq!(*rates.last().unwrap(), Rate::Mbps54);
    assert_eq!(basic, Rate::Mbps1);
}

#[test]
fn tim_and_timing() {
    let mut e = Vec::new();
    frame::element(&mut e, frame::EID_TIM, &[0, 3, 0x03, 0x02]);
    let mut f = beacon(&e, frame::CAP_ESS);
    f[frame::HEADER..frame::HEADER + 8].copy_from_slice(&1_234_567u64.to_le_bytes());
    assert_eq!(frame::beacon_timing(&f), Some((1_234_567, 102_400)));
    let tim = frame::tim(&f, 17).unwrap();
    assert_eq!((tim.dtim_count, tim.dtim_period, tim.group, tim.ours), (0, 3, true, true));
    for aid in [3, 16, 25] {
        assert!(!frame::tim(&f, aid).unwrap().ours);
    }
}

fn bss(rsn: Option<&str>, wpa: Option<&str>, capability: u16) -> Bss {
    Bss {
        bssid: AP,
        ssid: b"x".to_vec(),
        channel: 1,
        rssi: 0,
        capability,
        rates: Vec::new(),
        rsn: rsn.map(hex),
        wpa: wpa.map(hex),
        rsnx: None,
        country: None,
        wmm: false,
        best_effort: None,
    }
}

#[test]
fn wmm() {
    let mut e = Vec::new();
    frame::element(&mut e, frame::EID_SSID, b"net");
    e.extend_from_slice(&hex("dd18 0050f2 02 01 01 80 00 03a4 0000 27a4 0000 4243 5e00 6232 2f00"));
    let network = frame::parse_bss(&beacon(&e, frame::CAP_ESS), -40, 1).unwrap();
    assert!(network.wmm);
    assert_eq!(network.best_effort, Some(Contention { aifsn: 3, cw_min: 15, cw_max: 1023 }));
    let request = frame::assoc_request(STA, &network, 1, &[]);
    assert!(request.ends_with(&hex("dd07 0050f2 02 00 01 00")));
    let data = frame::data_header(STA, AP, frame::BROADCAST, 5, true);
    assert_eq!(frame::kind(&data), frame::QOS_DATA);
    assert_eq!(frame::data_header_len(&data), data.len());
    let null = frame::null(STA, AP, 6, true, true);
    assert_eq!((frame::kind(&null), frame::flags(&null), null.len()), (frame::QOS_NULL, frame::TO_DS | frame::POWER_MANAGEMENT, 26));
    let legacy = bss(None, None, frame::CAP_ESS);
    assert!(!frame::assoc_request(STA, &legacy, 1, &[]).windows(4).any(|w| w == [0x00, 0x50, 0xf2, 0x02]));
}

#[test]
fn security() {
    assert_eq!(bss(None, None, 0).security(), Security::Open);
    assert_eq!(bss(None, None, frame::CAP_PRIVACY).security(), Security::Wep);
    assert_eq!(bss(Some("30 14 0100 000fac04 0100 000fac04 0100 000fac02 0000"), None, 0).security(), Security::Wpa2Personal);
    assert_eq!(bss(Some("30 14 0100 000fac04 0100 000fac04 0100 000fac01 0000"), None, 0).security(), Security::Enterprise);
    assert_eq!(bss(None, Some("dd 16 0050f201 0100 0050f202 0100 0050f202 0100 0050f202"), 0).security(), Security::WpaPersonal);
}

#[test]
fn country() {
    let e = [0, 1, b'x', 7, 6, b'J', b'P', b' ', 1, 13, 20];
    assert_eq!(frame::parse_bss(&beacon(&e, frame::CAP_ESS), 0, 1).unwrap().country, Some(*b"JP"));
    assert_eq!(regulatory::of(*b"JP"), Some(Rules { last: 13, max_dbm: 20 }));
    assert_eq!(regulatory::of(*b"US"), Some(Rules { last: 11, max_dbm: 30 }));
    assert_eq!(regulatory::of(*b"KR"), Some(Rules { last: 13, max_dbm: 23 }));
    assert_eq!(regulatory::of(*b"ZZ"), None);
    assert_eq!(regulatory::of(*b"01"), Some(regulatory::WORLD));
    let jp = regulatory::of(*b"JP").unwrap();
    let us = regulatory::of(*b"US").unwrap();
    assert_eq!(regulatory::select(Country::AUTO, None), regulatory::WORLD);
    assert_eq!(regulatory::select(Country::AUTO, Some(*b"JP")), jp);
    assert_eq!(regulatory::select(Country::AUTO, Some(*b"ZZ")), regulatory::WORLD);
    assert_eq!(regulatory::select(Country::US, Some(*b"JP")), us);
    assert_eq!(regulatory::select(Country::JP, None), jp);
}

#[test]
fn hidden() {
    let mut e = Vec::new();
    frame::element(&mut e, frame::EID_SSID, &[0, 0, 0]);
    assert!(frame::parse_bss(&beacon(&e, frame::CAP_ESS), 0, 1).unwrap().is_hidden());
}

#[test]
fn auth_and_assoc() {
    let f = frame::auth(STA, AP, 1, frame::AUTH_SAE, 1, 126, &[1, 2]);
    assert_eq!(frame::kind(&f), frame::AUTH);
    assert_eq!(frame::parse_auth(&f), Some((frame::AUTH_SAE, 1, 126, &[1u8, 2][..])));
    let mut reply = frame::header(frame::ASSOC_RESPONSE, 0, STA, AP, AP, 2);
    reply.extend_from_slice(&[0x11, 0x04, 0, 0, 0x05, 0xc0]);
    assert_eq!(frame::parse_assoc_response(&reply), Some((0, 5)));
    let request = frame::assoc_request(STA, &bss(None, None, frame::CAP_ESS), 3, &[0xdd, 0]);
    assert_eq!(frame::addr(&request, 0), Some(AP));
    let ids: Vec<u8> = frame::elements(&request[frame::HEADER + 4..]).map(|(id, _)| id).collect();
    assert_eq!(ids, [frame::EID_SSID, frame::EID_RATES, frame::EID_EXT_RATES, frame::EID_VENDOR]);
}

#[test]
fn data_to_ethernet() {
    let mut f = frame::header(frame::QOS_DATA, frame::FROM_DS, STA, AP, [0x02, 1, 2, 3, 4, 5], 9);
    f.extend_from_slice(&[0, 0]);
    frame::llc(&mut f, 0x0800);
    f.extend_from_slice(b"ip");
    let header_len = frame::data_header_len(&f);
    assert_eq!(header_len, 26);
    let (ethertype, payload) = frame::payload(&f, header_len).unwrap();
    assert_eq!(ethertype, 0x0800);
    let eth = frame::to_ethernet(&f, ethertype, payload).unwrap();
    assert_eq!(&eth[..6], &STA);
    assert_eq!(&eth[6..12], &[0x02, 1, 2, 3, 4, 5]);
    assert_eq!(&eth[12..], &[0x08, 0x00, b'i', b'p']);
}

#[test]
fn michael_vectors() {
    let vectors = [
        ("0000000000000000", "", "82925c1ca1d130b8"),
        ("82925c1ca1d130b8", "M", "434721ca40639b3f"),
        ("434721ca40639b3f", "Mi", "e8f9becae97e5d29"),
        ("e8f9becae97e5d29", "Mic", "90038fc6cf13c1db"),
        ("90038fc6cf13c1db", "Mich", "d55e100510128986"),
        ("d55e100510128986", "Michael", "0a942b124ecaa546"),
    ];
    for (key, message, mic) in vectors {
        assert_eq!(tkip::michael(&hex(key), message.as_bytes()).to_vec(), hex(mic), "{message}");
    }
}

#[test]
fn tkip_round_trip() {
    let mut key = (0..32u8).collect::<Vec<u8>>();
    key[24..32].copy_from_slice(&[16, 17, 18, 19, 20, 21, 22, 23]);
    let mut f = frame::header(frame::DATA, frame::TO_DS, AP, STA, AP, 4);
    frame::llc(&mut f, 0x0800);
    f.extend_from_slice(b"payload");
    let pn = [0, 0, 0, 1, 2, 3];
    let sealed = tkip::encrypt(&key, &f, frame::HEADER, pn);
    assert_ne!(&sealed[frame::HEADER + 8..frame::HEADER + 16], &f[frame::HEADER..frame::HEADER + 8]);
    let (plain, got) = tkip::decrypt(&key, &sealed, frame::HEADER, true).unwrap();
    assert_eq!(got, pn);
    assert_eq!(plain[1] & frame::PROTECTED, 0);
    assert_eq!(&plain[2..], &f[2..]);
    let mut bad = sealed.clone();
    *bad.last_mut().unwrap() ^= 1;
    assert!(tkip::decrypt(&key, &bad, frame::HEADER, true).is_none());
}

#[test]
fn bip() {
    let igtk = [7u8; 16];
    let mut f = frame::header(frame::DEAUTH, 0, frame::BROADCAST, AP, AP, 1);
    f.extend_from_slice(&3u16.to_le_bytes());
    f.extend_from_slice(&[frame::EID_MMIE, 16, 4, 0, 1, 0, 0, 0, 0, 0]);
    let mut aad = Vec::new();
    aad.extend_from_slice(&f[..2]);
    aad.extend_from_slice(&f[4..22]);
    aad.extend_from_slice(&f[frame::HEADER..]);
    aad.extend_from_slice(&[0; 8]);
    let mic = devkit_crypto::mac::Cmac::mac(&devkit_crypto::aes::Aes::new_128(&igtk), &aad);
    f.extend_from_slice(&mic[..8]);
    assert_eq!(frame::bip_verify(&igtk, &f), Some([1, 0, 0, 0, 0, 0]));
    *f.last_mut().unwrap() ^= 1;
    assert_eq!(frame::bip_verify(&igtk, &f), None);
}
