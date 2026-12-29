/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::collections::BTreeMap;

use devkit::IoBuffer;
use devkit::device::block::Session;
use devkit::executor::block_on;
use devkit::time::SystemTime;

use super::disk::{BLOCK, Disk, Image};
use crate::block::{Format, MediaFormat, Volume, add_format};
use crate::*;

pub const IMAGES: [(Format, &[u8]); 4] = [
    (Format::Fat12, include_bytes!("images/fat12.bin")),
    (Format::Fat16, include_bytes!("images/fat16.bin")),
    (Format::Fat32, include_bytes!("images/fat32.bin")),
    (Format::ExFat, include_bytes!("images/exfat.bin")),
];
const MODIFIED: i64 = 1_700_000_000;
const INTERLEAVED: usize = 45_000;

pub fn image(format: Format) -> Image {
    Image::unpack(IMAGES.iter().find(|(f, _)| *f == format).unwrap().1)
}

fn open(session: Session) -> Result<Volume> {
    Volume::open(session)
}

/// What the script writes.
fn pattern(seed: usize, size: usize) -> Vec<u8> {
    let byte = |at: usize| {
        let (block, i) = (at / BLOCK, at % BLOCK);
        if i < 16 { (seed * 31 + block * 7 + (block >> 8) + i * 13) as u8 } else { 0 }
    };
    (0..size).map(byte).collect()
}

fn file(volume: &Volume, path: &str) -> Result<Box<dyn FileNode>> {
    block_on(volume.open(path, OpenOptions::new().read(true)))
}

fn read_at(node: &dyn FileNode, offset: usize, len: usize) -> Result<Vec<u8>> {
    let mut out = vec![0xaa; len];
    let read = block_on(node.read_at(offset as u64, ReadBuffer::Bytes(&mut out)))?;
    out.truncate(read);
    Ok(out)
}

fn read(volume: &Volume, path: &str) -> Result<Vec<u8>> {
    read_at(&*file(volume, path)?, 0, 100_000)
}

fn list(volume: &Volume, path: &str) -> Result<BTreeMap<String, Metadata>> {
    let mut directory = block_on(volume.read_dir(path))?;
    let mut entries = BTreeMap::new();
    while let Some(entry) = block_on(directory.next())? {
        if !entry.file_name().starts_with('.') {
            assert!(entries.insert(entry.file_name().into(), entry.metadata().clone()).is_none());
        }
    }
    Ok(entries)
}

#[test]
fn files_of_each_format() {
    for (format, packed) in IMAGES {
        let disk = Disk::new(Image::unpack(packed));
        let volume = open(disk.open()).unwrap();
        assert_eq!(volume.format(), format);
        let root = list(&volume, "").unwrap();
        let names: Vec<_> = root.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            [
                "A long name with spaces.txt",
                "EMPTY.BIN",
                "dir",
                "first.bin",
                "hello.txt",
                "hole.bin",
                "many",
                "second.bin",
                "whole.bin",
                "日本語のファイル.txt",
            ],
            "{format:?}"
        );
        assert!(root["dir"].is_dir() && root["hello.txt"].is_file());
        assert_eq!(root["first.bin"].len(), INTERLEAVED as u64);
        let modified = root["hello.txt"].modified().unwrap();
        if format == Format::ExFat {
            assert_eq!(modified, SystemTime::from_unix(MODIFIED));
        } else {
            // In the time of the place where the image was made.
            assert!((modified.unix_seconds() - MODIFIED).abs() <= 14 * 3600);
        }

        assert_eq!(read(&volume, "hello.txt").unwrap(), b"Hello, file system\n");
        assert_eq!(read(&volume, "EMPTY.BIN").unwrap(), b"");
        assert_eq!(read(&volume, "日本語のファイル.txt").unwrap(), "こんにちは\n".as_bytes());
        assert_eq!(read(&volume, "dir/Sub/deep.bin").unwrap(), pattern(3, 5000));
        assert!(read(&volume, "first.bin").unwrap() == pattern(1, INTERLEAVED));
        assert!(read(&volume, "second.bin").unwrap() == pattern(2, INTERLEAVED));
        assert!(read(&volume, "whole.bin").unwrap() == pattern(4, 40_000));
        let mut hole = vec![b'x'; 100];
        hole.resize(10_000, 0);
        assert!(read(&volume, "hole.bin").unwrap() == hole);

        let many = list(&volume, "many").unwrap();
        assert_eq!(many.len(), 100);
        for i in 0..100 {
            let name = format!("file number {i:03}.txt");
            assert!(many.contains_key(&name));
            assert_eq!(read(&volume, &format!("many/{name}")).unwrap(), format!("{i}\n").as_bytes());
        }
    }
}

