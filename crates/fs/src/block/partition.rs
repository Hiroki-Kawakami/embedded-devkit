/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where volumes may start: a medium that is all one, an MBR or a GPT.
 */

use alloc::vec;
use alloc::vec::Vec;

use super::storage::Storage;
use crate::Result;

const GPT: u8 = 0xee;
const MAX_ENTRIES: u32 = 128;

/// In bytes, in the order of the tables.
pub async fn starts(storage: &mut Storage) -> Result<Vec<u64>> {
    let mut starts = vec![0];
    let mut mbr = [0; 512];
    storage.copy(0, &mut mbr).await?;
    if mbr[510..] != [0x55, 0xaa] {
        return Ok(starts);
    }
    let block = storage.block_size() as u64;
    for entry in mbr[446..510].as_chunks::<16>().0 {
        match entry[4] {
            0 => {}
            GPT => gpt(storage, &mut starts).await?,
            _ => starts.push(u64::from(super::u32_at(entry, 8)) * block),
        }
    }
    Ok(starts)
}

async fn gpt(storage: &mut Storage, starts: &mut Vec<u64>) -> Result<()> {
    let block = storage.block_size() as u64;
    let mut header = [0; 92];
    storage.copy(block, &mut header).await?;
    let (count, size) = (super::u32_at(&header, 80), super::u32_at(&header, 84));
    if &header[..8] != b"EFI PART" || size < 128 {
        return Ok(());
    }
    let table = super::u64_at(&header, 72).saturating_mul(block);
    for index in 0..count.min(MAX_ENTRIES) {
        let mut entry = [0; 40];
        let offset = table.saturating_add(u64::from(index) * u64::from(size));
        if offset >= storage.len() {
            break;
        }
        storage.copy(offset, &mut entry).await?;
        if entry[..16] != [0; 16] {
            starts.push(super::u64_at(&entry, 32).saturating_mul(block));
        }
    }
    Ok(())
}
