/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where the bytes of a file are: clusters, and the table that chains them.
 */

use alloc::vec::Vec;

use super::Format;
use super::storage::Storage;
use crate::{Error, Result};

/// How many runs of a chain are kept from its start on.
const RUNS: usize = 64;

pub struct Geometry {
    pub format: Format,
    /// Where the table is.
    pub table: u64,
    /// Where cluster 2 is, the first one.
    pub data: u64,
    pub cluster_shift: u32,
    pub clusters: u32,
    /// Where FAT32 counts the free clusters.
    pub info: Option<u64>,
    /// Whether it has only what this can keep up to date.
    pub is_writable: bool,
}

impl Geometry {
    pub fn offset(&self, cluster: u32) -> u64 {
        self.data + (u64::from(cluster - 2) << self.cluster_shift)
    }

    pub fn cluster_len(&self) -> u64 {
        1 << self.cluster_shift
    }

    /// How many clusters `len` bytes take. The volume has fewer than `u32::MAX`.
    pub fn clusters_of(&self, len: u64) -> u32 {
        len.div_ceil(self.cluster_len()).min(u32::MAX.into()) as u32
    }

    fn check(&self, cluster: u32) -> Result<u32> {
        if !(2..self.clusters + 2).contains(&cluster) {
            devkit::error!("a chain goes on at cluster {cluster}, of {}", self.clusters);
            return Err(Error::InvalidData);
        }
        Ok(cluster)
    }

    /// The bits of an entry of the table that count, all set for the last
    /// cluster of a chain.
    pub fn mask(&self) -> u32 {
        match self.format {
            Format::Fat12 => 0xfff,
            Format::Fat16 => 0xffff,
            Format::Fat32 => 0x0fff_ffff,
            Format::ExFat => u32::MAX,
        }
    }

    /// Where the entry of `cluster` is, and by how many bits it is shifted.
    fn entry(&self, cluster: u32) -> (u64, u32) {
        let index = u64::from(cluster);
        match self.format {
            Format::Fat12 => (self.table + index + index / 2, cluster % 2 * 4),
            Format::Fat16 => (self.table + index * 2, 0),
            Format::Fat32 | Format::ExFat => (self.table + index * 4, 0),
        }
    }

    /// 0 for a cluster that is free, except on exFAT.
    pub async fn get(&self, storage: &mut Storage, cluster: u32) -> Result<u32> {
        let (offset, shift) = self.entry(cluster);
        let mut bytes = [0; 4];
        let len = if self.mask() > 0xffff { 4 } else { 2 };
        storage.copy(offset, &mut bytes[..len]).await?;
        Ok(u32::from_le_bytes(bytes) >> shift & self.mask())
    }

    pub async fn set(&self, storage: &mut Storage, cluster: u32, value: u32) -> Result<()> {
        let (offset, shift) = self.entry(cluster);
        let mask = self.mask();
        if mask > 0xffff {
            let change = |bytes: &mut [u8; 4]| *bytes = (u32::from_le_bytes(*bytes) & !mask | value & mask).to_le_bytes();
            storage.update(offset, change).await
        } else {
            let (mask, value) = ((mask << shift) as u16, ((value & mask) << shift) as u16);
            storage.update(offset, |bytes| *bytes = (u16::from_le_bytes(*bytes) & !mask | value).to_le_bytes()).await
        }
    }

    /// The one after `cluster` in its chain, `None` if it is the last.
    pub async fn next(&self, storage: &mut Storage, cluster: u32) -> Result<Option<u32>> {
        let next = self.get(storage, cluster).await?;
        if next >= self.mask() - 7 { Ok(None) } else { self.check(next).map(Some) }
    }
}

/// Clusters that follow each other on the medium, too.
#[derive(Clone, Copy)]
pub struct Run {
    /// Of its first cluster in the chain.
    index: u32,
    cluster: u32,
    count: u32,
}

#[derive(Clone)]
pub enum Stream {
    /// Not in clusters.
    Fixed {
        offset: u64,
        len: u64,
    },
    /// In clusters from the first on, without the table.
    Contiguous {
        first: u32,
        /// Of all the clusters.
        len: u64,
    },
    Chain(Chain),
}

impl Stream {
    /// `first` is 0 if there are no clusters.
    pub fn chain(first: u32) -> Self {
        Self::Chain(Chain { first, runs: Vec::new(), last: None })
    }

    /// The first cluster, 0 if there is none.
    pub fn first(&self) -> u32 {
        match self {
            Self::Fixed { .. } => 0,
            Self::Contiguous { first, .. } => *first,
            Self::Chain(chain) => chain.first,
        }
    }

    /// Where the byte at `position` is, and how many follow it there, as far
    /// as is known without reading.
    pub fn known(&self, geometry: &Geometry, position: u64) -> Option<(u64, u64)> {
        match self {
            Self::Fixed { offset, len } => {
                let left = len.checked_sub(position).filter(|left| *left > 0)?;
                Some((offset + position, left))
            }
            Self::Contiguous { first, len } => {
                let left = len.checked_sub(position).filter(|left| *left > 0)?;
                Some((geometry.offset(*first) + position, left))
            }
            Self::Chain(chain) => {
                let index = u32::try_from(position >> geometry.cluster_shift).ok()?;
                let run = chain.find(index)?;
                let within = position - (u64::from(run.index) << geometry.cluster_shift);
                let len = u64::from(run.count) << geometry.cluster_shift;
                Some((geometry.offset(run.cluster) + within, len - within))
            }
        }
    }

