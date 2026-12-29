/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * exFAT, by Microsoft's exFAT file system specification.
 */

use alloc::vec;
use alloc::vec::Vec;

use devkit::time::{Duration, SystemTime, UtcOffset};

use super::cluster::{Geometry, Stream};
use super::directory::{Entries, Fields, Item, Raw};
use super::storage::Storage;
use super::{Format, fat, u16_at, u32_at, u64_at};
use crate::{Error, Result};

const IN_USE: u8 = 0x80;
const SECONDARY: u8 = 0xc0;
const BITMAP: u8 = 0x81;
const UPCASE: u8 = 0x82;
const FILE: u8 = 0x85;
const STREAM: u8 = 0xc0;
const NAME: u8 = 0xc1;

const READ_ONLY: u16 = 0x01;
const DIRECTORY: u16 = 0x10;
const ARCHIVE: u16 = 0x20;
const CAN_ALLOCATE: u8 = 0x01;
const NO_FAT_CHAIN: u8 = 0x02;
const NAME_PART: usize = 15;
/// The type of an entry that is free, but not the end of the directory.
pub const UNUSED: u8 = FILE & !IN_USE;

/// Where the flags of the volume are, and the one of a volume that is changing.
pub const FLAGS: u64 = 106;
pub const FLAG_DIRTY: u8 = 0x02;

/// The volume and its root directory. `None` if `boot` is not of this format.
pub fn parse(boot: &[u8; 512], storage: &Storage) -> Option<(Geometry, Stream)> {
    if &boot[3..11] != b"EXFAT   " || boot[11..64] != [0; 53] || boot[510..] != [0x55, 0xaa] {
        return None;
    }
    let (sector_shift, cluster_shift) = (u32::from(boot[108]), u32::from(boot[108]) + u32::from(boot[109]));
    if !(9..=12).contains(&sector_shift) || 1 << sector_shift < storage.block_size() || cluster_shift > 25 {
        return None;
    }
    let bytes = |at| u64::from(u32_at(boot, at)) << sector_shift;
    let (table_len, data, clusters) = (bytes(84), bytes(88), u32_at(boot, 92));
    let end = data + (u64::from(clusters) << cluster_shift);
    if clusters == 0 || clusters > 0xffff_fff5 || end > storage.len() || (u64::from(clusters) + 2) * 4 > table_len {
        return None;
    }
    let second = u16_at(boot, FLAGS as usize) & 1 != 0 && boot[110] == 2;
    let geometry = Geometry {
        format: Format::ExFat,
        table: bytes(80) + if second { table_len } else { 0 },
        data,
        cluster_shift,
        clusters,
        info: None,
        // Two tables are for transactions.
        is_writable: boot[110] == 1,
    };
    Some((geometry, Stream::chain(u32_at(boot, 96))))
}

/// Goes on from `sum` with an entry of a set, `is_first` or not.
fn checksum(sum: u16, entry: &[u8; 32], is_first: bool) -> u16 {
    let covered = entry.iter().enumerate().filter(|(i, _)| !is_first || !matches!(i, 2 | 3));
    covered.fold(sum, |sum, (_, byte)| sum.rotate_right(1).wrapping_add((*byte).into()))
}

fn seal(entries: &mut [[u8; 32]]) {
    let sum = entries.iter().enumerate().fold(0, |sum, (i, entry)| checksum(sum, entry, i == 0));
    entries[0][2..4].copy_from_slice(&sum.to_le_bytes());
}

pub async fn next(entries: &mut Entries, geometry: &Geometry, storage: &mut Storage) -> Result<Option<Item>> {
    'sets: loop {
        let mut file = [0; 32];
        if !entries.read(geometry, storage, &mut file).await? || file[0] == 0 {
            return Ok(None);
        }
        entries.position += 32;
        if file[0] != FILE {
            continue;
        }
        entries.name.clear();
        entries.places.clear();
        entries.places.push(entries.place);
        let mut sum = checksum(0, &file, true);
        let mut stream = None;
        for index in 0..file[1] {
            let mut entry = [0; 32];
            if !entries.read(geometry, storage, &mut entry).await? {
                return Ok(None);
            }
            // The set is cut off, and this may start another one.
            if entry[0] & SECONDARY != SECONDARY {
                continue 'sets;
            }
            entries.position += 32;
            entries.places.push(entries.place);
            sum = checksum(sum, &entry, false);
            match (index, entry[0]) {
                (0, STREAM) => stream = Some(entry),
                (1.., NAME) => entries.name.extend((0..NAME_PART).map(|i| u16_at(&entry, 2 + i * 2))),
                _ => {}
            }
        }
        let Some(stream) = stream else { continue };
        let name_len = usize::from(stream[3]);
        if sum != u16_at(&file, 2) || name_len == 0 || entries.name.len() < name_len {
            continue;
        }
        entries.name.truncate(name_len);
        return item(geometry, file, stream).map(Some);
    }
}

