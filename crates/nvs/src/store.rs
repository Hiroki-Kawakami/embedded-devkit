/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Blocks, the directory and committing, as docs/format.md describes them.
 */

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::ops::Deref;

use devkit::hal;
use devkit::hal::flash::{Mapping, SharedFlash};
use devkit::sync::Mutex;

use crate::format::*;
use crate::{Error, Result};

/// Moving blocks for wear leveling starts at this difference of erases.
const WEAR_SPREAD: u32 = 64;
const MIN_BLOCKS: usize = 3;
/// Offsets in a commit record are 16 bits.
const MAX_BLOCK: usize = 0x1_0000;
const RANGE_ENTRY: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Use {
    /// Without part A: power was lost while it was erased.
    Unknown,
    Free,
    Data,
    Directory,
}

#[derive(Clone, Copy)]
struct Block {
    usage: Use,
    erases: u32,
    sequence: u32,
    /// Where its intact records end, once known.
    end: Option<usize>,
    /// Whether one after them is torn, which makes the block count as full.
    torn: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Range {
    depth: u8,
    prefix: u32,
    block: u16,
}

impl Range {
    fn contains(&self, hash: u32) -> bool {
        self.depth == 0 || hash >> (32 - self.depth as u32) == self.prefix
    }

    fn overlaps(&self, other: &Range) -> bool {
        let depth = self.depth.min(other.depth) as u32;
        depth == 0 || self.prefix >> (self.depth as u32 - depth) == other.prefix >> (other.depth as u32 - depth)
    }
}

struct State {
    block_size: usize,
    log2: u8,
    blocks: Vec<Block>,
    directory: u16,
    ranges: Vec<Range>,
    namespaces: Vec<(u8, String)>,
    sequence: u32,
    last_taken: u16,
}

impl State {
    fn range(&self, hash: u32) -> Range {
        *self.ranges.iter().find(|r| r.contains(hash)).expect("the ranges cover all hashes")
    }

    fn free(&self) -> usize {
        self.blocks.iter().filter(|b| b.usage == Use::Free).count()
    }

    /// The free block erased least often, or most often, and among those the
    /// next after the last one taken.
    fn pick_free(&self, most: bool) -> Option<u16> {
        let n = self.blocks.len();
        let start = self.last_taken as usize + 1;
        let mut best: Option<usize> = None;
        for i in (0..n).map(|i| (start + i) % n) {
            let b = &self.blocks[i];
            if b.usage != Use::Free {
                continue;
            }
            let better = match best {
                None => true,
                Some(j) if most => b.erases > self.blocks[j].erases,
                Some(j) => b.erases < self.blocks[j].erases,
            };
            if better {
                best = Some(i);
            }
        }
        best.map(|i| i as u16)
    }

    fn namespace(&self, name: &str) -> Option<u8> {
        self.namespaces.iter().find(|(_, n)| n == name).map(|(id, _)| *id)
    }
}

enum Bytes {
    Mapped(Mapping<'static>),
    Owned(Vec<u8>),
}

impl Deref for Bytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Bytes::Mapped(m) => m,
            Bytes::Owned(v) => v,
        }
    }
}

pub struct Change {
    pub key: String,
    pub value: Option<(u8, Vec<u8>)>,
}

pub struct Found {
    pub kind: u8,
    pub value: Vec<u8>,
    block: u16,
    offset: usize,
}

pub struct Store {
    flash: &'static SharedFlash,
    base: usize,
    state: Mutex<State>,
}

struct Location {
    block: u16,
    offset: usize,
}

