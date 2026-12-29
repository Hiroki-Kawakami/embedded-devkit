/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * FAT12, FAT16 and FAT32, by Microsoft's FAT32 File System Specification.
 */

use alloc::vec::Vec;

use devkit::time::{DateTime, SystemTime, UtcOffset};

use super::cluster::{Geometry, Stream};
use super::directory::{Entries, Fields, Item, Raw};
use super::storage::{Mirror, Storage};
use super::{Format, u16_at, u32_at};
use crate::Result;

const READ_ONLY: u8 = 0x01;
const ARCHIVE: u8 = 0x20;
const VOLUME_LABEL: u8 = 0x08;
const DIRECTORY: u8 = 0x10;
const LONG_NAME: u8 = 0x0f;
/// Flags of a short name that is shown in lower case.
const LOWER_BASE: u8 = 0x08;
const LOWER_EXTENSION: u8 = 0x10;

const DELETED: u8 = 0xe5;
/// Stands for a first byte of 0xe5.
const NOT_DELETED: u8 = 0x05;
const LAST_PART: u8 = 0x40;
/// UTF-16 units in an entry of a long name.
const PART: usize = 13;
const MAX_PARTS: u8 = 20;

/// The volume and its root directory. `None` if `boot` is not of this format.
pub fn parse(boot: &[u8; 512], storage: &mut Storage) -> Option<(Geometry, Stream)> {
    if !matches!(boot[0], 0xeb | 0xe9) || boot[510..] != [0x55, 0xaa] {
        return None;
    }
    let sector = u64::from(u16_at(boot, 11));
    let per_cluster = boot[13];
    let (reserved, tables) = (u64::from(u16_at(boot, 14)), u64::from(boot[16]));
    let root_len = u64::from(u16_at(boot, 17)) * 32;
    if !sector.is_power_of_two()
        || !(storage.block_size() as u64..=4096).contains(&sector)
        || !per_cluster.is_power_of_two()
        || reserved == 0
        || tables == 0
    {
        return None;
    }
    let either = |short: u16, long: u32| if short == 0 { long } else { short.into() };
    let sectors = u64::from(either(u16_at(boot, 19), u32_at(boot, 32)));
    let is_32 = u16_at(boot, 22) == 0;
    let table_len = u64::from(either(u16_at(boot, 22), u32_at(boot, 36))) * sector;
    let root = reserved * sector + tables * table_len;
    let data = root + root_len.next_multiple_of(sector);
    let cluster = sector * u64::from(per_cluster);
    let clusters = (sectors * sector).checked_sub(data)? / cluster;
    if table_len == 0 || clusters == 0 || sectors * sector > storage.len() {
        return None;
    }
    let format = match clusters {
        _ if is_32 => Format::Fat32,
        ..4085 => Format::Fat12,
        4085..65525 => Format::Fat16,
        _ => return None,
    };
    let entries = match format {
        Format::Fat12 => table_len * 2 / 3,
        Format::Fat16 => table_len / 2,
        _ => table_len / 4,
    };
    // Without mirroring, one of the tables is in use.
    let flags = if is_32 { u16_at(boot, 40) } else { 0 };
    let active = if flags & 0x80 != 0 { u64::from(flags & 0xf) } else { 0 };
    if active >= tables {
        return None;
    }
    let info = u64::from(u16_at(boot, 48));
    let table = reserved * sector + active * table_len;
    let geometry = Geometry {
        format,
        table,
        data,
        cluster_shift: cluster.trailing_zeros(),
        clusters: clusters.min(entries.saturating_sub(2)).min(0x0fff_fff5) as u32,
        info: (is_32 && (1..reserved).contains(&info)).then_some(info * sector),
        is_writable: true,
    };
    if flags & 0x80 == 0 {
        storage.mirror = Some(Mirror { range: table..table + table_len, copies: tables - 1 });
    }
    let root = if is_32 { Stream::chain(u32_at(boot, 44)) } else { Stream::Fixed { offset: root, len: root_len } };
    Some((geometry, root))
}

/// The parts of a long name so far, which come last part first.
#[derive(Default)]
struct LongName {
    /// Of the part before the next one, 0 if none is expected.
    left: u8,
    checksum: u8,
    is_whole: bool,
}

impl LongName {
    fn add(&mut self, entry: &[u8; 32], name: &mut Vec<u16>) {
        let order = entry[0] & !LAST_PART;
        if entry[0] & LAST_PART != 0 {
            name.clear();
            name.resize(usize::from(order.min(MAX_PARTS)) * PART, 0);
            *self = Self { left: order, checksum: entry[13], is_whole: false };
        }
        if order == 0 || order > MAX_PARTS || order != self.left || entry[13] != self.checksum {
            *self = Self::default();
            return;
        }
        let units = [1..11, 14..26, 28..32].into_iter().flat_map(|range| entry[range].as_chunks::<2>().0);
        let part = &mut name[usize::from(order - 1) * PART..];
        for (to, unit) in part.iter_mut().zip(units) {
            *to = u16_at(unit, 0);
        }
        self.left = order - 1;
        self.is_whole = self.left == 0;
    }
}

