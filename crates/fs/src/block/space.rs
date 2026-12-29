/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The clusters that are free: those that the table has as 0, or on exFAT those
 * whose bit is clear in the allocation bitmap.
 */

use core::ops::Range;

use super::cluster::{Geometry, Stream};
use super::storage::Storage;
use super::{Format, u32_at};
use crate::{Error, Result};

const INFO_SIGNATURES: [(usize, u32); 2] = [(0, 0x4161_5252), (484, 0x6141_7272)];
const INFO_COUNT: usize = 488;

pub struct Space {
    pub bitmap: Stream,
    /// Where to look first.
    next: u32,
    is_full: bool,
    /// How many are free, where the volume keeps that.
    count: Option<u32>,
    /// One that is taken, but not part of anything yet.
    spare: Option<u32>,
}

impl Space {
    pub fn new() -> Self {
        Self { bitmap: Stream::chain(0), next: 2, is_full: false, count: None, spare: None }
    }

    pub async fn load(&mut self, geometry: &Geometry, storage: &mut Storage) -> Result<()> {
        let Some(offset) = geometry.info else { return Ok(()) };
        let mut info = [0; 512];
        storage.copy(offset, &mut info).await?;
        if INFO_SIGNATURES.iter().all(|(at, signature)| u32_at(&info, *at) == *signature) {
            self.count = Some(u32_at(&info, INFO_COUNT)).filter(|count| *count <= geometry.clusters);
            self.next = u32_at(&info, INFO_COUNT + 4);
        }
        Ok(())
    }

    /// Gives back what is not used after all, and writes the count.
    pub async fn save(&mut self, geometry: &Geometry, storage: &mut Storage) -> Result<()> {
        if let Some(spare) = self.spare {
            self.release(geometry, storage, spare).await?;
            self.spare = None;
        }
        if let (Some(offset), Some(count)) = (geometry.info, self.count) {
            let next = self.next;
            let change = |bytes: &mut [u8; 8]| {
                bytes[..4].copy_from_slice(&count.to_le_bytes());
                bytes[4..].copy_from_slice(&next.to_le_bytes());
            };
            storage.update(offset + INFO_COUNT as u64, change).await?;
        }
        Ok(())
    }

    /// A cluster that was free, the one at `wish` if it is. It is taken by the
    /// next call, too, until `used`.
    async fn take(&mut self, geometry: &Geometry, storage: &mut Storage, wish: Option<u32>) -> Result<u32> {
        if let Some(spare) = self.spare {
            return Ok(spare);
        }
        if self.is_full {
            return Err(Error::StorageFull);
        }
        let all = 2..geometry.clusters + 2;
        let start = wish.unwrap_or(self.next);
        let start = if all.contains(&start) { start } else { all.start };
        let found = match self.search(geometry, storage, start..all.end).await? {
            Some(cluster) => Some(cluster),
            None => self.search(geometry, storage, all.start..start).await?,
        };
        let Some(cluster) = found else {
            self.is_full = true;
            return Err(Error::StorageFull);
        };
        self.mark(geometry, storage, cluster, true).await?;
        self.spare = Some(cluster);
        self.next = cluster + 1;
        self.count = self.count.map(|count| count.saturating_sub(1));
        Ok(cluster)
    }

    pub async fn release(&mut self, geometry: &Geometry, storage: &mut Storage, cluster: u32) -> Result<()> {
        self.mark(geometry, storage, cluster, false).await?;
        self.is_full = false;
        self.count = self.count.map(|count| (count + 1).min(geometry.clusters));
        Ok(())
    }

    async fn mark(&mut self, geometry: &Geometry, storage: &mut Storage, cluster: u32, used: bool) -> Result<()> {
        if geometry.format != Format::ExFat {
            return geometry.set(storage, cluster, if used { u32::MAX } else { 0 }).await;
        }
        let index = cluster - 2;
        let place = self.bitmap.locate(geometry, storage, u64::from(index / 8), 1).await?;
        let bit = 1 << (index % 8);
        let (offset, _) = place.ok_or(Error::InvalidData)?;
        storage.update(offset, |[byte]: &mut [u8; 1]| if used { *byte |= bit } else { *byte &= !bit }).await
    }