#[test]
fn names_are_found_in_any_case() {
    for (format, packed) in IMAGES {
        let disk = Disk::new(Image::unpack(packed));
        let volume = open(disk.open()).unwrap();
        assert_eq!(read(&volume, "HELLO.TXT").unwrap(), b"Hello, file system\n");
        assert_eq!(read(&volume, "DIR/sub/Deep.BIN").unwrap().len(), 5000);
        assert_eq!(file(&volume, "hello.tx").err(), Some(Error::NotFound));
        assert_eq!(file(&volume, "dir").err(), Some(Error::IsADirectory));
        assert_eq!(file(&volume, "").err(), Some(Error::IsADirectory));
        assert_eq!(file(&volume, "hello.txt/x").err(), Some(Error::NotADirectory));
        assert_eq!(list(&volume, "hello.txt").err(), Some(Error::NotADirectory));
        assert!(block_on(volume.metadata("")).unwrap().is_dir());
        if format != Format::ExFat {
            assert_eq!(read(&volume, "alongn~3.txt").unwrap(), b"long\n");
        }
    }
}

#[test]
fn parts_of_files() {
    for (_, packed) in IMAGES {
        let disk = Disk::new(Image::unpack(packed));
        let volume = open(disk.open()).unwrap();
        for (path, seed, size) in [("first.bin", 1, INTERLEAVED), ("whole.bin", 4, 40_000)] {
            let expected = pattern(seed, size);
            // Back and forth, past the runs that are kept.
            let node = file(&volume, path).unwrap();
            for (offset, len) in [(44_000, 100), (0, 10), (39_000, 5000), (511, 2), (512, 8192), (1, 20_000), (size, 1)] {
                let end = (offset + len).min(size);
                assert!(read_at(&*node, offset, len).unwrap() == expected[offset.min(end)..end], "{path} {offset} {len}");
            }
            let mut buffer = IoBuffer::new(30_000).unwrap();
            for (offset, range) in [(0, 0..30_000), (512, 4..20_484), (1024, 2..20_002), (7, 0..9000)] {
                buffer.fill(0xaa);
                let slice = ReadBuffer::Io(buffer.slice_mut(range.clone()));
                assert_eq!(block_on(node.read_at(offset as u64, slice)), Ok(range.len()));
                assert!(buffer[range.clone()] == expected[offset..offset + range.len()], "{path} {offset}");
                assert!(buffer[..range.start].iter().chain(&buffer[range.end..]).all(|byte| *byte == 0xaa));
            }
        }
    }
}

#[test]
fn what_is_in_one_piece_is_read_at_once() {
    let disk = Disk::new(image(Format::ExFat));
    let volume = open(disk.open()).unwrap();
    let node = file(&volume, "whole.bin").unwrap();
    let mut buffer = IoBuffer::new(40_000).unwrap();
    disk.reads();
    assert_eq!(block_on(node.read_at(0, ReadBuffer::Io((&mut buffer).into()))), Ok(40_000));
    let reads = disk.reads();
    assert_eq!(reads[0].1, 40_000 / BLOCK);
    assert_eq!(reads.len(), 2, "{reads:?}");
}

#[test]
fn small_reads_do_not_wait_for_what_is_in_memory() {
    let disk = Disk::new(image(Format::Fat16));
    let mount = mount("/small", open(disk.open()).unwrap()).unwrap();
    let mut file = File::open("/small/whole.bin").unwrap();
    let mut out = vec![0; 40_000];
    disk.reads();
    for part in out.chunks_mut(7) {
        file.read_exact(part).unwrap();
    }
    assert!(out == pattern(4, 40_000));
    assert!(disk.reads().len() <= 40_000 / 4096 + 3);
    mount.unmount().unwrap();
}