impl Store {
    /// Opens what `flash` holds from `base` for `size` bytes. An erased one is
    /// formatted with blocks of `block_size`.
    pub async fn open(flash: &'static SharedFlash, base: usize, size: usize, block_size: usize) -> Result<Store> {
        let erase = flash.erase_size();
        let mut log2 = None;
        let mut header = [0; HEADER_SIZE];
        for at in (0..size).step_by(erase) {
            flash.read(base + at, &mut header).await?;
            if let Some(a) = parse_a(&header) {
                if a.version != VERSION {
                    return Err(Error::Version);
                }
                log2 = Some(a.block_size_log2);
                break;
            }
        }
        let Some(log2) = log2 else {
            if !erased(flash, base, size).await? {
                return Err(Error::Unformatted);
            }
            return Self::format(flash, base, size, block_size).await;
        };
        if log2 > MAX_BLOCK.trailing_zeros() as u8 {
            return Err(Error::BlockSize);
        }
        let block_size = 1usize << log2;
        if !block_size.is_multiple_of(erase) || size / block_size < MIN_BLOCKS {
            return Err(Error::BlockSize);
        }

        let mut blocks = Vec::new();
        let mut b_parts = Vec::new();
        for i in 0..size / block_size {
            flash.read(base + i * block_size, &mut header).await?;
            let a = parse_a(&header);
            if let Some(a) = &a
                && (a.version != VERSION || a.block_size_log2 != log2)
            {
                return Err(if a.version != VERSION { Error::Version } else { Error::BlockSize });
            }
            let b = a.as_ref().and_then(|_| parse_b(&header));
            let b_erased = header[16..].iter().all(|&x| x == 0xff);
            let usage = match (&a, &b) {
                (None, _) => Use::Unknown,
                (Some(_), None) if b_erased => Use::Free,
                (Some(_), None) => Use::Unknown,
                (Some(_), Some(b)) if b.kind == KIND_DIRECTORY => Use::Directory,
                (Some(_), Some(b)) if b.kind == KIND_DATA => Use::Data,
                _ => Use::Unknown,
            };
            let erases = a.map_or(0, |a| a.erases);
            let sequence = b.as_ref().map_or(0, |b| b.sequence);
            blocks.push(Block { usage, erases, sequence, end: None, torn: false });
            b_parts.push(b);
        }
        if !blocks.iter().any(|b| matches!(b.usage, Use::Data | Use::Directory)) {
            return Self::format(flash, base, size, block_size).await;
        }

        let mut state = State {
            block_size,
            log2,
            blocks,
            directory: 0,
            ranges: Vec::new(),
            namespaces: Vec::new(),
            sequence: 0,
            last_taken: 0,
        };
        let store = Store { flash, base, state: Mutex::new(state_shell(&state)) };
        store.load_directory(&mut state).await?;
        // Formatting may have stopped before part B of the first data block.
        for r in state.ranges.clone() {
            if state.blocks[r.block as usize].usage == Use::Free {
                store.take(&mut state, r.block, KIND_DATA, r.depth, r.prefix).await?;
            }
        }
        for (i, b) in b_parts.iter().enumerate() {
            if let Some(b) = b
                && state.blocks[i].usage == Use::Data
                && let Some(r) = state.ranges.iter().find(|r| r.block as usize == i)
                && (r.depth != b.depth || r.prefix != b.prefix)
            {
                state.blocks[i].usage = Use::Unknown;
            }
        }
        store.clean_up(&mut state).await?;
        *store.state.lock() = state;
        Ok(store)
    }

    /// Erases all of it, and starts with an empty directory and one data
    /// block.
    pub async fn format(flash: &'static SharedFlash, base: usize, size: usize, block_size: usize) -> Result<Store> {
        let erase = flash.erase_size();
        if !block_size.is_multiple_of(erase)
            || !block_size.is_power_of_two()
            || block_size > MAX_BLOCK
            || size / block_size < MIN_BLOCKS
        {
            return Err(Error::BlockSize);
        }
        let log2 = block_size.trailing_zeros() as u8;
        let mut state = State {
            block_size,
            log2,
            blocks: Vec::new(),
            directory: 0,
            ranges: Vec::new(),
            namespaces: Vec::new(),
            sequence: 1,
            last_taken: 0,
        };
        let store = Store { flash, base, state: Mutex::new(state_shell(&state)) };
        let mut header = [0; HEADER_SIZE];
        for i in 0..size / block_size {
            flash.read(base + i * block_size, &mut header).await?;
            let erases = parse_a(&header).map_or(0, |a| a.erases);
            state.blocks.push(Block { usage: Use::Free, erases, sequence: 0, end: None, torn: false });
            store.erase(&mut state, i as u16).await?;
        }
        // Part B of the directory last: until then, opening formats again.
        state.ranges.push(Range { depth: 0, prefix: 0, block: 1 });
        let snapshot = snapshot(&state);
        store.write(&state, 0, HEADER_SIZE, &snapshot).await?;
        store.take(&mut state, 0, KIND_DIRECTORY, 0, 0).await?;
        store.take(&mut state, 1, KIND_DATA, 0, 0).await?;
        state.directory = 0;
        state.blocks[0].end = Some(HEADER_SIZE + snapshot.len());
        *store.state.lock() = state;
        Ok(store)
    }