    async fn search(&mut self, geometry: &Geometry, storage: &mut Storage, mut range: Range<u32>) -> Result<Option<u32>> {
        while !range.is_empty() {
            match geometry.format {
                Format::Fat12 => {
                    if geometry.get(storage, range.start).await? == 0 {
                        return Ok(Some(range.start));
                    }
                    range.start += 1;
                }
                Format::Fat16 | Format::Fat32 => {
                    let width = if geometry.format == Format::Fat16 { 2 } else { 4 };
                    let bytes = storage.page(geometry.table + u64::from(range.start) * width as u64).await?;
                    let entries = bytes.chunks_exact(width).take(range.len());
                    let count = entries.len() as u32;
                    let is_free = |entry: &[u8]| match *entry {
                        [a, b] => a | b == 0,
                        [a, b, c, d] => a | b | c | d & 0x0f == 0,
                        _ => false,
                    };
                    if let Some(at) = entries.clone().position(is_free) {
                        return Ok(Some(range.start + at as u32));
                    }
                    range.start += count.max(1);
                }
                Format::ExFat => {
                    let index = range.start - 2;
                    let place = self.bitmap.locate(geometry, storage, u64::from(index / 8), 1).await?;
                    let (offset, len) = place.ok_or(Error::InvalidData)?;
                    let bytes = storage.page(offset).await?;
                    let bytes = &bytes[..bytes.len().min(len as usize)];
                    // As if those before the first one were taken.
                    let first = bytes[0] | ((1 << (index % 8)) - 1);
                    let count = bytes.len() as u32;
                    let mut bytes = core::iter::once(first).chain(bytes[1..].iter().copied()).enumerate();
                    if let Some((at, byte)) = bytes.find(|(_, byte)| *byte != 0xff) {
                        let cluster = (index / 8 + at as u32) * 8 + byte.trailing_ones() + 2;
                        return Ok(Some(cluster).filter(|cluster| *cluster < range.end));
                    }
                    range.start = (index / 8 + count) * 8 + 2;
                }
            }
        }
        Ok(None)
    }

    /// Adds a cluster to the end of `stream`, of zeros if `zeroed`. If dropped,
    /// it is as before.
    pub async fn extend(
        &mut self,
        geometry: &Geometry,
        storage: &mut Storage,
        stream: &mut Stream,
        zeroed: bool,
    ) -> Result<()> {
        if matches!(stream, Stream::Fixed { .. }) {
            return Err(Error::StorageFull);
        }
        let tail = stream.tail(geometry, storage).await?.map(|(_, cluster)| cluster);
        let cluster = self.take(geometry, storage, tail.map(|tail| tail + 1)).await?;
        if zeroed {
            storage.write(geometry.offset(cluster), None, 0..geometry.cluster_len() as usize).await?;
        }
        if let Stream::Contiguous { first, .. } = *stream
            && let Some(tail) = tail
            && cluster != tail + 1
        {
            for cluster in first..tail {
                geometry.set(storage, cluster, cluster + 1).await?;
            }
            geometry.set(storage, tail, u32::MAX).await?;
            *stream = Stream::chain(first);
            stream.tail(geometry, storage).await?;
        }
        if matches!(stream, Stream::Chain(_)) {
            if geometry.format == Format::ExFat {
                geometry.set(storage, cluster, u32::MAX).await?;
            }
            if zeroed {
                // A directory is read to its end, and must not go on at what is free.
                storage.flush().await?;
            }
            if let Some(tail) = tail {
                geometry.set(storage, tail, cluster).await?;
            }
        }
        stream.push(geometry, cluster);
        self.spare = None;
        Ok(())
    }

    /// Frees the clusters of `stream` from the first on, taking them from it.
    pub async fn free(&mut self, geometry: &Geometry, storage: &mut Storage, stream: &mut Stream) -> Result<()> {
        loop {
            match stream {
                Stream::Contiguous { first, len } if *len > 0 => {
                    self.release(geometry, storage, *first).await?;
                    *first += 1;
                    *len -= geometry.cluster_len();
                }
                Stream::Chain(_) if stream.first() != 0 => {
                    let first = stream.first();
                    let next = geometry.next(storage, first).await?;
                    self.release(geometry, storage, first).await?;
                    *stream = Stream::chain(next.unwrap_or(0));
                }
                _ => return Ok(()),
            }
        }
    }
}
