/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::*;

fn entry(name: &str, kind: u8, offset: u32, size: u32) -> Vec<u8> {
    let mut bytes = name.as_bytes().to_vec();
    bytes.resize(NAME_SIZE, 0);
    bytes.extend(offset.to_le_bytes());
    bytes.extend(size.to_le_bytes());
    bytes.push(kind);
    bytes.resize(ENTRY_SIZE, 0);
    bytes
}

fn table(entries: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = b"DKPT".to_vec();
    bytes.extend((entries.len() as u32).to_le_bytes());
    bytes.extend([0; 4]);
    let body = entries.concat();
    let crc = !crc32(crc32(!0, &bytes), &body);
    bytes.extend(crc.to_le_bytes());
    bytes.extend(body);
    bytes.resize(TABLE_SIZE, 0xff);
    bytes
}

#[test]
fn crc_is_zlibs() {
    assert_eq!(!crc32(!0, b"123456789"), 0xcbf4_3926);
}

#[test]
fn parses_entries() {
    let bytes = table(&[
        entry("kvs", 1, 0x4000, 0x6000),
        entry("app", 0, 0x10000, 0x1f0000),
        entry("nvs", 2, 0x200000, 0x6000),
        entry("assets", 3, 0x206000, 0x1000),
        entry("first", 0x80, 0x207000, 0x1000),
        entry("last", 0xff, 0x208000, 0x1000),
    ]);
    let parts: Vec<_> = Table::parse(&bytes).unwrap().iter().collect();
    assert_eq!(parts.len(), 6);
    assert_eq!((parts[4].kind(), parts[5].kind()), (Kind::Custom(0x80), Kind::Custom(0xff)));
    assert_eq!((parts[3].name(), parts[3].kind()), ("assets", Kind::Resources));
    assert_eq!((parts[0].name(), parts[0].kind(), parts[0].offset(), parts[0].size()), ("kvs", Kind::Data, 0x4000, 0x6000));
    assert_eq!((parts[1].name(), parts[1].kind(), parts[1].offset(), parts[1].size()), ("app", Kind::App, 0x10000, 0x1f0000));
    assert_eq!((parts[2].name(), parts[2].kind(), parts[2].offset(), parts[2].size()), ("nvs", Kind::Nvs, 0x200000, 0x6000));
}

#[test]
fn takes_names_of_full_length() {
    let bytes = table(&[entry("0123456789abcdef", 1, 0, 0x1000)]);
    assert_eq!(Table::parse(&bytes).unwrap().iter().next().unwrap().name(), "0123456789abcdef");
}

#[test]
fn rejects_erased_flash() {
    assert!(Table::parse(&[0xff; TABLE_SIZE]).is_none());
}

#[test]
fn rejects_changed_bytes() {
    let good = table(&[entry("app", 0, 0x10000, 0x10000)]);
    for at in [4, 8, 12, 16, 33, 40] {
        let mut bytes = good.clone();
        bytes[at] ^= 1;
        assert!(Table::parse(&bytes).is_none(), "byte {at}");
    }
}

#[test]
fn rejects_bad_entries() {
    for bad in [entry("", 1, 0, 0x1000), entry("app", 4, 0, 0x1000), entry("app", 0x7f, 0, 0x1000), {
        let mut e = entry("a", 1, 0, 0x1000);
        e[2] = b'b';
        e
    }] {
        assert!(Table::parse(&table(&[bad])).is_none());
    }
    let mut not_utf8 = entry("app", 0, 0, 0x1000);
    not_utf8[0] = 0xff;
    assert!(Table::parse(&table(&[not_utf8])).is_none());
}

#[test]
fn rejects_too_many_entries() {
    let entries = vec![entry("d", 1, 0, 0x1000); MAX_ENTRIES + 1];
    let mut bytes = table(&entries[..MAX_ENTRIES]);
    bytes[4] = (MAX_ENTRIES + 1) as u8;
    assert!(Table::parse(&bytes).is_none());
}
