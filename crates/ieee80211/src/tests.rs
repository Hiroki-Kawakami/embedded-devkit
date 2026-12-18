/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec::Vec;

use devkit::device::wireless::wifi::{Country, Security};
use devkit::hal::wlan::{Cipher, Contention, HeCapabilities, HtCapabilities, LegacyRate, Secondary};
use devkit::time::{Duration, Instant};

use crate::block_ack::{self, Reorder, TxBlockAck};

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
    assert_eq!(rates[0], LegacyRate::Mbps1);
    assert_eq!(*rates.last().unwrap(), LegacyRate::Mbps54);
    assert_eq!(basic, LegacyRate::Mbps1);
    assert_eq!(bss.ht, None);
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
        ht: None,
        obss_scan_interval: None,
        forbids_40: false,
        he: None,
        neighbor_reports: false,
        bss_transition: false,
        body: Vec::new(),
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
    let request = frame::assoc_request(STA, &network, 1, None, false, &[], &[]);
    assert!(request.ends_with(&hex("dd07 0050f2 02 00 01 00")));
    let data = frame::data_header(STA, AP, frame::BROADCAST, 5, true);
    assert_eq!(frame::kind(&data), frame::QOS_DATA);
    assert_eq!(frame::data_header_len(&data), data.len());
    let null = frame::null(STA, AP, 6, true, true);
    assert_eq!((frame::kind(&null), frame::flags(&null), null.len()), (frame::QOS_NULL, frame::TO_DS | frame::POWER_MANAGEMENT, 26));
    let legacy = bss(None, None, frame::CAP_ESS);
    assert!(!frame::assoc_request(STA, &legacy, 1, None, false, &[], &[]).windows(4).any(|w| w == [0x00, 0x50, 0xf2, 0x02]));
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
    let mut busy = frame::header(frame::REASSOC_RESPONSE, 0, STA, AP, AP, 3);
    busy.extend_from_slice(&[0x11, 0x04, 30, 0, 0, 0]);
    frame::element(&mut busy, frame::EID_TIMEOUT_INTERVAL, &[3, 0xe8, 0x03, 0, 0]);
    assert_eq!(frame::parse_assoc_response(&busy), Some((frame::STATUS_COMEBACK, 0)));
    assert_eq!(frame::comeback(&busy), Some(1000));
    let request = frame::assoc_request(STA, &bss(None, None, frame::CAP_ESS), 3, None, false, &[0xdd, 0], &[]);
    assert_eq!(frame::addr(&request, 0), Some(AP));
    let ids: Vec<u8> = frame::elements(&request[frame::HEADER + 4..]).map(|(id, _)| id).collect();
    assert_eq!(ids, [frame::EID_SSID, frame::EID_RATES, frame::EID_EXT_RATES, frame::EID_VENDOR]);

    let current = [0x02, 0, 0, 0, 0, 1];
    let request = frame::assoc_request(STA, &bss(None, None, frame::CAP_ESS), 3, Some(current), true, &[], &frame::rrm_capabilities());
    assert_eq!(frame::kind(&request), frame::REASSOC_REQUEST);
    let capability = u16::from_le_bytes([request[frame::HEADER], request[frame::HEADER + 1]]);
    assert_ne!(capability & frame::CAP_RADIO_MEASUREMENT, 0);
    assert_eq!(request[frame::HEADER + 4..frame::HEADER + 10], current);
    let ids: Vec<u8> = frame::elements(&request[frame::HEADER + 10..]).map(|(id, _)| id).collect();
    assert_eq!(ids, [frame::EID_SSID, frame::EID_RATES, frame::EID_EXT_RATES, frame::EID_RRM_CAPABILITIES]);
}

const OWN_HT: HtCapabilities = HtCapabilities {
    width_40: true,
    short_gi_20: true,
    short_gi_40: true,
    rx_stbc: true,
    max_ampdu_exponent: 0,
    min_mpdu_spacing: 0,
    rx_block_acks: 4,
};

