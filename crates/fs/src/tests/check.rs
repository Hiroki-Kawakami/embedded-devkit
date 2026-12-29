/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Checks a volume without the code that is tested.
 */

use std::collections::{BTreeMap, BTreeSet};

use super::disk::Image;

/// What each path has, `None` for a directory.
pub type Tree = BTreeMap<String, Option<Vec<u8>>>;

struct Volume {
    bytes: Vec<u8>,
    is_exfat: bool,
    /// Of an entry of the table.
    bits: usize,
    table: usize,
    data: usize,
    cluster: usize,
    clusters: usize,
    used: BTreeSet<u32>,
    tree: Tree,
    /// Whether the volume was left in order.
    is_strict: bool,
}

fn number(bytes: &[u8], at: usize, len: usize) -> usize {
    bytes[at..at + len].iter().rev().fold(0, |n, byte| n << 8 | usize::from(*byte))
}

/// Panics if the volume contradicts itself. Unless `is_strict`, it may have
/// lost clusters and tell of itself what is out of date.
pub fn check(image: &Image, is_strict: bool) -> Tree {
    let bytes = image.flat();
    if &bytes[3..8] == b"EXFAT" { check_exfat(bytes, is_strict) } else { check_fat(bytes, is_strict) }
}

fn check_fat(bytes: Vec<u8>, is_strict: bool) -> Tree {
    let n = |at, len| number(&bytes, at, len);
    let sector = n(11, 2);
    let (reserved, tables, root_len) = (n(14, 2) * sector, n(16, 1), n(17, 2) * 32);
    let is_32 = n(22, 2) == 0;
    let table_len = if is_32 { n(36, 4) } else { n(22, 2) } * sector;
    let sectors = if n(19, 2) == 0 { n(32, 4) } else { n(19, 2) };
    let root = reserved + tables * table_len;
    let data = root + root_len;
    let cluster = n(13, 1) * sector;
    let clusters = (sectors * sector - data) / cluster;
    let bits = if is_32 { 32 } else if clusters < 4085 { 12 } else { 16 };
    let (root_cluster, info) = (n(44, 4) as u32, n(48, 2) * sector);
    if is_strict {
        for copy in 1..tables {
            assert!(bytes[reserved..][..table_len] == bytes[reserved + copy * table_len..][..table_len], "copy {copy}");
        }
    }
    let mut volume = Volume {
        bytes,
        is_exfat: false,
        bits,
        table: reserved,
        data,
        cluster,
        clusters,
        used: BTreeSet::new(),
        tree: Tree::new(),
        is_strict,
    };
    let entries = if is_32 { volume.chain(root_cluster, "/") } else { volume.bytes[root..data].to_vec() };
    volume.fat_directory("", &entries, 0);
    if is_strict {
        for cluster in 2..clusters as u32 + 2 {
            assert_eq!(volume.entry(cluster) != 0, volume.used.contains(&cluster), "cluster {cluster}");
        }
        if is_32 {
            assert_eq!(number(&volume.bytes, info + 488, 4), clusters - volume.used.len(), "the count of free clusters");
        }
        if bits > 12 {
            assert_ne!(volume.entry(1) >> (if bits == 16 { 15 } else { 27 }) & 1, 0, "it is marked");
        }
    }
    volume.tree
}