    /// As `known`, after looking for up to `want` bytes. `None` at the end.
    pub async fn locate(
        &mut self,
        geometry: &Geometry,
        storage: &mut Storage,
        position: u64,
        want: u64,
    ) -> Result<Option<(u64, u64)>> {
        if let Some(known) = self.known(geometry, position) {
            return Ok(Some(known));
        }
        if let Self::Chain(chain) = self {
            let index = |position: u64| (position >> geometry.cluster_shift).min(u32::MAX.into()) as u32;
            let last = index(position.saturating_add(want.max(1) - 1));
            chain.walk(geometry, storage, index(position), last).await?;
        }
        Ok(self.known(geometry, position))
    }

    /// How many clusters there are, and the last one.
    pub async fn tail(&mut self, geometry: &Geometry, storage: &mut Storage) -> Result<Option<(u32, u32)>> {
        match self {
            Self::Fixed { .. } => Ok(None),
            Self::Contiguous { first, len } => {
                let count = (*len >> geometry.cluster_shift) as u32;
                Ok(count.checked_sub(1).map(|last| (count, *first + last)))
            }
            Self::Chain(chain) => {
                chain.walk(geometry, storage, u32::MAX, u32::MAX).await?;
                Ok(chain.end().map(|run| (run.index + run.count, run.cluster + run.count - 1)))
            }
        }
    }

    /// Takes in `cluster`, which the table has after the last one.
    pub fn push(&mut self, geometry: &Geometry, cluster: u32) {
        match self {
            Self::Fixed { .. } => {}
            Self::Contiguous { first, len } => {
                if *len == 0 {
                    *first = cluster;
                }
                *len += geometry.cluster_len();
            }
            Self::Chain(chain) => chain.push(cluster),
        }
    }

    /// Takes away the clusters after the first `count`, and returns them.
    pub async fn cut(&mut self, geometry: &Geometry, storage: &mut Storage, count: u32) -> Result<Option<Self>> {
        let kept = u64::from(count) << geometry.cluster_shift;
        match self {
            Self::Fixed { .. } => Ok(None),
            Self::Contiguous { first, len } => {
                if *len <= kept {
                    return Ok(None);
                }
                let rest = Self::Contiguous { first: *first + count, len: *len - kept };
                *len = kept;
                if count == 0 {
                    *first = 0;
                }
                Ok(Some(rest))
            }
            Self::Chain(chain) if count == 0 => {
                let first = core::mem::take(&mut chain.first);
                chain.runs.clear();
                chain.last = None;
                Ok((first != 0).then(|| Self::chain(first)))
            }
            Self::Chain(_) => {
                let Some((offset, _)) = self.locate(geometry, storage, kept - geometry.cluster_len(), 1).await? else {
                    return Ok(None);
                };
                let last = ((offset - geometry.data) >> geometry.cluster_shift) as u32 + 2;
                let Some(next) = geometry.next(storage, last).await? else { return Ok(None) };
                geometry.set(storage, last, u32::MAX).await?;
                if let Self::Chain(chain) = self {
                    chain.cut(count);
                }
                Ok(Some(Self::chain(next)))
            }
        }
    }
}

#[derive(Clone)]
pub struct Chain {
    first: u32,
    /// From the start of the chain on, without gaps.
    runs: Vec<Run>,
    /// The one found last, once `runs` is full.
    last: Option<Run>,
}

impl Chain {
    fn find(&self, index: u32) -> Option<&Run> {
        let at = self.runs.partition_point(|run| run.index <= index);
        let run = at.checked_sub(1).map(|at| &self.runs[at]);
        let holds = |run: &&Run| index >= run.index && index - run.index < run.count;
        run.filter(holds).or(self.last.as_ref().filter(holds))
    }

    /// The run that is known furthest from the start.
    fn end(&self) -> Option<&Run> {
        self.last.as_ref().or(self.runs.last())
    }

    fn push(&mut self, cluster: u32) {
        let Some(&end) = self.end() else {
            self.first = cluster;
            self.runs.push(Run { index: 0, cluster, count: 1 });
            return;
        };
        if cluster == end.cluster + end.count {
            if let Some(run) = self.last.as_mut().or(self.runs.last_mut()) {
                run.count += 1;
            }
            return;
        }
        let run = Run { index: end.index + end.count, cluster, count: 1 };
        if self.runs.len() < RUNS {
            self.runs.push(run);
        } else {
            self.last = Some(run);
        }
    }

    fn cut(&mut self, count: u32) {
        self.runs.retain(|run| run.index < count);
        self.last = self.last.filter(|run| run.index < count);
        for run in self.runs.iter_mut().chain(&mut self.last) {
            run.count = run.count.min(count - run.index);
        }
    }

    /// Finds the run of the cluster `index`, up to the cluster `last`, unless
    /// the chain ends before it.
    async fn walk(&mut self, geometry: &Geometry, storage: &mut Storage, index: u32, last: u32) -> Result<()> {
        if self.first == 0 {
            return Ok(());
        }
        if self.runs.is_empty() {
            self.runs.push(Run { index: 0, cluster: geometry.check(self.first)?, count: 1 });
        }
        if self.last.is_some_and(|run| index < run.index) {
            self.last = None;
        }
        loop {
            let run = *self.last.as_ref().unwrap_or(&self.runs[self.runs.len() - 1]);
            let end = run.index + run.count - 1;
            if end >= last {
                return Ok(());
            }
            // A chain with a loop never ends.
            if end >= geometry.clusters {
                devkit::error!("the chain from cluster {} has a loop", self.first);
                return Err(Error::InvalidData);
            }
            match geometry.next(storage, run.cluster + run.count - 1).await? {
                Some(next) if next == run.cluster + run.count || end < index => self.push(next),
                _ => return Ok(()),
            }
        }
    }
}