#[test]
fn ht_elements() {
    let narrow = frame::ht_capabilities(&OWN_HT, false);
    assert_eq!((narrow[0], narrow[1]), (frame::EID_HT_CAPABILITIES, 26));
    assert_eq!(u16::from_le_bytes([narrow[2], narrow[3]]), 0x112c);
    assert_eq!((narrow[5], narrow[17]), (0xff, 1));
    let wide = frame::ht_capabilities(&OWN_HT, true);
    assert_eq!(u16::from_le_bytes([wide[2], wide[3]]), 0x116e);
    assert_eq!(frame::extended_capabilities(true, false), [frame::EID_EXT_CAPABILITIES, 1, 1]);
    assert_eq!(frame::extended_capabilities(false, true), [frame::EID_EXT_CAPABILITIES, 3, 0, 0, 0x08]);

    let mut e = Vec::new();
    frame::element(&mut e, frame::EID_HT_CAPABILITIES, &hex("ef19 1b ffff0000 000000000000000000000000 0000 00000000 00"));
    frame::element(&mut e, frame::EID_HT_OPERATION, &hex("06 05 0000 0000 0000000000000000000000000000"));
    frame::element(&mut e, frame::EID_OBSS_SCAN, &hex("1400 0a00 2c01 c800 1400 0500 1900"));
    let f = beacon(&e, frame::CAP_ESS);
    let ht = frame::parse_bss(&f, 0, 6).unwrap().ht.unwrap();
    assert_eq!((ht.secondary, ht.mcs, ht.spacing(), ht.max_ampdu()), (Secondary::Above, 0xff, 6, 65535));
    assert!(ht.short_gi(false) && ht.short_gi(true));
    assert_eq!(frame::parse_bss(&f, 0, 6).unwrap().obss_scan_interval, Some(300));
    assert_eq!(frame::ht_secondary(&f), Some(Secondary::Above));
    assert!(!frame::forbids_40(&f));

    let mut e = Vec::new();
    frame::element(&mut e, frame::EID_HT_CAPABILITIES, &hex("2c40 00 ff000000 000000000000000000000000 0000 00000000 00"));
    frame::element(&mut e, frame::EID_HT_OPERATION, &hex("0b 07 0000 0000 0000000000000000000000000000"));
    let f = beacon(&e, frame::CAP_ESS);
    assert_eq!(frame::parse_bss(&f, 0, 11).unwrap().ht.unwrap().secondary, Secondary::Below);
    assert!(frame::forbids_40(&f));

    let jp = regulatory::of(*b"JP").unwrap();
    let us = regulatory::of(*b"US").unwrap();
    assert!(regulatory::allows_40(jp, 9, Secondary::Above));
    assert!(!regulatory::allows_40(us, 9, Secondary::Above));
    assert!(regulatory::allows_40(us, 7, Secondary::Above));
    assert!(!regulatory::allows_40(jp, 4, Secondary::Below));
    assert!(!regulatory::allows_40(jp, 6, Secondary::None));
}

#[test]
fn he_elements() {
    let own = HeCapabilities { mac: [1, 2, 3, 4, 5, 6], phy: [7; 11], max_mcs: 9 };
    let caps = frame::he_capabilities(&own);
    assert_eq!(&caps[..3], &[frame::EID_EXTENSION, 22, frame::EXT_HE_CAPABILITIES]);
    assert_eq!(&caps[3..9], &own.mac);
    assert_eq!(&caps[20..24], &[0xfd, 0xff, 0xfd, 0xff]);

    let mut e = Vec::new();
    let mut ap = vec![frame::EXT_HE_CAPABILITIES];
    ap.extend_from_slice(&[0; 6]);
    let mut phy = [0u8; 11];
    phy[9] = 1 << 6;
    ap.extend_from_slice(&phy);
    ap.extend_from_slice(&[0xfe, 0xff, 0xfe, 0xff]);
    frame::element(&mut e, frame::EID_EXTENSION, &ap);
    frame::element(&mut e, frame::EID_EXTENSION, &hex("24 f4 01 01 15 fc ff"));
    let f = beacon(&e, frame::CAP_ESS);
    let he = frame::parse_bss(&f, 0, 6).unwrap().he.unwrap();
    assert_eq!((he.max_mcs, he.padding_us), (11, 8));
    assert_eq!(he.operation, frame::HeOperation { color: Some(0x15), partial_color: false, default_pe: 4, er_su_disabled: true });
    assert_eq!(frame::he_operation(&f), Some(he.operation));

    let mut e = Vec::new();
    frame::element(&mut e, frame::EID_EXTENSION, &ap);
    assert_eq!(frame::parse_bss(&beacon(&e, frame::CAP_ESS), 0, 6).unwrap().he, None);
    let operation = frame::parse_he_operation(&hex("00 00 00 bf")).unwrap();
    assert_eq!((operation.color, operation.partial_color), (None, false));
}