fn check_exfat(bytes: Vec<u8>, is_strict: bool) -> Tree {
    let n = |at, len| number(&bytes, at, len);
    let sector = 1 << n(108, 1);
    let (table, data, clusters) = (n(80, 4) * sector, n(88, 4) * sector, n(92, 4));
    let cluster = sector << n(109, 1);
    let root = n(96, 4) as u32;
    assert!(!is_strict || n(106, 1) & 2 == 0, "it is marked");
    let mut volume = Volume {
        bytes,
        is_exfat: true,
        bits: 32,
        table,
        data,
        cluster,
        clusters,
        used: BTreeSet::new(),
        tree: Tree::new(),
        is_strict,
    };
    let entries = volume.chain(root, "/");
    let mut bitmap = Vec::new();
    for entry in entries.chunks(32).take_while(|entry| entry[0] != 0).filter(|entry| matches!(entry[0], 0x81 | 0x82)) {
        let bytes = volume.chain(number(entry, 20, 4) as u32, "a table");
        if entry[0] == 0x81 {
            bitmap = bytes;
        }
    }
    volume.exfat_directory("", &entries);
    for index in 0..clusters {
        let is_marked = bitmap[index / 8] >> (index % 8) & 1 != 0;
        let is_used = volume.used.contains(&(index as u32 + 2));
        assert!(if is_strict { is_marked == is_used } else { is_marked || !is_used }, "cluster {}", index + 2);
    }
    volume.tree
}

impl Volume {
    fn entry(&self, cluster: u32) -> u32 {
        let at = self.table + cluster as usize * self.bits / 8;
        match self.bits {
            12 => (number(&self.bytes, at, 2) >> (cluster % 2 * 4)) as u32 & 0xfff,
            16 => number(&self.bytes, at, 2) as u32,
            _ => number(&self.bytes, at, 4) as u32 & if self.is_exfat { u32::MAX } else { 0x0fff_ffff },
        }
    }

    fn take(&mut self, cluster: u32, path: &str) -> &[u8] {
        assert!((2..self.clusters as u32 + 2).contains(&cluster), "{path} has cluster {cluster}");
        assert!(self.used.insert(cluster), "{path} has cluster {cluster}, as something else has");
        &self.bytes[self.data + (cluster as usize - 2) * self.cluster..][..self.cluster]
    }

    fn chain(&mut self, first: u32, path: &str) -> Vec<u8> {
        let mut out = Vec::new();
        let last = match self.bits {
            12 => 0xff8,
            16 => 0xfff8,
            _ if self.is_exfat => 0xffff_fff8,
            _ => 0x0fff_fff8,
        };
        let mut cluster = first;
        while first != 0 && cluster < last {
            // Where it goes on for what was not saved, it may end at a free one.
            if !self.is_strict && cluster == 0 {
                break;
            }
            out.extend_from_slice(self.take(cluster, path));
            cluster = self.entry(cluster);
        }
        out
    }

    fn content(&self, mut bytes: Vec<u8>, len: usize, path: &str) -> Vec<u8> {
        if self.is_strict {
            assert_eq!(bytes.len(), len.next_multiple_of(self.cluster), "the clusters of {path}");
        }
        assert!(bytes.len() >= len, "{path} has {} of {len} bytes", bytes.len());
        bytes.truncate(len);
        bytes
    }