    fn at(&self, state: &State, block: u16, offset: usize) -> usize {
        self.base + block as usize * state.block_size + offset
    }

    async fn write(&self, state: &State, block: u16, offset: usize, data: &[u8]) -> Result<()> {
        Ok(self.flash.write(self.at(state, block, offset), data).await?)
    }

    async fn set_state(&self, state: &State, block: u16, offset: usize, to: u8) -> Result<()> {
        self.write(state, block, offset, &[to]).await
    }

    /// Sets the states of records, `(block, offset, state)`, with one write
    /// for those in the same page. 0xff between them changes nothing.
    async fn set_states(&self, state: &State, mut states: Vec<(u16, usize, u8)>) -> Result<()> {
        let page = self.flash.page_size();
        states.sort_unstable();
        let mut i = 0;
        while i < states.len() {
            let (block, first, _) = states[i];
            let mut j = i + 1;
            while j < states.len() && states[j].0 == block && states[j].1 / page == first / page {
                j += 1;
            }
            let mut span = vec![0xff; states[j - 1].1 - first + 1];
            for &(_, offset, to) in &states[i..j] {
                span[offset - first] = to;
            }
            self.write(state, block, first, &span).await?;
            i = j;
        }
        Ok(())
    }

    async fn load(&self, state: &State, block: u16, len: usize) -> Result<Bytes> {
        let at = self.at(state, block, 0);
        match self.flash.map(at, len) {
            Ok(mapping) => Ok(Bytes::Mapped(mapping)),
            Err(hal::Error::Unsupported) => {
                let mut bytes = vec![0; len];
                self.flash.read(at, &mut bytes).await?;
                Ok(Bytes::Owned(bytes))
            }
            Err(e) => Err(e.into()),
        }
    }

    async fn erase(&self, state: &mut State, block: u16) -> Result<()> {
        let erases = match state.blocks[block as usize].usage {
            Use::Unknown => state.blocks.iter().map(|b| b.erases).max().unwrap_or(0),
            _ => state.blocks[block as usize].erases,
        } + 1;
        self.flash.erase(self.at(state, block, 0), state.block_size).await?;
        self.write(state, block, 0, &part_a(state.log2, erases)).await?;
        state.blocks[block as usize] = Block { usage: Use::Free, erases, sequence: 0, end: None, torn: false };
        Ok(())
    }

    async fn take(&self, state: &mut State, block: u16, kind: u8, depth: u8, prefix: u32) -> Result<()> {
        let sequence = state.sequence;
        self.write(state, block, 16, &part_b(kind, depth, sequence, prefix)).await?;
        state.sequence += 1;
        state.last_taken = block;
        let b = &mut state.blocks[block as usize];
        b.usage = if kind == KIND_DIRECTORY { Use::Directory } else { Use::Data };
        b.sequence = sequence;
        b.end = Some(HEADER_SIZE);
        b.torn = false;
        Ok(())
    }

    /// Where records can be appended to `block`; the block size if one is
    /// torn.
    async fn end(&self, state: &mut State, block: u16) -> Result<usize> {
        let end = self.intact_end(state, block).await?;
        Ok(if state.blocks[block as usize].torn { state.block_size } else { end })
    }

    /// Where the intact records of `block` end.
    async fn intact_end(&self, state: &mut State, block: u16) -> Result<usize> {
        if let Some(end) = state.blocks[block as usize].end {
            return Ok(end);
        }
        let bytes = self.load(state, block, state.block_size).await?;
        let mut records = Records::new(&bytes);
        for _ in records.by_ref() {}
        let (end, torn) = (records.end(), records.torn);
        drop(bytes);
        let b = &mut state.blocks[block as usize];
        b.end = Some(end);
        b.torn = torn;
        Ok(end)
    }