#[test]
fn block_ack_frames() {
    let parameters = frame::block_ack_parameters(5, 64);
    assert_eq!(parameters, 0x1016);
    assert_eq!(frame::parse_block_ack_parameters(parameters), (5, 64));
    assert_eq!(frame::block_ack_action(frame::ADDBA_REQUEST, 9, &[parameters, 0, 0x0120]), hex("0300 09 1610 0000 2001"));
    assert_eq!(frame::block_ack_action(frame::DELBA, 0, &[0x5000, 37]), hex("0302 0050 2500"));
    let bar = frame::block_ack_request(STA, AP, 3, 0x123);
    assert_eq!(bar.len(), 20);
    assert_eq!(frame::kind(&bar), frame::BLOCK_ACK_REQUEST);
    assert_eq!(frame::parse_block_ack_request(&bar), Some((STA, 3, 0x123)));
    assert_eq!(frame::coexistence(true, &[1, 11]), hex("0400 4801 04 4903 51 01 0b"));
    assert_eq!(frame::coexistence(false, &[]), hex("0400 4801 00"));
}

#[test]
fn msdus() {
    let a = [0x02, 0, 0, 0, 0, 1];
    let b = [0x02, 0, 0, 0, 0, 2];
    let mut body = Vec::new();
    body.extend_from_slice(&a);
    body.extend_from_slice(&b);
    body.extend_from_slice(&9u16.to_be_bytes());
    body.extend_from_slice(&hex("aaaa03 000000 0800 ff"));
    body.push(0);
    body.extend_from_slice(&b);
    body.extend_from_slice(&a);
    body.extend_from_slice(&10u16.to_be_bytes());
    body.extend_from_slice(&hex("aaaa03 000000 0806 eeee"));
    let msdus: Vec<_> = frame::msdus(&body).collect();
    assert_eq!(msdus.len(), 2);
    assert_eq!((msdus[0].0, msdus[0].1, msdus[0].2.len()), (a, b, 9));
    assert_eq!(frame::payload(msdus[1].2, 0), Some((0x0806, &[0xee, 0xee][..])));
}

#[test]
fn hw_protection() {
    let mut plain = frame::data_header(STA, AP, AP, 3, true);
    let header_len = plain.len();
    frame::llc(&mut plain, 0x0800);
    plain.extend_from_slice(&[1, 2, 3]);
    let pn = [0, 0, 0, 1, 2, 3];
    let ccmp = crate::station::hw_protect(Cipher::Ccmp128, plain.clone(), header_len, pn);
    assert_eq!(frame::flags(&ccmp) & frame::PROTECTED, frame::PROTECTED);
    assert_eq!(&ccmp[header_len..header_len + 8], &[3, 2, 0, 0x20, 1, 0, 0, 0]);
    assert_eq!(ccmp.len(), plain.len() + 16);
    assert_eq!(devkit_supplicant::ccmp::pn(&ccmp, header_len), Some(pn));
    let received = &ccmp[..ccmp.len() - 8];
    assert_eq!(crate::station::hw_unprotect(Cipher::Ccmp128, received, header_len), Some((plain.clone(), pn)));
    let tkip = crate::station::hw_protect(Cipher::Tkip, plain.clone(), header_len, pn);
    assert_eq!(&tkip[header_len..header_len + 8], &[2, 0x22, 3, 0x20, 1, 0, 0, 0]);
    assert_eq!(tkip.len(), plain.len() + 20);
    let received = &tkip[..tkip.len() - 12];
    assert_eq!(crate::station::hw_unprotect(Cipher::Tkip, received, header_len), Some((plain, pn)));
}