fn checksum(short: &[u8]) -> u8 {
    short.iter().fold(0, |sum: u8, byte| sum.rotate_right(1).wrapping_add(*byte))
}

/// The base and the extension with a dot, where the bytes past ASCII, whose
/// code page is not known, are U+FFFD.
fn short_name(entry: &[u8; 32], out: &mut Vec<u16>, keeps_case: bool) {
    out.clear();
    for (range, lower) in [(0..8, LOWER_BASE), (8..11, LOWER_EXTENSION)] {
        let field = &entry[range.clone()];
        let len = field.iter().rposition(|byte| *byte != b' ').map_or(0, |last| last + 1);
        if range.start > 0 && len > 0 {
            out.push(b'.'.into());
        }
        for (i, &byte) in field[..len].iter().enumerate() {
            let byte = if range.start + i == 0 && byte == NOT_DELETED { DELETED } else { byte };
            let byte = if keeps_case && entry[12] & lower != 0 { byte.to_ascii_lowercase() } else { byte };
            out.push(if byte.is_ascii() { byte.into() } else { 0xfffd });
        }
    }
}

pub async fn next(entries: &mut Entries, geometry: &Geometry, storage: &mut Storage) -> Result<Option<Item>> {
    let mut long = LongName::default();
    loop {
        let mut entry = [0; 32];
        if !entries.read(geometry, storage, &mut entry).await? || entry[0] == 0 {
            return Ok(None);
        }
        entries.position += 32;
        if entry[0] == DELETED {
            long = LongName::default();
            continue;
        }
        let attributes = entry[11];
        if attributes & 0x3f == LONG_NAME {
            if entry[0] & LAST_PART != 0 {
                entries.places.clear();
            }
            entries.places.push(entries.place);
            long.add(&entry, &mut entries.name);
            continue;
        }
        // `.` and `..` start with a dot, which other short names do not.
        if attributes & VOLUME_LABEL != 0 || entry[0] == b'.' {
            long = LongName::default();
            continue;
        }
        if long.is_whole && long.checksum == checksum(&entry[..11]) {
            let len = entries.name.iter().position(|unit| *unit == 0).unwrap_or(entries.name.len());
            entries.name.truncate(len);
            short_name(&entry, &mut entries.short, false);
        } else {
            short_name(&entry, &mut entries.name, true);
            entries.short.clear();
            entries.places.clear();
        }
        entries.places.push(entries.place);
        let is_dir = attributes & DIRECTORY != 0;
        let high = if geometry.format == Format::Fat32 { u32::from(u16_at(&entry, 20)) << 16 } else { 0 };
        let len = if is_dir { 0 } else { u32_at(&entry, 28).into() };
        return Ok(Some(Item {
            is_dir,
            is_read_only: attributes & READ_ONLY != 0,
            len,
            valid: len,
            size: 0,
            stream: Stream::chain(high | u32::from(u16_at(&entry, 26))),
            modified: time(u16_at(&entry, 24), u16_at(&entry, 22), UtcOffset::local()),
            places: Vec::new(),
            raw: [entry, [0; 32]],
        }));
    }
}

