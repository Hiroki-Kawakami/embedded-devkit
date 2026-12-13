/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::vec::Vec;

use super::*;

#[test]
fn an_ioctl_has_its_headers_and_is_padded() {
    let mut out = [0xee; 64];
    let len = control(&mut out, 7, 0x1234, true, IOCTL_SET_VAR, b"abcde");
    assert_eq!(len, 36);
    assert_eq!(&out[0..4], &[33, 0, !33u8, 0xff]);
    assert_eq!((out[4], out[5], out[7]), (7, CHANNEL_CONTROL, 12));
    assert_eq!(&out[12..16], &263u32.to_le_bytes());
    assert_eq!(&out[16..20], &5u32.to_le_bytes());
    assert_eq!(&out[20..24], &[2, 0, 0x34, 0x12]);
    assert_eq!(&out[28..33], b"abcde");
    assert_eq!(&out[33..36], &[0, 0, 0]);
}

#[test]
fn a_frame_follows_the_padding_and_the_bdc_header() {
    let mut out = [0; 64];
    let len = data(&mut out, 1, &[1, 2, 3, 4, 5, 6]);
    assert_eq!(len, 24);
    assert_eq!((out[5], out[7]), (CHANNEL_DATA, 14));
    assert_eq!(&out[14..18], &[0x20, 0, 0, 0]);
    assert_eq!(&out[18..24], &[1, 2, 3, 4, 5, 6]);
}

#[test]
fn a_response_comes_out_of_what_was_sent() {
    let mut out = [0; 64];
    let len = control(&mut out, 3, 9, false, IOCTL_GET_VAR, &[1, 2, 3, 4]);
    out[9] = 0x21;
    let frame = sdpcm(&out[..len]).unwrap();
    assert_eq!((frame.channel, frame.credit), (CHANNEL_CONTROL, 0x21));
    let response = response(frame.payload).unwrap();
    assert_eq!((response.id, response.status, response.data), (9, 0, &[1, 2, 3, 4][..]));
}

#[test]
fn a_frame_whose_lengths_disagree_is_dropped() {
    let mut out = [0; 64];
    let len = control(&mut out, 0, 0, false, 0, &[]);
    out[2] ^= 1;
    assert!(sdpcm(&out[..len]).is_none());
}

fn event_packet(kind: u32, status: u32, data: &[u8]) -> Vec<u8> {
    let mut p = std::vec![0; 72];
    p[12..14].copy_from_slice(&0x886cu16.to_be_bytes());
    p[14..16].copy_from_slice(&32769u16.to_be_bytes());
    p[19..22].copy_from_slice(&[0x00, 0x10, 0x18]);
    p[22..24].copy_from_slice(&1u16.to_be_bytes());
    p[26..28].copy_from_slice(&1u16.to_be_bytes());
    p[28..32].copy_from_slice(&kind.to_be_bytes());
    p[32..36].copy_from_slice(&status.to_be_bytes());
    p[36..40].copy_from_slice(&15u32.to_be_bytes());
    p[44..48].copy_from_slice(&(data.len() as u32).to_be_bytes());
    p[48..54].copy_from_slice(&[1, 2, 3, 4, 5, 6]);
    p.extend_from_slice(data);
    p
}

#[test]
fn events_are_big_endian() {
    let packet = event_packet(EVENT_LINK, STATUS_SUCCESS, &[9, 9]);
    let event = event(&packet).unwrap();
    assert_eq!((event.kind, event.status, event.reason, event.flags), (EVENT_LINK, 0, 15, 1));
    assert_eq!(event.addr, [1, 2, 3, 4, 5, 6]);
    assert_eq!(event.data, &[9, 9]);
}

#[test]
fn packets_of_other_types_are_not_events() {
    let mut packet = event_packet(EVENT_LINK, 0, &[]);
    packet[12] = 0x08;
    assert!(event(&packet).is_none());
}

fn scan_result(ies: &[u8], capability: u16) -> Vec<u8> {
    let mut d = std::vec![0; 12 + 128];
    let info = &mut d[12..];
    info[8..14].copy_from_slice(&[0xa, 0xb, 0xc, 0xd, 0xe, 0xf]);
    info[16..18].copy_from_slice(&capability.to_le_bytes());
    info[18] = 4;
    info[19..23].copy_from_slice(b"home");
    info[72..74].copy_from_slice(&0x1006u16.to_le_bytes());
    info[78..80].copy_from_slice(&(-52i16).to_le_bytes());
    info[116..118].copy_from_slice(&128u16.to_le_bytes());
    info[120..124].copy_from_slice(&(ies.len() as u32).to_le_bytes());
    d.extend_from_slice(ies);
    d
}

fn rsn(akms: &[u8]) -> Vec<u8> {
    let mut body = std::vec![1, 0, 0x00, 0x0f, 0xac, 4, 1, 0, 0x00, 0x0f, 0xac, 4];
    body.extend_from_slice(&(akms.len() as u16).to_le_bytes());
    for &akm in akms {
        body.extend_from_slice(&[0x00, 0x0f, 0xac, akm]);
    }
    let mut ie = std::vec![IE_RSN, body.len() as u8];
    ie.extend_from_slice(&body);
    ie
}

#[test]
fn a_scan_record_has_its_network() {
    let record = bss(&scan_result(&rsn(&[2]), 0x11)).unwrap();
    assert_eq!(record.ssid(), b"home");
    assert_eq!(record.bssid, [0xa, 0xb, 0xc, 0xd, 0xe, 0xf]);
    assert_eq!((record.channel, record.rssi), (6, -52));
    assert_eq!((record.security, record.psk, record.sae), (Security::Wpa2Personal, true, false));
}

#[test]
fn security_comes_from_the_elements() {
    let wpa3 = bss(&scan_result(&rsn(&[2, 8]), 0x11)).unwrap();
    assert_eq!((wpa3.security, wpa3.psk, wpa3.sae), (Security::Wpa3Personal, true, true));
    assert_eq!(bss(&scan_result(&rsn(&[1]), 0x11)).unwrap().security, Security::Enterprise);
    let wpa = [IE_VENDOR, 4, 0x00, 0x50, 0xf2, 0x01];
    assert_eq!(bss(&scan_result(&wpa, 0x11)).unwrap().security, Security::WpaPersonal);
    assert_eq!(bss(&scan_result(&[], 0x11)).unwrap().security, Security::Wep);
    assert_eq!(bss(&scan_result(&[], 0x01)).unwrap().security, Security::Open);
}

#[test]
fn elements_that_overrun_the_record_are_ignored() {
    let mut record = scan_result(&rsn(&[8]), 0x11);
    record.truncate(record.len() - 3);
    assert_eq!(bss(&record).unwrap().security, Security::Wep);
}
