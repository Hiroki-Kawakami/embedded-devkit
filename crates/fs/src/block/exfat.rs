/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * exFAT, by Microsoft's exFAT file system specification.
 */

use devkit::time::{Duration, SystemTime, UtcOffset};

use super::cluster::{Geometry, Stream};
use super::storage::Storage;
use super::{Entries, Format, Item, fat, u16_at, u32_at, u64_at};
use crate::{Error, Result};

const IN_USE: u8 = 0x80;
const SECONDARY: u8 = 0xc0;
const FILE: u8 = 0x85;
const STREAM: u8 = 0xc0;
const NAME: u8 = 0xc1;

const DIRECTORY: u16 = 0x10;
const NO_FAT_CHAIN: u8 = 0x02;
const NAME_PART: usize = 15;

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
    let second = u16_at(boot, 106) & 1 != 0 && boot[110] == 2;
    let geometry = Geometry {
        format: Format::ExFat,
        table: bytes(80) + if second { table_len } else { 0 },
        data,
        cluster_shift,
        clusters,
    };
    Some((geometry, Stream::chain(u32_at(boot, 96))))
}

/// Goes on from `sum` with an entry of a set, `is_first` or not.
fn checksum(sum: u16, entry: &[u8; 32], is_first: bool) -> u16 {
    let covered = entry.iter().enumerate().filter(|(i, _)| !is_first || !matches!(i, 2 | 3));
    covered.fold(sum, |sum, (_, byte)| sum.rotate_right(1).wrapping_add((*byte).into()))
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
        let mut sum = checksum(0, &file, true);
        let mut stream = None;
        for index in 0..file[1] {
            let mut entry = [0; 32];
            if !entries.read(geometry, storage, &mut entry).await? {
                return Ok(None);
            }
            // The set is cut off, and this may start another one.
            if entry[0] & SECONDARY != SECONDARY || entry[0] & IN_USE == 0 {
                continue 'sets;
            }
            entries.position += 32;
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
        return item(geometry, &file, &stream).map(Some);
    }
}

fn item(geometry: &Geometry, file: &[u8; 32], stream: &[u8; 32]) -> Result<Item> {
    let is_dir = u16_at(file, 4) & DIRECTORY != 0;
    let (first, len) = (u32_at(stream, 20), u64_at(stream, 24));
    let valid = u64_at(stream, 8).min(len);
    let data = if stream[1] & NO_FAT_CHAIN != 0 && len > 0 {
        let clusters = len.div_ceil(1 << geometry.cluster_shift);
        if first < 2 || u64::from(first - 2) + clusters > geometry.clusters.into() {
            devkit::error!("a file has {clusters} clusters from {first} on, of {}", geometry.clusters);
            return Err(Error::InvalidData);
        }
        Stream::Contiguous { first, len: clusters << geometry.cluster_shift }
    } else {
        Stream::chain(first)
    };
    let stamp = u32_at(file, 12);
    let modified = fat::time((stamp >> 16) as u16, stamp as u16, offset(file[23]));
    Ok(Item {
        is_dir,
        len: if is_dir { 0 } else { len },
        valid,
        stream: data,
        modified: modified.map(|time| add_hundredths(time, file[21])),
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