#[test]
fn nothing_is_read_after_the_medium_is_removed() {
    let disk = Disk::new(image(Format::Fat12));
    let old = mount("/card", open(disk.open()).unwrap()).unwrap();
    let mut file = File::open("/card/hello.txt").unwrap();
    let mut entries = read_dir("/card/many").unwrap();
    let mut out = [0; 5];
    file.read_exact(&mut out).unwrap();
    assert!(entries.next().unwrap().is_ok());

    disk.swap();
    assert_eq!(file.read(&mut out), Err(Error::Removed));
    assert_eq!(file.metadata().err(), Some(Error::Removed));
    assert_eq!(entries.next(), Some(Err(Error::Removed)));
    assert_eq!(File::open("/card/hello.txt").err(), Some(Error::Removed));
    assert_eq!(metadata("/card"), Err(Error::Removed));

    old.unmount().unwrap();
    let new = mount("/card", open(disk.open()).unwrap()).unwrap();
    assert_eq!(file.read(&mut out), Err(Error::Removed));
    File::open("/card/hello.txt").unwrap().read_exact(&mut out).unwrap();
    new.unmount().unwrap();
}

#[test]
fn unmounting_frees_the_device() {
    let disk = Disk::new(image(Format::Fat12));
    let mount = mount("/free", open(disk.open()).unwrap()).unwrap();
    let mut file = File::open("/free/hello.txt").unwrap();
    file.read_exact(&mut [0; 5]).unwrap();
    assert!(disk.device.open().is_err());
    mount.unmount().unwrap();
    assert_eq!(file.read(&mut [0; 5]), Err(Error::Removed));
    drop(disk.open());
}

fn check(image: Image) {
    let disk = Disk::new(image);
    let volume = open(disk.open()).unwrap();
    assert_eq!(read(&volume, "hello.txt").unwrap(), b"Hello, file system\n");
    assert!(read(&volume, "first.bin").unwrap() == pattern(1, INTERLEAVED));
}

#[test]
fn volumes_in_partitions() {
    for (_, packed) in IMAGES {
        for start in [63u32, 2048] {
            let mut mbr = Image::unpack(packed).moved(start.into());
            mbr.patch(510, &[0x55, 0xaa]);
            // One without a file system comes first.
            mbr.patch(446 + 4, &[0x83, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]);
            mbr.patch(462 + 4, &[7, 0, 0, 0]);
            mbr.patch(462 + 8, &start.to_le_bytes());
            check(mbr);
        }

        let mut gpt = Image::unpack(packed).moved(2048);
        gpt.patch(510, &[0x55, 0xaa]);
        gpt.patch(446 + 4, &[0xee, 0, 0, 0, 1, 0, 0, 0]);
        gpt.patch(512, b"EFI PART");
        gpt.patch(512 + 72, &2u64.to_le_bytes());
        gpt.patch(512 + 80, &128u32.to_le_bytes());
        gpt.patch(512 + 84, &128u32.to_le_bytes());
        for (index, start) in [(0, 40u64), (5, 2048)] {
            gpt.patch(1024 + index * 128, &[1; 16]);
            gpt.patch(1024 + index * 128 + 32, &start.to_le_bytes());
        }
        check(gpt);
    }
}

#[test]
fn other_media_are_unformatted() {
    let mut mbr = Image::zeroed(100);
    mbr.patch(510, &[0x55, 0xaa]);
    mbr.patch(446 + 4, &[0x0c, 0, 0, 0, 200, 0, 0, 0]);
    for image in [Image::zeroed(100), mbr] {
        let disk = Disk::new(image);
        assert_eq!(open(disk.open()).err(), Some(Error::Unformatted));
        drop(disk.open());
    }
    // Cut off.
    for (_, packed) in IMAGES {
        let mut image = Image::unpack(packed);
        image.blocks /= 2;
        assert_eq!(open(Disk::new(image).open()).err(), Some(Error::Unformatted));
    }
}

/// A medium that begins with `MARK` has nothing but a root.
struct Bare;

const MARK: &[u8] = b"nothing but a root";

struct Root(Session);