    fn fat_directory(&mut self, path: &str, entries: &[u8], own: u32) {
        let mut shorts = BTreeSet::new();
        let mut names = BTreeSet::new();
        let mut long = Vec::new();
        let mut entries = entries.chunks(32);
        for entry in entries.by_ref().take_while(|entry| entry[0] != 0) {
            if entry[0] == 0xe5 || entry[11] == 8 {
                assert!(!self.is_strict || long.is_empty(), "a long name without a short one in {path}");
                long.clear();
                continue;
            }
            if entry[11] == 0x0f {
                if entry[0] & 0x40 != 0 {
                    long.clear();
                }
                let units = [1..11, 14..26, 28..32].into_iter().flat_map(|range| entry[range].chunks(2));
                let part: Vec<u16> = units.map(|unit| u16::from_le_bytes([unit[0], unit[1]])).collect();
                long.push((entry[0] & 0x3f, entry[13], part));
                continue;
            }
            let short: String = entry[..11].iter().map(|byte| char::from(*byte)).collect();
            assert!(shorts.insert(short.clone()), "{short} is in {path} twice");
            let sum = entry[..11].iter().fold(0u8, |sum, byte| sum.rotate_right(1).wrapping_add(*byte));
            let is_whole = long.iter().rev().enumerate().all(|(i, (order, of, _))| usize::from(*order) == i + 1 && *of == sum);
            assert!(!self.is_strict || is_whole, "the long name of {short} in {path}");
            let name = if long.is_empty() || !is_whole {
                let (base, extension) = (short[..8].trim_end(), short[8..].trim_end());
                if extension.is_empty() { base.into() } else { format!("{base}.{extension}") }
            } else {
                let units: Vec<u16> = long.iter().rev().flat_map(|(_, _, part)| part.iter().copied()).take_while(|unit| *unit != 0).collect();
                String::from_utf16(&units).unwrap()
            };
            long.clear();
            let first = (number(entry, 26, 2) | if self.bits == 32 { number(entry, 20, 2) << 16 } else { 0 }) as u32;
            if name == "." || name == ".." {
                if name == "." {
                    assert_eq!(first, own, "{path}");
                }
                continue;
            }
            assert!(names.insert(name.to_uppercase()), "{name} is in {path} twice");
            let path = if path.is_empty() { name } else { format!("{path}/{name}") };
            let bytes = self.chain(first, &path);
            if entry[11] & 0x10 != 0 {
                assert_eq!(number(&bytes, 32 + 26, 2) as u32, own & 0xffff, "`..` of {path}");
                self.tree.insert(path.clone(), None);
                self.fat_directory(&path, &bytes, first);
            } else {
                let content = self.content(bytes, number(entry, 28, 4), &path);
                self.tree.insert(path, Some(content));
            }
        }
        assert!(!self.is_strict || entries.all(|entry| entry[0] == 0), "entries after the end of {path}");
    }

    fn exfat_directory(&mut self, path: &str, entries: &[u8]) {
        let mut names = BTreeSet::new();
        let entries: Vec<_> = entries.chunks(32).take_while(|entry| entry[0] != 0).collect();
        let mut at = 0;
        while at < entries.len() {
            let file = entries[at];
            at += 1;
            if file[0] != 0x85 {
                assert!(!self.is_strict || file[0] < 0xc0, "an entry in {path} that is of nothing");
                continue;
            }
            let end = at + usize::from(file[1]);
            assert!(!self.is_strict || end <= entries.len(), "a set in {path} is cut off");
            let set = &entries[at - 1..end.min(entries.len())];
            let covered = set.iter().flat_map(|entry| entry.iter()).enumerate().filter(|(i, _)| !matches!(i, 2 | 3));
            let sum = covered.fold(0u16, |sum, (_, byte)| sum.rotate_right(1).wrapping_add((*byte).into()));
            at += set.len() - 1;
            if usize::from(sum) != number(file, 2, 2) {
                // Only in part on the medium, so it is not there yet.
                assert!(!self.is_strict, "the checksum of a set in {path}");
                continue;
            }
            let stream = set[1];
            let units = set[2..].iter().flat_map(|entry| entry[2..].chunks(2)).map(|unit| u16::from_le_bytes([unit[0], unit[1]]));
            let name = String::from_utf16(&units.take(stream[3].into()).collect::<Vec<_>>()).unwrap();
            assert!(names.insert(name.to_uppercase()), "{name} is in {path} twice");
            let path = if path.is_empty() { name } else { format!("{path}/{name}") };
            let (valid, len) = (number(stream, 8, 8), number(stream, 24, 8));
            assert!(valid <= len);
            let first = number(stream, 20, 4) as u32;
            let bytes = if stream[1] & 2 != 0 {
                let clusters = first..first + len.div_ceil(self.cluster) as u32;
                clusters.flat_map(|cluster| self.take(cluster, &path).to_vec()).collect()
            } else {
                self.chain(first, &path)
            };
            let mut content = self.content(bytes, len, &path);
            if file[4] & 0x10 != 0 {
                assert_eq!((valid, len % self.cluster), (len, 0), "{path}");
                self.tree.insert(path.clone(), None);
                self.exfat_directory(&path, &content);
            } else {
                content[valid..].fill(0);
                self.tree.insert(path, Some(content));
            }
        }
    }
}