    async fn load_directory(&self, state: &mut State) -> Result<()> {
        let mut candidates: Vec<u16> =
            (0..state.blocks.len() as u16).filter(|&i| state.blocks[i as usize].usage == Use::Directory).collect();
        candidates.sort_by_key(|&i| core::cmp::Reverse(state.blocks[i as usize].sequence));
        state.sequence = state.blocks.iter().map(|b| b.sequence).max().unwrap_or(0) + 1;
        state.last_taken =
            (0..state.blocks.len()).max_by_key(|&i| state.blocks[i].sequence).unwrap_or(0) as u16;

        for directory in candidates {
            let bytes = self.load(state, directory, state.block_size).await?;
            let mut ranges = Vec::new();
            let mut namespaces = Vec::new();
            let mut pending_namespaces = Vec::new();
            let mut commit = None;
            let mut ended = false;
            let mut records = Records::new(&bytes);
            for r in records.by_ref() {
                match r.kind {
                    RANGES if r.state == VALID => {
                        for e in r.value.as_chunks::<RANGE_ENTRY>().0 {
                            let new = Range {
                                depth: e[0],
                                block: u16::from_le_bytes([e[2], e[3]]),
                                prefix: u32::from_le_bytes(e[4..8].try_into().unwrap()),
                            };
                            ranges.retain(|old: &Range| !old.overlaps(&new));
                            ranges.push(new);
                        }
                    }
                    NAMESPACE if !r.value.is_empty() => {
                        let name = String::from_utf8_lossy(&r.value[1..]).into_owned();
                        match r.state {
                            VALID => namespaces.push((r.value[0], name)),
                            WRITTEN => pending_namespaces.push((r.offset, r.value[0], name)),
                            _ => {}
                        }
                    }
                    COMMIT if r.state == VALID => commit = Some((r.offset, r.value.to_vec())),
                    END => ended = true,
                    _ => {}
                }
            }
            let (end, torn) = (records.end(), records.torn);
            drop(bytes);
            if !ended {
                continue;
            }
            state.directory = directory;
            state.blocks[directory as usize].end = Some(end);
            state.blocks[directory as usize].torn = torn;
            state.ranges = ranges;
            state.namespaces = namespaces;
            if let Some((offset, contents)) = commit {
                let entries = commit_entries(&contents);
                self.finish_commit(state, &entries).await?;
                for (offset, id, name) in pending_namespaces {
                    if entries.0.iter().any(|l| l.block == directory && l.offset == offset) {
                        state.namespaces.push((id, name));
                    }
                }
                self.set_state(state, directory, offset, REPLACED).await?;
            }
            return Ok(());
        }
        Err(Error::Unformatted)
    }

    async fn finish_commit(&self, state: &State, (new, old): &(Vec<Location>, Vec<Location>)) -> Result<()> {
        let new = new.iter().map(|l| (l.block, l.offset, VALID));
        let old = old.iter().map(|l| (l.block, l.offset, REPLACED));
        self.set_states(state, new.chain(old).collect()).await
    }

    async fn clean_up(&self, state: &mut State) -> Result<()> {
        for i in 0..state.blocks.len() as u16 {
            let usage = state.blocks[i as usize].usage;
            let unused = match usage {
                Use::Unknown => true,
                Use::Directory => i != state.directory,
                Use::Data => !state.ranges.iter().any(|r| r.block == i),
                Use::Free => false,
            };
            if unused {
                self.erase(state, i).await?;
            }
        }
        Ok(())
    }

    pub async fn find(&self, namespace: &str, key: &str) -> Result<Option<Found>> {
        let mut state = self.state.lock_async().await;
        let Some(id) = state.namespace(namespace) else { return Ok(None) };
        self.find_in(&mut state, id, key.as_bytes()).await
    }

    async fn find_in(&self, state: &mut State, namespace: u8, key: &[u8]) -> Result<Option<Found>> {
        let hash = hash(namespace, key);
        let block = state.range(hash).block;
        let end = self.intact_end(state, block).await?;
        let bytes = self.load(state, block, end).await?;
        let mut found = None;
        for r in Records::unchecked(&bytes) {
            if r.state == VALID && r.hash16 == hash as u16 && r.namespace == namespace && r.key == key {
                found = Some(r);
            }
        }
        Ok(found.filter(|r| r.is_intact(&bytes)).map(|r| Found {
            kind: r.kind,
            value: r.value.to_vec(),
            block,
            offset: r.offset,
        }))
    }

    pub async fn keys(&self, namespace: &str) -> Result<Vec<String>> {
        let mut state = self.state.lock_async().await;
        let Some(id) = state.namespace(namespace) else { return Ok(Vec::new()) };
        let mut keys: Vec<String> = Vec::new();
        let blocks: Vec<u16> = state.ranges.iter().map(|r| r.block).collect();
        for block in blocks {
            let end = self.intact_end(&mut state, block).await?;
            let bytes = self.load(&state, block, end).await?;
            for r in Records::unchecked(&bytes) {
                if r.state == VALID && r.namespace == id {
                    let key = String::from_utf8_lossy(r.key);
                    if !keys.iter().any(|k| *k == key) {
                        keys.push(key.into_owned());
                    }
                }
            }
        }
        Ok(keys)
    }

