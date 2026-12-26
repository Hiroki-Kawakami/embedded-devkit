/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The partitions of the flash, from the table stored in it. See
 * docs/partitions.md.
 */

use alloc::vec::Vec;

use crate::hal::flash::{self, Mapping, SharedFlash};
use crate::hal::{Error, Result};
use crate::sync::OnceLock;

pub const TABLE_SIZE: usize = 0x1000;
pub const NAME_SIZE: usize = 16;

const MAGIC: u32 = u32::from_le_bytes(*b"DKPT");
const HEADER_SIZE: usize = 16;
const ENTRY_SIZE: usize = 32;
const MAX_ENTRIES: usize = (TABLE_SIZE - HEADER_SIZE) / ENTRY_SIZE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    App,
    Data,
    /// Data in the format of `devkit_nvs`.
    Nvs,
    /// Resources made at build time.
    Resources,
    /// One that the project defines, 0x80 or more.
    Custom(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Partition {
    name: [u8; NAME_SIZE],
    kind: Kind,
    offset: u32,
    size: u32,
}

impl Partition {
    /// Empty if the table is damaged, and on the host.
    pub fn all() -> &'static [Partition] {
        static ALL: OnceLock<Vec<Partition>> = OnceLock::new();
        ALL.get_or_init(|| match Table::stored() {
            Some(table) => table.iter().collect(),
            None => {
                crate::error!("the partition table is damaged");
                Vec::new()
            }
        })
    }

    pub fn find(name: &str) -> Option<&'static Partition> {
        Self::all().iter().find(|p| p.name() == name)
    }

    pub fn name(&self) -> &str {
        let len = self.name.iter().position(|&b| b == 0).unwrap_or(NAME_SIZE);
        // `Table::parse` checked it.
        unsafe { core::str::from_utf8_unchecked(&self.name[..len]) }
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// From the start of the flash.
    pub fn offset(&self) -> usize {
        self.offset as usize
    }

    pub fn size(&self) -> usize {
        self.size as usize
    }

    /// Of the boot flash.
    pub fn erase_size(&self) -> usize {
        flash::boot().map_or(0, |f| f.erase_size())
    }

    pub async fn read(&self, offset: usize, buf: &mut [u8]) -> Result<()> {
        flash()?.read(self.at(offset, buf.len())?, buf).await
    }

    /// Clears the bits that are 0 in `data`. Erasing sets them.
    pub async fn write(&self, offset: usize, data: &[u8]) -> Result<()> {
        flash()?.write(self.at(offset, data.len())?, data).await
    }

    /// `offset` and `len` are multiples of `erase_size`.
    pub async fn erase(&self, offset: usize, len: usize) -> Result<()> {
        flash()?.erase(self.at(offset, len)?, len).await
    }

    pub fn map(&self, offset: usize, len: usize) -> Result<Mapping<'static>> {
        flash()?.map(self.at(offset, len)?, len)
    }

    /// Where `len` bytes at `offset` are in the flash.
    fn at(&self, offset: usize, len: usize) -> Result<usize> {
        match offset.checked_add(len) {
            Some(end) if end <= self.size() => Ok(self.offset() + offset),
            _ => Err(Error::InvalidArgument),
        }
    }
}

fn flash() -> Result<&'static SharedFlash> {
    flash::boot().ok_or(Error::Unsupported)
}

/// A partition table as it is stored.
#[derive(Clone, Copy)]
pub struct Table<'a> {
    entries: &'a [u8],
}

impl<'a> Table<'a> {
    /// The table in the flash, which has to be readable at its address. None if
    /// it is damaged.
    #[cfg(target_os = "none")]
    pub fn stored() -> Option<Table<'static>> {
        unsafe extern "C" {
            static __devkit_partition_table: [u8; TABLE_SIZE];
        }
        Table::parse(unsafe { &__devkit_partition_table })
    }

    #[cfg(not(target_os = "none"))]
    fn stored() -> Option<Table<'static>> {
        Some(Table { entries: &[] })
    }

    /// None if `bytes` do not start with a valid table.
    pub fn parse(bytes: &'a [u8]) -> Option<Self> {
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        if bytes.len() < HEADER_SIZE || word(0) != MAGIC {
            return None;
        }
        let count = word(4) as usize;
        if count > MAX_ENTRIES || bytes.len() < HEADER_SIZE + count * ENTRY_SIZE {
            return None;
        }
        let entries = &bytes[HEADER_SIZE..HEADER_SIZE + count * ENTRY_SIZE];
        if crc32(crc32(!0, &bytes[..12]), entries) != !word(12) {
            return None;
        }
        let table = Table { entries };
        if (0..count).any(|i| table.entry(i).is_none()) {
            return None;
        }
        Some(table)
    }

    pub fn iter(&self) -> impl Iterator<Item = Partition> + 'a {
        let table = *self;
        (0..self.entries.len() / ENTRY_SIZE).filter_map(move |i| table.entry(i))
    }

    fn entry(&self, index: usize) -> Option<Partition> {
        let bytes = &self.entries[index * ENTRY_SIZE..][..ENTRY_SIZE];
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let name: [u8; NAME_SIZE] = bytes[..NAME_SIZE].try_into().unwrap();
        let len = name.iter().position(|&b| b == 0).unwrap_or(NAME_SIZE);
        if len == 0 || name[len..].iter().any(|&b| b != 0) || core::str::from_utf8(&name[..len]).is_err() {
            return None;
        }
        let kind = match bytes[24] {
            0 => Kind::App,
            1 => Kind::Data,
            2 => Kind::Nvs,
            3 => Kind::Resources,
            kind @ 0x80.. => Kind::Custom(kind),
            _ => return None,
        };
        Some(Partition { name, kind, offset: word(16), size: word(20) })
    }
}

/// CRC-32 as zlib's, without the final inversion.
fn crc32(mut crc: u32, bytes: &[u8]) -> u32 {
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = crc >> 1 ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    crc
}

#[cfg(test)]
mod tests;
