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
}

impl Geometry {
    fn offset(&self, cluster: u32) -> u64 {
        self.data + (u64::from(cluster - 2) << self.cluster_shift)
    }

    fn check(&self, cluster: u32) -> Result<u32> {
        if !(2..self.clusters + 2).contains(&cluster) {
            devkit::error!("a chain goes on at cluster {cluster}, of {}", self.clusters);
            return Err(Error::InvalidData);
        }
        Ok(cluster)
    }

    /// The one after `cluster` in its chain, `None` if it is the last.
    async fn next(&self, storage: &mut Storage, cluster: u32) -> Result<Option<u32>> {
        let index = u64::from(cluster);
        let mut bytes = [0; 4];
        let (next, last) = match self.format {
            Format::Fat12 => {
                storage.copy(self.table + index + index / 2, &mut bytes[..2]).await?;
                let pair = u32::from_le_bytes(bytes);
                (if cluster.is_multiple_of(2) { pair & 0xfff } else { pair >> 4 }, 0xff8)
            }
            Format::Fat16 => {
                storage.copy(self.table + index * 2, &mut bytes[..2]).await?;
                (u32::from_le_bytes(bytes), 0xfff8)
            }
            Format::Fat32 => {
                storage.copy(self.table + index * 4, &mut bytes).await?;
                (u32::from_le_bytes(bytes) & 0x0fff_ffff, 0x0fff_fff8)
            }
            Format::ExFat => {
                storage.copy(self.table + index * 4, &mut bytes).await?;
                (u32::from_le_bytes(bytes), 0xffff_fff8)
            }
        };
        if next >= last { Ok(None) } else { self.check(next).map(Some) }
    }
}

/// Clusters that follow each other on the medium, too.
#[derive(Clone, Copy)]
struct Run {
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
        len: u64,
    },
    Chain(Chain),
}

impl Stream {
    /// `first` is 0 if there are no clusters.
    pub fn chain(first: u32) -> Self {
        Self::Chain(Chain { first, runs: Vec::new(), last: None })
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
            let cluster = run.cluster + run.count - 1;
            match geometry.next(storage, cluster).await? {
                Some(next) if next == cluster + 1 => {
                    let count = self.runs.len();
                    self.last.as_mut().unwrap_or(&mut self.runs[count - 1]).count += 1;
                }
                Some(next) if end < index => {
                    let run = Run { index: end + 1, cluster: next, count: 1 };
                    if self.runs.len() < RUNS {
                        self.runs.push(run);
                    } else {
                        self.last = Some(run);
                    }
                }
                _ => return Ok(()),
            }
        }
    }
}