    /// Makes `changes` to `namespace` take effect, all or none.
    pub async fn commit(&self, namespace: &str, changes: &[Change]) -> Result<()> {
        let mut guard = self.state.lock_async().await;
        let state = &mut *guard;
        let capacity = state.block_size - HEADER_SIZE;
        if changes.iter().any(|c| record_size(c) > capacity) {
            return Err(Error::TooLarge);
        }
        let (id, new_namespace) = match state.namespace(namespace) {
            Some(id) => (id, false),
            None => {
                if changes.iter().all(|c| c.value.is_none()) {
                    return Ok(());
                }
                let id = (1..=255u8).find(|id| !state.namespaces.iter().any(|(n, _)| n == id));
                (id.ok_or(Error::TooManyNamespaces)?, true)
            }
        };

        let mut work: Vec<(&Change, u32, Option<Location>)>;
        let mut rounds = 0;
        loop {
            work = Vec::new();
            for change in changes {
                let found = if new_namespace { None } else { self.find_in(state, id, change.key.as_bytes()).await? };
                let unchanged = match (&found, &change.value) {
                    (Some(f), Some((kind, value))) => f.kind == *kind && f.value == *value,
                    (None, None) => true,
                    _ => false,
                };
                if !unchanged {
                    let old = found.map(|f| Location { block: f.block, offset: f.offset });
                    work.push((change, hash(id, change.key.as_bytes()), old));
                }
            }
            let mut full = None;
            let blocks: Vec<u16> = work.iter().map(|w| state.range(w.1).block).collect();
            for &block in &blocks {
                let need: usize = work
                    .iter()
                    .filter(|w| state.range(w.1).block == block)
                    .map(|w| record_size(w.0))
                    .sum();
                if self.end(state, block).await? + need > state.block_size {
                    full = Some((block, need));
                    break;
                }
            }
            let Some((block, need)) = full else { break };
            rounds += 1;
            if rounds > 32 {
                return Err(Error::NoSpace);
            }
            self.compact(state, block, need, None).await?;
        }
        if work.is_empty() {
            return Ok(());
        }

        let namespace_record =
            new_namespace.then(|| directory_record(NAMESPACE, &[&[id][..], namespace.as_bytes()].concat(), WRITTEN));
        let new_count = work.iter().filter(|w| w.0.value.is_some()).count() + new_namespace as usize;
        let old_count = work.iter().filter(|w| w.2.is_some()).count();
        let commit_size = align(RECORD_HEADER + 4 + 4 * (new_count + old_count));
        let directory_need = commit_size + namespace_record.as_ref().map_or(0, |r| r.len());
        if self.end(state, state.directory).await? + directory_need > state.block_size {
            self.replace_directory(state, None).await?;
            if self.end(state, state.directory).await? + directory_need > state.block_size {
                return Err(Error::NoSpace);
            }
        }

        let mut new = Vec::new();
        let mut old = Vec::new();
        let mut blocks: Vec<u16> = work.iter().map(|w| state.range(w.1).block).collect();
        blocks.sort_unstable();
        blocks.dedup();
        for block in blocks {
            let start = self.end(state, block).await?;
            let mut buffer = Vec::new();
            for (change, hash, _) in work.iter().filter(|w| state.range(w.1).block == block) {
                if let Some((kind, value)) = &change.value {
                    new.push(Location { block, offset: start + buffer.len() });
                    buffer.extend(record(*kind, id, change.key.as_bytes(), *hash, value, WRITTEN));
                }
            }
            if !buffer.is_empty() {
                self.write(state, block, start, &buffer).await?;
                state.blocks[block as usize].end = Some(start + buffer.len());
            }
        }
        for (_, _, location) in &mut work {
            if let Some(l) = location.take() {
                old.push(l);
            }
        }

        let directory = state.directory;
        let mut offset = self.end(state, directory).await?;
        let mut buffer = Vec::new();
        if let Some(r) = &namespace_record {
            new.push(Location { block: directory, offset });
            buffer.extend_from_slice(r);
        }
        let commit_offset = offset + buffer.len();
        let mut contents = Vec::new();
        contents.extend((new.len() as u16).to_le_bytes());
        contents.extend((old.len() as u16).to_le_bytes());
        for l in new.iter().chain(&old) {
            contents.extend(l.block.to_le_bytes());
            contents.extend((l.offset as u16).to_le_bytes());
        }
        // In effect as written: its CRC tells whether it was written whole.
        buffer.extend(directory_record(COMMIT, &contents, VALID));
        self.write(state, directory, offset, &buffer).await?;
        offset += buffer.len();
        state.blocks[directory as usize].end = Some(offset);

        self.finish_commit(state, &(new, old)).await?;
        self.set_state(state, directory, commit_offset, REPLACED).await?;
        if new_namespace {
            state.namespaces.push((id, namespace.into()));
        }
        Ok(())
    }