impl MediaFormat for Bare {
    fn is_on<'a>(&'a self, session: &'a Session) -> BoxFuture<'a, Result<bool>> {
        Box::pin(async {
            let mut block = IoBuffer::new(BLOCK).unwrap();
            session.read(0, &mut block).await?;
            Ok(block.starts_with(MARK))
        })
    }

    fn open(&self, session: Session) -> BoxFuture<'_, Result<Box<dyn FileSystem>>> {
        Box::pin(async { Ok(Box::new(Root(session)) as Box<dyn FileSystem>) })
    }
}

impl FileSystem for Root {
    fn open<'a>(&'a self, _: &'a str, _: &'a OpenOptions) -> BoxFuture<'a, Result<Box<dyn FileNode>>> {
        Box::pin(async { Err(Error::NotFound) })
    }

    fn read_dir<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Box<dyn Directory>>> {
        Box::pin(async { Err(Error::Unsupported) })
    }

    fn metadata<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Metadata>> {
        Box::pin(async { Ok(Metadata::new(FileType::Directory, self.0.info().blocks, None)) })
    }

    fn unmount(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(async { Ok(()) })
    }
}

#[test]
fn formats_can_be_added() {
    let mut marked = Image::zeroed(100);
    marked.patch(0, MARK);
    let disk = Disk::new(marked);
    assert_eq!(crate::block::open(disk.open()).err(), Some(Error::Unformatted));
    add_format(&Bare);
    let bare = mount("/bare", crate::block::open(disk.open()).unwrap()).unwrap();
    assert_eq!(metadata("/bare").unwrap().len(), 100);
    assert_eq!(create_dir("/bare/x"), Err(Error::Unsupported));
    bare.unmount().unwrap();
    let other = Disk::new(image(Format::Fat16));
    let volume = crate::block::open(other.open()).unwrap();
    assert!(block_on(volume.metadata("hello.txt")).unwrap().is_file());
}

/// The offset of the table in the image, of FAT32 or exFAT.
fn table(image: &Image) -> usize {
    let at = |offset, len: usize| image.bytes(offset, len).iter().rev().fold(0, |n, byte| n << 8 | usize::from(*byte));
    if image.bytes(3, 5) == b"EXFAT" { at(80, 4) * BLOCK } else { at(14, 2) * BLOCK }
}

#[test]
fn broken_chains_are_errors() {
    for format in [Format::Fat32, Format::ExFat] {
        let whole = image(format);
        let table = table(&whole);
        for entry in [0u32, 1, 0x0fff_fff7, 3] {
            // All clusters go on at the same one: a loop, or nowhere.
            let mut broken = whole.clone();
            for cluster in 2..2000 {
                broken.patch(table + cluster * 4, &entry.to_le_bytes());
            }
            let disk = Disk::new(broken);
            let volume = open(disk.open()).unwrap();
            let root = list(&volume, "");
            let first = read(&volume, "first.bin");
            assert!(root.is_err() || first.is_err() || first.unwrap() != pattern(1, INTERLEAVED));
        }
    }
}

#[test]
fn damaged_volumes_do_not_panic() {
    for (_, packed) in IMAGES {
        let whole = Image::unpack(packed);
        let mut random = 1u32;
        let mut next = move |below: u32| {
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            random % below
        };
        for _ in 0..150 {
            let mut damaged = whole.clone();
            for _ in 0..1 + next(40) {
                // Mostly where the tables and directories are.
                let below = if next(2) == 0 { 512 } else { 600 * BLOCK as u32 };
                damaged.patch(next(below) as usize, &[next(256) as u8]);
            }
            let disk = Disk::new(damaged);
            let Ok(volume) = open(disk.open()) else { continue };
            let mut directory = block_on(volume.read_dir("")).unwrap();
            for _ in 0..200 {
                let Ok(Some(entry)) = block_on(directory.next()) else { break };
                let _ = read(&volume, entry.file_name());
                let _ = list_some(&volume, entry.file_name());
            }
        }
    }
}

fn list_some(volume: &Volume, path: &str) -> Result<()> {
    let mut directory = block_on(volume.read_dir(path))?;
    for _ in 0..200 {
        if block_on(directory.next())?.is_none() {
            break;
        }
    }
    Ok(())
}