fn item(geometry: &Geometry, file: [u8; 32], stream: [u8; 32]) -> Result<Item> {
    let attributes = u16_at(&file, 4);
    let is_dir = attributes & DIRECTORY != 0;
    let (first, len) = (u32_at(&stream, 20), u64_at(&stream, 24));
    let valid = u64_at(&stream, 8).min(len);
    let data = if len == 0 && first == 0 {
        Stream::Contiguous { first: 0, len: 0 }
    } else if stream[1] & NO_FAT_CHAIN != 0 && len > 0 {
        let clusters = len.div_ceil(geometry.cluster_len());
        if first < 2 || clusters > geometry.clusters.into() || u64::from(first - 2) + clusters > geometry.clusters.into() {
            devkit::error!("a file has {clusters} clusters from {first} on, of {}", geometry.clusters);
            return Err(Error::InvalidData);
        }
        Stream::Contiguous { first, len: clusters << geometry.cluster_shift }
    } else {
        Stream::chain(first)
    };
    let stamp = u32_at(&file, 12);
    let modified = fat::time((stamp >> 16) as u16, stamp as u16, offset(file[23]));
    Ok(Item {
        is_dir,
        is_read_only: attributes & READ_ONLY != 0,
        len: if is_dir { 0 } else { len },
        valid,
        size: len,
        stream: data,
        modified: modified.map(|time| add_hundredths(time, file[21])),
        places: Vec::new(),
        raw: [file, stream],
    })
}

/// In quarters of an hour, or that of the device's place if there is none.
fn offset(byte: u8) -> UtcOffset {
    let quarters = i32::from((byte << 1) as i8 >> 1);
    let stored = if byte & 0x80 != 0 { UtcOffset::from_minutes(quarters * 15) } else { None };
    stored.unwrap_or_else(UtcOffset::local)
}

fn add_hundredths(time: SystemTime, hundredths: u8) -> SystemTime {
    time + Duration::from_millis(u64::from(hundredths.min(199)) * 10)
}

/// The time to two seconds, the hundredths after it and the offset.
fn stamp(time: SystemTime) -> ([u8; 4], u8, u8) {
    let local = UtcOffset::local();
    let quarters = local.minutes().div_euclid(15);
    let offset = UtcOffset::from_minutes(quarters * 15).unwrap_or(local);
    let (date, clock) = fat::stamp(time, offset);
    let hundredths = if time.date_time(offset).second % 2 == 1 { 100 } else { 0 };
    ((u32::from(date) << 16 | u32::from(clock)).to_le_bytes(), hundredths, IN_USE | quarters as u8 & 0x7f)
}

/// Of a file or directory that is empty, without a name.
pub fn create(is_dir: bool, now: SystemTime) -> Raw {
    let (mut file, mut stream) = ([0; 32], [0; 32]);
    file[0] = FILE;
    file[4..6].copy_from_slice(&if is_dir { DIRECTORY } else { ARCHIVE }.to_le_bytes());
    let (time, hundredths, offset) = stamp(now);
    for at in [8, 12, 16] {
        file[at..at + 4].copy_from_slice(&time);
    }
    file[20..25].copy_from_slice(&[hundredths, hundredths, offset, offset, offset]);
    stream[..2].copy_from_slice(&[STREAM, CAN_ALLOCATE]);
    [file, stream]
}

pub fn fill([file, stream]: &mut Raw, fields: &Fields) {
    if let Some(modified) = fields.modified {
        let (time, hundredths, offset) = stamp(modified);
        file[12..16].copy_from_slice(&time);
        file[16..20].copy_from_slice(&time);
        file[21] = hundredths;
        file[23..25].copy_from_slice(&[offset, offset]);
        file[4] |= ARCHIVE as u8;
    }
    stream[1] = CAN_ALLOCATE | if fields.is_contiguous && fields.first != 0 { NO_FAT_CHAIN } else { 0 };
    stream[8..16].copy_from_slice(&fields.valid.to_le_bytes());
    stream[20..24].copy_from_slice(&fields.first.to_le_bytes());
    stream[24..32].copy_from_slice(&fields.len.to_le_bytes());
}

/// Has all that `from` has but its name.
pub fn replace([file, stream]: &mut Raw, from: &Raw) {
    file[4..].copy_from_slice(&from[0][4..]);
    stream[1] = from[1][1];
    stream[8..].copy_from_slice(&from[1][8..]);
}