    /// Copies the records in effect in `block` to a free block, or to `target`,
    /// or splits them between two if they and `extra` bytes would fill more
    /// than three quarters of one. Then wears blocks evenly, unless this is
    /// already for that.
    async fn compact(&self, state: &mut State, block: u16, extra: usize, target: Option<u16>) -> Result<()> {
        let capacity = state.block_size - HEADER_SIZE;
        let range = *state.ranges.iter().find(|r| r.block == block).ok_or(Error::NoSpace)?;
        let end = self.end(state, block).await?;
        let bytes = self.load(state, block, end.min(state.block_size)).await?;

        let mut live: Vec<(usize, usize, u8, u16)> = Vec::new();
        for r in Records::new(&bytes) {
            if r.state != VALID {
                continue;
            }
            live.retain(|&(offset, _, namespace, hash16)| {
                !(namespace == r.namespace && hash16 == r.hash16 && same_key(&bytes, offset, r.key))
            });
            live.push((r.offset, r.size(), r.namespace, r.hash16));
        }
        let total: usize = live.iter().map(|l| l.1).sum();
        let crowded = range.depth < 32 && total + extra > capacity * 3 / 4;
        let split = match target {
            Some(_) => false,
            None if crowded && state.free() >= 2 => true,
            None if total + extra <= capacity && state.free() >= 1 => false,
            None => return Err(Error::NoSpace),
        };

        let mut parts: Vec<(Range, Vec<u8>)> = if split {
            let depth = range.depth + 1;
            vec![
                (Range { depth, prefix: range.prefix << 1, block: 0 }, Vec::new()),
                (Range { depth, prefix: range.prefix << 1 | 1, block: 0 }, Vec::new()),
            ]
        } else {
            vec![(range, Vec::new())]
        };
        for &(offset, size, namespace, _) in &live {
            let key_len = bytes[offset + 3] as usize;
            let key = &bytes[offset + RECORD_HEADER..offset + RECORD_HEADER + key_len];
            let hash = hash(namespace, key);
            let part = parts.iter_mut().find(|p| p.0.contains(hash)).unwrap();
            part.1.extend_from_slice(&bytes[offset..offset + size]);
        }
        drop(bytes);

        // Before the free blocks are taken: replacing the directory takes one,
        // and frees the old one.
        let ranges_size = align(RECORD_HEADER + RANGE_ENTRY * parts.len());
        if self.end(state, state.directory).await? + ranges_size > state.block_size {
            self.replace_directory(state, None).await?;
        }
        let mut entries = Vec::new();
        for part in &mut parts {
            let new = match target {
                Some(t) => t,
                None => state.pick_free(false).ok_or(Error::NoSpace)?,
            };
            self.take(state, new, KIND_DATA, part.0.depth, part.0.prefix).await?;
            self.write(state, new, HEADER_SIZE, &part.1).await?;
            state.blocks[new as usize].end = Some(HEADER_SIZE + part.1.len());
            part.0.block = new;
            entries.extend_from_slice(&range_entry(&part.0));
        }
        let directory = state.directory;
        let offset = self.end(state, directory).await?;
        let record = directory_record(RANGES, &entries, VALID);
        self.write(state, directory, offset, &record).await?;
        state.blocks[directory as usize].end = Some(offset + record.len());
        for part in &parts {
            state.ranges.retain(|r| !r.overlaps(&part.0));
        }
        state.ranges.extend(parts.iter().map(|p| p.0));
        self.erase(state, block).await?;
        if target.is_none() {
            self.level_wear(state).await?;
        }
        Ok(())
    }