fn put(entry: &mut [u8; 32], at: usize, value: u16) {
    entry[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

/// Of a file or directory that is empty, without a name.
pub fn create(is_dir: bool, now: SystemTime) -> Raw {
    let mut entry = [0; 32];
    entry[11] = if is_dir { DIRECTORY } else { ARCHIVE };
    let (date, time) = stamp(now, UtcOffset::local());
    for (at, value) in [(14, time), (16, date), (18, date), (22, time), (24, date)] {
        put(&mut entry, at, value);
    }
    [entry, [0; 32]]
}

pub fn fill(entry: &mut [u8; 32], fields: &Fields) {
    if let Some(modified) = fields.modified {
        let (date, time) = stamp(modified, UtcOffset::local());
        for (at, value) in [(18, date), (22, time), (24, date)] {
            put(entry, at, value);
        }
        entry[11] |= ARCHIVE;
    }
    put(entry, 20, (fields.first >> 16) as u16);
    put(entry, 26, fields.first as u16);
    entry[28..].copy_from_slice(&(fields.len as u32).to_le_bytes());
}

/// Has all that `from` has but its name.
pub fn replace(entry: &mut [u8; 32], from: &[u8; 32]) {
    entry[11] = from[11];
    entry[13..].copy_from_slice(&from[13..]);
}

/// `.` and `..` of a directory at the cluster `own` below that at `parent`,
/// which is 0 for the root.
pub fn dots(own: u32, parent: u32, now: SystemTime) -> Raw {
    [(b".          ", own), (b"..         ", parent)].map(|(name, first)| {
        let mut entry = create(true, now)[0];
        entry[..11].copy_from_slice(name);
        fill(&mut entry, &Fields { first, len: 0, valid: 0, is_contiguous: false, modified: None });
        entry
    })
}

/// The entries of `raw` by its name, the short one last.
pub fn pack(name: &[u16], short: &[u8; 11], needs_long: bool, raw: &Raw) -> Vec<[u8; 32]> {
    let mut out = Vec::new();
    let parts = if needs_long { name.len().div_ceil(PART) } else { 0 };
    for index in (0..parts).rev() {
        let mut entry = [0xff; 32];
        entry[0] = (index + 1) as u8 | if index + 1 == parts { LAST_PART } else { 0 };
        entry[11..14].copy_from_slice(&[LONG_NAME, 0, checksum(short)]);
        put(&mut entry, 26, 0);
        let rest = name[index * PART..].iter().copied().chain([0]);
        for (at, unit) in (1..11).chain(14..26).chain(28..32).step_by(2).zip(rest) {
            put(&mut entry, at, unit);
        }
        out.push(entry);
    }
    let mut entry = raw[0];
    entry[..11].copy_from_slice(short);
    entry[12] &= !(LOWER_BASE | LOWER_EXTENSION);
    out.push(entry);
    out
}

/// A short name for `name` that nothing in `dir` has, and whether it needs a
/// long one, too.
pub async fn shorten(name: &str, dir: &Stream, geometry: &Geometry, storage: &mut Storage) -> Result<([u8; 11], bool)> {
    let mut basis = basis(name);
    let mut entry = [0; 32];
    entry[..11].copy_from_slice(&basis);
    let mut shown = Vec::new();
    short_name(&entry, &mut shown, false);
    if name.encode_utf16().eq(shown) {
        return Ok((basis, false));
    }
    let len = basis[..8].iter().position(|byte| *byte == b' ').unwrap_or(8);
    let hash = name.bytes().fold(0x811c_9dc5, |hash: u32, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    for round in 0..=u16::MAX {
        // With many names of the same start, most of it comes from the name.
        let mut start = len.min(6);
        if round > 0 {
            start = len.min(2);
            let mut rest = (hash ^ hash >> 16) as u16 ^ (round - 1);
            for digit in &mut basis[start..start + 4] {
                *digit = b"0123456789ABCDEF"[usize::from(rest >> 12)];
                rest <<= 4;
            }
            start += 4;
        }
        basis[start] = b'~';
        basis[start + 1..8].fill(b' ');
        let mut taken = 0u16;
        let mut entries = Entries::new(dir.clone());
        while let Some(item) = next(&mut entries, geometry, storage).await? {
            let digit = item.raw[0][start + 1];
            let mut other = basis;
            other[start + 1] = digit;
            if digit.is_ascii_digit() && item.raw[0][..11] == other {
                taken |= 1 << (digit - b'0');
            }
        }
        if let Some(free) = (1..10).find(|digit| taken & 1 << digit == 0) {
            basis[start + 1] = b'0' + free;
            return Ok((basis, true));
        }
    }
    Err(crate::Error::AlreadyExists)
}

/// As much of `name` as a short name can have.
fn basis(name: &str) -> [u8; 11] {
    let (base, extension) = name.rsplit_once('.').filter(|(base, _)| !base.is_empty()).unwrap_or((name, ""));
    let mut out = [b' '; 11];
    let (first, last) = out.split_at_mut(8);
    for (field, text) in [(first, base), (last, extension)] {
        for (to, c) in field.iter_mut().zip(text.chars().filter(|c| !matches!(c, ' ' | '.'))) {
            let is_kept = c.is_ascii_alphanumeric() || "!#$%&'()-@^_`{}~".contains(c);
            *to = if is_kept { c.to_ascii_uppercase() as u8 } else { b'_' };
        }
    }
    if out[0] == b' ' {
        out[0] = b'_';
    }
    out
}

/// The date and the time, to two seconds.
pub fn stamp(time: SystemTime, offset: UtcOffset) -> (u16, u16) {
    let time = time.date_time(offset);
    let date = (time.year.clamp(1980, 2107) - 1980) << 9 | u16::from(time.month) << 5 | u16::from(time.day);
    (date, u16::from(time.hour) << 11 | u16::from(time.minute) << 5 | u16::from(time.second / 2))
}

/// `None` if there is no such date, as when none was stored.
pub fn time(date: u16, time: u16, offset: UtcOffset) -> Option<SystemTime> {
    let time = DateTime {
        year: 1980 + (date >> 9),
        month: (date >> 5 & 0xf) as u8,
        day: (date & 0x1f) as u8,
        hour: (time >> 11) as u8,
        minute: (time >> 5 & 0x3f) as u8,
        second: (time & 0x1f) as u8 * 2,
    };
    time.to_system_time(offset)
}