/// Changes the first two entries of the set at `places`.
pub async fn update(storage: &mut Storage, places: &[u64], change: impl FnOnce(&mut Raw)) -> Result<()> {
    let mut entries = vec![[0; 32]; places.len()];
    for (entry, place) in entries.iter_mut().zip(places) {
        storage.copy(*place, entry).await?;
    }
    let ([raw, ..], &[first, second, ..]) = (entries.as_chunks_mut::<2>().0, places) else {
        return Err(Error::InvalidData);
    };
    change(raw);
    seal(&mut entries);
    let (file, stream) = (entries[0], entries[1]);
    if second == first + 32 {
        let change = |bytes: &mut [u8; 64]| {
            bytes[..32].copy_from_slice(&file);
            bytes[32..].copy_from_slice(&stream);
        };
        storage.update(first, change).await
    } else {
        storage.update(second, |bytes| *bytes = stream).await?;
        storage.update(first, |bytes| *bytes = file).await
    }
}

/// The entries of `raw` by its name, the first one of the set first.
pub fn pack(name: &[u16], hash: u16, raw: &Raw) -> Vec<[u8; 32]> {
    let mut out = raw.to_vec();
    out[0][1] = 1 + name.len().div_ceil(NAME_PART) as u8;
    out[1][3] = name.len() as u8;
    out[1][4..6].copy_from_slice(&hash.to_le_bytes());
    for part in name.chunks(NAME_PART) {
        let mut entry = [0; 32];
        entry[0] = NAME;
        for (to, unit) in entry[2..].as_chunks_mut::<2>().0.iter_mut().zip(part) {
            *to = unit.to_le_bytes();
        }
        out.push(entry);
    }
    seal(&mut out);
    out
}

/// What the root directory tells of the volume.
pub struct Tables {
    pub bitmap: Stream,
    upcase: Stream,
    upcase_len: u64,
}

pub async fn tables(root: &Stream, geometry: &Geometry, storage: &mut Storage) -> Result<Tables> {
    let mut entries = Entries::new(root.clone());
    let (mut bitmap, mut upcase) = (None, None);
    let mut entry = [0; 32];
    while entries.read(geometry, storage, &mut entry).await? && entry[0] != 0 {
        entries.position += 32;
        let (stream, len) = (Stream::chain(u32_at(&entry, 20)), u64_at(&entry, 24));
        match entry[0] {
            BITMAP if len >= u64::from(geometry.clusters).div_ceil(8) => bitmap = Some(stream),
            UPCASE => upcase = Some((stream, len)),
            _ => {}
        }
    }
    let (Some(bitmap), Some((upcase, upcase_len))) = (bitmap, upcase) else {
        devkit::error!("the volume has no allocation bitmap or no up-case table");
        return Err(Error::InvalidData);
    };
    Ok(Tables { bitmap, upcase, upcase_len })
}

impl Tables {
    pub async fn hash(&mut self, name: &[u16], geometry: &Geometry, storage: &mut Storage) -> Result<u16> {
        let ascii = |unit: u16| u8::try_from(unit).map_or(unit, |byte| byte.to_ascii_uppercase().into());
        let mut upper: Vec<u16> = name.iter().map(|unit| ascii(*unit)).collect();
        if name.iter().any(|unit| *unit >= 0x80) {
            self.raise(name, &mut upper, geometry, storage).await?;
        }
        let bytes = upper.iter().flat_map(|unit| unit.to_le_bytes());
        Ok(bytes.fold(0, |hash: u16, byte| hash.rotate_right(1).wrapping_add(byte.into())))
    }

    /// Looks up the units of `name` past ASCII in the table, where 0xffff and
    /// a number stand for as many units that stay the same.
    async fn raise(&mut self, name: &[u16], upper: &mut [u16], geometry: &Geometry, storage: &mut Storage) -> Result<()> {
        let (mut position, mut index, mut skips) = (0, 0u32, false);
        while position + 1 < self.upcase_len && index <= 0xffff {
            let place = self.upcase.locate(geometry, storage, position, 2).await?;
            let (offset, run) = place.ok_or(Error::InvalidData)?;
            let bytes = storage.page(offset).await?;
            let len = (bytes.len() as u64).min(run).min(self.upcase_len - position) as usize;
            let units = bytes[..len].as_chunks::<2>().0;
            for unit in units {
                let unit = u16::from_le_bytes(*unit);
                if core::mem::take(&mut skips) {
                    index += u32::from(unit);
                } else if unit == 0xffff {
                    skips = true;
                } else {
                    for (to, _) in upper.iter_mut().zip(name).filter(|(_, from)| **from >= 0x80 && u32::from(**from) == index) {
                        *to = unit;
                    }
                    index += 1;
                }
            }
            position += (units.len() * 2).max(2) as u64;
        }
        Ok(())
    }
}