    /// Writes the current ranges and namespaces to a free block, or to
    /// `target`, and erases the old directory.
    async fn replace_directory(&self, state: &mut State, target: Option<u16>) -> Result<()> {
        let new = match target {
            Some(t) => t,
            None => state.pick_free(false).ok_or(Error::NoSpace)?,
        };
        let old = state.directory;
        self.take(state, new, KIND_DIRECTORY, 0, 0).await?;
        let snapshot = snapshot(state);
        if HEADER_SIZE + snapshot.len() > state.block_size {
            return Err(Error::NoSpace);
        }
        self.write(state, new, HEADER_SIZE, &snapshot).await?;
        state.blocks[new as usize].end = Some(HEADER_SIZE + snapshot.len());
        state.directory = new;
        self.erase(state, old).await?;
        if target.is_none() {
            self.level_wear(state).await?;
        }
        Ok(())
    }

    /// Moves the block in use erased least often to the free block erased most
    /// often, if they differ by `WEAR_SPREAD` or more.
    async fn level_wear(&self, state: &mut State) -> Result<()> {
        let most = state.blocks.iter().map(|b| b.erases).max().unwrap_or(0);
        let Some(least) = (0..state.blocks.len())
            .filter(|&i| matches!(state.blocks[i].usage, Use::Data | Use::Directory))
            .min_by_key(|&i| state.blocks[i].erases)
        else {
            return Ok(());
        };
        if most - state.blocks[least].erases < WEAR_SPREAD || state.free() < 2 {
            return Ok(());
        }
        let Some(target) = state.pick_free(true) else { return Ok(()) };
        if state.blocks[target as usize].erases <= state.blocks[least].erases {
            return Ok(());
        }
        let least = least as u16;
        if least == state.directory {
            Box::pin(self.replace_directory(state, Some(target))).await
        } else {
            Box::pin(self.compact(state, least, 0, Some(target))).await
        }
    }

    #[cfg(test)]
    pub fn layout(&self) -> (usize, u16) {
        let state = self.state.lock();
        (state.ranges.len(), state.directory)
    }
}

fn state_shell(state: &State) -> State {
    State {
        block_size: state.block_size,
        log2: state.log2,
        blocks: Vec::new(),
        directory: 0,
        ranges: Vec::new(),
        namespaces: Vec::new(),
        sequence: 0,
        last_taken: 0,
    }
}

fn record_size(change: &Change) -> usize {
    change.value.as_ref().map_or(0, |(_, v)| align(RECORD_HEADER + change.key.len() + v.len()))
}

fn range_entry(range: &Range) -> [u8; RANGE_ENTRY] {
    let mut e = [0xff; RANGE_ENTRY];
    e[0] = range.depth;
    e[2..4].copy_from_slice(&range.block.to_le_bytes());
    e[4..8].copy_from_slice(&range.prefix.to_le_bytes());
    e
}

/// The records that start a directory block: its state, then the end.
fn snapshot(state: &State) -> Vec<u8> {
    let entries: Vec<u8> = state.ranges.iter().flat_map(range_entry).collect();
    let mut out = directory_record(RANGES, &entries, VALID);
    for (id, name) in &state.namespaces {
        out.extend(directory_record(NAMESPACE, &[&[*id][..], name.as_bytes()].concat(), VALID));
    }
    out.extend(directory_record(END, &[], VALID));
    out
}

fn commit_entries(contents: &[u8]) -> (Vec<Location>, Vec<Location>) {
    let count = |at: usize| u16::from_le_bytes([contents[at], contents[at + 1]]) as usize;
    let (new, old) = (count(0), count(2));
    let location = |i: usize| {
        let at = 4 + 4 * i;
        Location { block: u16::from_le_bytes([contents[at], contents[at + 1]]), offset: count(at + 2) }
    };
    ((0..new).map(location).collect(), (new..new + old).map(location).collect())
}

fn same_key(bytes: &[u8], offset: usize, key: &[u8]) -> bool {
    let len = bytes[offset + 3] as usize;
    &bytes[offset + RECORD_HEADER..offset + RECORD_HEADER + len] == key
}

async fn erased(flash: &SharedFlash, base: usize, size: usize) -> Result<bool> {
    let mut chunk = [0; 256];
    for at in (0..size).step_by(chunk.len()) {
        flash.read(base + at, &mut chunk).await?;
        if chunk.iter().any(|&b| b != 0xff) {
            return Ok(false);
        }
    }
    Ok(true)
}
