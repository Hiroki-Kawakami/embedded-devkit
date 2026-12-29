/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A card that is a file with its blocks one after another.
 */

use std::collections::HashMap;
use std::fs::{File, OpenOptions, TryLockError};
use std::ops::Range;
use std::os::unix::fs::FileExt;
use std::path::Path;

use super::protocol::BLOCK;
use super::{Access, Card};

pub struct Image {
    /// Locked, which ends with it.
    file: File,
    blocks: u64,
    access: Access,
    /// The blocks that were written, if they do not go to the file.
    written: HashMap<u64, [u8; BLOCK]>,
}

impl Image {
    pub fn open(path: &Path, access: Access) -> Result<Self, String> {
        let writes = access == Access::Write;
        let file = OpenOptions::new().read(true).write(writes).open(path).map_err(|e| e.to_string())?;
        let locked = if writes { file.try_lock() } else { file.try_lock_shared() };
        locked.map_err(|error| match error {
            TryLockError::WouldBlock => "another process uses it".into(),
            TryLockError::Error(error) => format!("cannot be locked: {error}"),
        })?;
        let blocks = file.metadata().map_err(|e| e.to_string())?.len() / BLOCK as u64;
        if blocks == 0 {
            return Err(format!("less than a block of {BLOCK} bytes"));
        }
        Ok(Self { file, blocks, access, written: HashMap::new() })
    }

    /// The blocks that `len` bytes from `block` on are.
    fn range(&self, block: u64, len: usize) -> Result<Range<u64>, String> {
        let end = block.checked_add((len / BLOCK) as u64).filter(|end| *end <= self.blocks);
        end.map(|end| block..end).ok_or_else(|| format!("there is no block {block}"))
    }
}

impl Card for Image {
    fn blocks(&self) -> u64 {
        self.blocks
    }

    fn is_read_only(&self) -> bool {
        self.access == Access::ReadOnly
    }

    fn read(&mut self, block: u64, out: &mut [u8]) -> Result<(), String> {
        let range = self.range(block, out.len())?;
        self.file.read_exact_at(out, block * BLOCK as u64).map_err(|e| e.to_string())?;
        if !self.written.is_empty() {
            for (block, out) in range.zip(out.as_chunks_mut().0) {
                if let Some(written) = self.written.get(&block) {
                    *out = *written;
                }
            }
        }
        Ok(())
    }

    fn write(&mut self, block: u64, data: &[u8]) -> Result<(), String> {
        let range = self.range(block, data.len())?;
        match self.access {
            Access::Write => self.file.write_all_at(data, block * BLOCK as u64).map_err(|e| e.to_string()),
            Access::ReadOnly => Err("it is read-only".into()),
            Access::Discard => {
                self.written.extend(range.zip(data.as_chunks().0.iter().copied()));
                Ok(())
            }
        }
    }
}