#[test]
fn reorder() {
    let t = Instant::now();
    let mut r = Reorder::new(10, 4);
    assert_eq!(r.receive(10, t, 10, false), [10]);
    assert_eq!(r.receive(12, t, 12, false), Vec::<u16>::new());
    assert_eq!(r.receive(12, t, 12, false), Vec::<u16>::new());
    assert_eq!(r.receive(11, t, 11, false), [11, 12]);
    assert_eq!(r.receive(14, t, 14, true), Vec::<u16>::new());
    assert_eq!(r.receive(9, t, 9, true), Vec::<u16>::new());
    assert_eq!(r.receive(18, t, 18, true), [14]);
    assert_eq!(r.move_to(17), Vec::<u16>::new());
    assert_eq!(r.receive(17, t, 17, true), [17, 18]);
    assert_eq!(r.receive(21, t, 21, true), Vec::<u16>::new());
    assert_eq!(r.deadline(block_ack::RX_AGE), Some(t + block_ack::RX_AGE));
    assert_eq!(r.expire(t + Duration::from_millis(100), block_ack::RX_AGE), Vec::<u16>::new());
    assert_eq!(r.expire(t + block_ack::RX_AGE, block_ack::RX_AGE), [21]);
    assert_eq!(r.receive(22, t, 22, true), [22]);

    let mut wrap = Reorder::new(4095, 6);
    assert_eq!(wrap.receive(0, t, 0, false), Vec::<u16>::new());
    assert_eq!(wrap.receive(4095, t, 4095, false), [4095, 0]);
    let mut fresh = Reorder::new(100, 6);
    assert_eq!(fresh.receive(50, t, 50, false), [50]);
    assert_eq!(fresh.receive(51, t, 51, false), [51]);

    assert!(block_ack::acknowledges(4090, 1 << 10, 4));
    assert!(!block_ack::acknowledges(4090, 1 << 10, 5));
    assert!(!block_ack::acknowledges(10, u64::MAX, 9));
    assert!(TxBlockAck::Idle.due(t));
    assert!(!TxBlockAck::Requested { token: 1, at: t, tries: 1 }.due(t + Duration::from_millis(500)));
    assert!(TxBlockAck::Requested { token: 1, at: t, tries: 1 }.due(t + Duration::from_secs(1)));
    assert!(!TxBlockAck::Requested { token: 1, at: t, tries: 3 }.due(t + Duration::from_secs(5)));
    assert!(!TxBlockAck::Refused.due(t));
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

#[test]
fn roaming_frames() {
    let mut e = Vec::new();
    frame::element(&mut e, frame::EID_SSID, b"net");
    frame::element(&mut e, frame::EID_RRM_CAPABILITIES, &[0x73, 0, 0, 0, 0]);
    frame::element(&mut e, frame::EID_EXT_CAPABILITIES, &[0, 0, 0x08]);
    let bss = frame::parse_bss(&beacon(&e, frame::CAP_ESS), -50, 6).unwrap();
    assert!(bss.neighbor_reports && bss.bss_transition);
    assert_eq!(bss.body.len(), 12 + e.len());

    let request = hex("0a07 09 0d 0a00 ff 040a 00000000000000000a00 3410 021122334466 8f000000 51 06 07 0301ff");
    let parsed = frame::parse_btm_request(&request).unwrap();
    assert_eq!((parsed.token, parsed.mode & frame::BTM_DISASSOC_IMMINENT != 0), (9, true));
    let neighbor = frame::Neighbor { bssid: [0x02, 0x11, 0x22, 0x33, 0x44, 0x66], channel: 6, preference: Some(255) };
    assert_eq!(parsed.candidates, [neighbor]);
    assert_eq!(frame::btm_response(9, frame::BTM_ACCEPT, Some(AP)), hex("0a08 09 00 00 021122334455"));
    assert_eq!(frame::btm_query(3, frame::BTM_REASON_LOW_RSSI, &[&bss]), hex("0a06 03 10 3410 021122334455 07000000 51 06 06 0301ff"));
    assert_eq!(frame::neighbors(&hex("3410 021122334466 8f000000 51 06 07 0301ff")), [neighbor]);

    let body = hex("261e 01 00 05 51 00 0000 6400 01 ffffffffffff 0003 6e6574 020100 3304 51 01 06 0b");
    let (token, mode, kind, data) = frame::measurement_requests(&body).next().unwrap();
    assert_eq!((token, mode, kind), (1, 0, frame::MEASUREMENT_BEACON));
    let beacon_request = frame::parse_beacon_request(data).unwrap();
    assert_eq!((beacon_request.channel, beacon_request.duration, beacon_request.mode), (0, 100, 1));
    assert_eq!((beacon_request.ssid.as_deref(), beacon_request.detail), (Some(&b"net"[..]), 0));
    assert_eq!((beacon_request.channels.as_slice(), beacon_request.ours), (&[1, 6, 11][..], true));

    let report = frame::beacon_report(1, &beacon_request, &bss, 0x0102_0304);
    assert_eq!((report[0], report[1]), (frame::EID_MEASUREMENT_REPORT, 29));
    assert_eq!(report[2..7], [1, 0, frame::MEASUREMENT_BEACON, 81, 6]);
    assert_eq!(report[17..20], [6, 120, 255]);
    assert_eq!(report[20..26], AP);
    let full = frame::BeaconRequest { detail: 2, ..beacon_request };
    let report = frame::beacon_report(1, &full, &bss, 0);
    assert_eq!(report[31..33], [1, (12 + e.len()) as u8]);
    assert_eq!(report[45..], e[..]);
    assert_eq!(frame::empty_report(2, frame::REPORT_INCAPABLE, 9), [frame::EID_MEASUREMENT_REPORT, 3, 2, 2, 9]);
}
