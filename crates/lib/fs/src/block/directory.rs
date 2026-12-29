/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Directories, whichever format their entries have.
 */

use alloc::vec::Vec;
use core::char::{REPLACEMENT_CHARACTER, decode_utf16};

use devkit::time::{DateTime, SystemTime, UtcOffset};

use super::cluster::{Geometry, Stream};
use super::exfat::{self, Tables};
use super::space::Space;
use super::storage::Storage;
use super::{Format, fat};
use crate::{Error, FileType, Metadata, Result};

const DELETED: u8 = 0xe5;
const IN_USE: u8 = 0x80;

/// The entry of FAT, or the first two of a set of exFAT.
pub type Raw = [[u8; 32]; 2];

/// What a directory tells of a file or a directory.
pub struct Item {
    pub is_dir: bool,
    pub is_read_only: bool,
    pub len: u64,
    /// The bytes from here to `len` are 0, whatever the medium has.
    pub valid: u64,
    /// What exFAT has as the length, also of directories.
    pub size: u64,
    pub stream: Stream,
    pub modified: Option<SystemTime>,
    /// Where its entries are, none for the root.
    pub places: Vec<u64>,
    pub raw: Raw,
}

impl Item {
    pub fn root(stream: Stream) -> Self {
        Self {
            is_dir: true,
            is_read_only: false,
            len: 0,
            valid: 0,
            size: 0,
            stream,
            modified: None,
            places: Vec::new(),
            raw: [[0; 32]; 2],
        }
    }

    pub fn metadata(&self) -> Metadata {
        Metadata::new(if self.is_dir { FileType::Directory } else { FileType::File }, self.len, self.modified)
    }

    /// The entry without which the others are nothing, `None` for the root.
    pub fn primary(&self, format: Format) -> Option<u64> {
        primary(&self.places, format)
    }
}

pub fn primary(places: &[u64], format: Format) -> Option<u64> {
    if format == Format::ExFat { places.first() } else { places.last() }.copied()
}

/// What changes in the entries of a file as it is written.
pub struct Fields {
    pub first: u32,
    pub len: u64,
    pub valid: u64,
    pub is_contiguous: bool,
    /// `None` to leave it.
    pub modified: Option<SystemTime>,
}

/// The first time that the formats have, while the time is not known.
pub fn now() -> SystemTime {
    let first = DateTime { year: 1980, month: 1, day: 1, hour: 0, minute: 0, second: 0 };
    let first = first.to_system_time(UtcOffset::local()).unwrap_or(SystemTime::from_unix(0));
    SystemTime::now().unwrap_or(first).max(first)
}

/// Reads the entries of a directory. After `next`, the names and the places
/// are those of the item that it returned.
pub struct Entries {
    stream: Stream,
    pub position: u64,
    /// Where the entry is that was read last.
    pub place: u64,
    pub places: Vec<u64>,
    /// In UTF-16.
    pub name: Vec<u16>,
    /// The other name, if there is one.
    pub short: Vec<u16>,
}

impl Entries {
    pub fn new(stream: Stream) -> Self {
        Self { stream, position: 0, place: 0, places: Vec::new(), name: Vec::new(), short: Vec::new() }
    }

    /// `false` at the end of the directory.
    pub async fn read(&mut self, geometry: &Geometry, storage: &mut Storage, entry: &mut [u8; 32]) -> Result<bool> {
        let Some((offset, _)) = self.stream.locate(geometry, storage, self.position, 32).await? else {
            return Ok(false);
        };
        storage.copy(offset, entry).await?;
        self.place = offset;
        Ok(true)
    }

    pub async fn next(&mut self, geometry: &Geometry, storage: &mut Storage) -> Result<Option<Item>> {
        match geometry.format {
            Format::ExFat => exfat::next(self, geometry, storage).await,
            _ => fat::next(self, geometry, storage).await,
        }
    }

    pub fn is_named(&self, name: &str) -> bool {
        let is = |units: &[u16]| decode(units).map(fold).eq(name.chars().map(fold));
        is(&self.name) || !self.short.is_empty() && is(&self.short)
    }
}

pub fn decode(units: &[u16]) -> impl Iterator<Item = char> {
    decode_utf16(units.iter().copied()).map(|c| c.unwrap_or(REPLACEMENT_CHARACTER))
}

/// The same for the upper and the lower case of a letter.
fn fold(c: char) -> char {
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(upper), None) => upper,
        _ => c,
    }
}

/// What is called `name` in the directory, and whether that is how it spells it.
pub async fn find(
    dir: &Stream,
    name: &str,
    geometry: &Geometry,
    storage: &mut Storage,
) -> Result<Option<(Item, bool)>> {
    let mut entries = Entries::new(dir.clone());
    while let Some(mut item) = entries.next(geometry, storage).await? {
        if entries.is_named(name) {
            item.places = core::mem::take(&mut entries.places);
            return Ok(Some((item, decode(&entries.name).eq(name.chars()))));
        }
    }
    Ok(None)
}

/// Whether `name` may be that of a new file.
pub fn check_name(name: &str) -> Result<()> {
    let is_allowed = |c: char| c >= ' ' && !"\"*/:<>?\\|\x7f".contains(c);
    let len = name.encode_utf16().count();
    if !(1..=255).contains(&len) || !name.chars().all(is_allowed) || name.ends_with([' ', '.']) {
        return Err(Error::InvalidFilename);
    }
    Ok(())
}

/// Adds `raw` to `dir` by a name that it does not have. If dropped, it is not
/// there. Returns where its entries are.
pub async fn add(
    dir: &mut Item,
    name: &str,
    raw: &Raw,
    geometry: &Geometry,
    storage: &mut Storage,
    space: &mut Space,
    tables: Option<&mut Tables>,
) -> Result<Vec<u64>> {
    let units: Vec<u16> = name.encode_utf16().collect();
    let entries = match tables {
        Some(tables) => exfat::pack(&units, tables.hash(&units, geometry, storage).await?, raw),
        None => {
            let (short, needs_long) = fat::shorten(name, &dir.stream, geometry, storage).await?;
            fat::pack(&units, &short, needs_long, raw)
        }
    };
    let (places, skipped_end) = make_room(dir, entries.len(), geometry, storage, space).await?;
    // The primary one comes last.
    let split = if geometry.format == Format::ExFat { 1 } else { 0 };
    for index in (split..entries.len()).chain(0..split) {
        storage.update(places[index], |bytes| *bytes = entries[index]).await?;
    }
    // Until this, the directory ends before the new entries.
    if let Some(place) = skipped_end {
        storage.update(place, |[first]: &mut [u8; 1]| *first = exfat::UNUSED).await?;
    }
    Ok(places)
}

/// Returns where `count` entries can go, and the end of the directory if that
/// is before them.
async fn make_room(
    dir: &mut Item,
    count: usize,
    geometry: &Geometry,
    storage: &mut Storage,
    space: &mut Space,
) -> Result<(Vec<u64>, Option<u64>)> {
    let is_exfat = geometry.format == Format::ExFat;
    let limit = if is_exfat { 256 << 20 } else { 65_536 * 32 };
    let block = storage.block_size() as u64;
    let mut places = Vec::new();
    let mut skipped_end = None;
    let (mut position, mut is_past_end) = (0, false);
    while places.len() < count {
        if position >= limit {
            return Err(Error::StorageFull);
        }
        let Some((place, _)) = dir.stream.locate(geometry, storage, position, 32).await? else {
            space.extend(geometry, storage, &mut dir.stream, true).await?;
            is_past_end = true;
            continue;
        };
        let first = if is_past_end { 0 } else { storage.page(place).await?[0] };
        is_past_end |= first == 0;
        // The first two share a checksum, so they have to change in one block.
        if is_exfat && places.is_empty() && (place + 32).is_multiple_of(block) {
            skipped_end = is_past_end.then_some(place);
        } else if is_past_end || if is_exfat { first & IN_USE == 0 } else { first == DELETED } {
            places.push(place);
        } else {
            places.clear();
        }
        position += 32;
    }
    // What follows the last entry need not be zeros.
    if is_past_end
        && let Some((place, _)) = dir.stream.locate(geometry, storage, position, 32).await?
        && storage.page(place).await?[0] != 0
    {
        storage.update(place, |[first]: &mut [u8; 1]| *first = 0).await?;
    }
    if is_exfat && !dir.places.is_empty() && position > dir.size {
        let (count, _) = dir.stream.tail(geometry, storage).await?.unwrap_or_default();
        dir.size = u64::from(count) << geometry.cluster_shift;
        let fields = Fields {
            first: dir.stream.first(),
            len: dir.size,
            valid: dir.size,
            is_contiguous: matches!(dir.stream, Stream::Contiguous { .. }),
            modified: None,
        };
        exfat::update(storage, &dir.places, |raw| exfat::fill(raw, &fields)).await?;
        exfat::fill(&mut dir.raw, &fields);
    }
    Ok((places, skipped_end))
}

/// Changes the entries at `places`.
pub async fn update(geometry: &Geometry, storage: &mut Storage, places: &[u64], change: impl FnOnce(&mut Raw)) -> Result<()> {
    if geometry.format == Format::ExFat {
        return exfat::update(storage, places, change).await;
    }
    let place = places.last().ok_or(Error::InvalidData)?;
    let change = |entry: &mut [u8; 32]| {
        let mut raw = [*entry, [0; 32]];
        change(&mut raw);
        *entry = raw[0];
    };
    storage.update(*place, change).await
}

pub fn create(format: Format, is_dir: bool) -> Raw {
    if format == Format::ExFat { exfat::create(is_dir, now()) } else { fat::create(is_dir, now()) }
}

pub fn fill(format: Format, raw: &mut Raw, fields: &Fields) {
    if format == Format::ExFat { exfat::fill(raw, fields) } else { fat::fill(&mut raw[0], fields) }
}

/// Gives `raw` all that `from` has but its name.
pub fn replace(format: Format, raw: &mut Raw, from: &Raw) {
    if format == Format::ExFat { exfat::replace(raw, from) } else { fat::replace(&mut raw[0], &from[0]) }
}

/// Takes the entry at `place` away. The primary one of an item is to go first.
pub async fn remove(geometry: &Geometry, storage: &mut Storage, place: u64) -> Result<()> {
    let is_exfat = geometry.format == Format::ExFat;
    storage.update(place, |[first]: &mut [u8; 1]| *first = if is_exfat { *first & !IN_USE } else { DELETED }).await
}
