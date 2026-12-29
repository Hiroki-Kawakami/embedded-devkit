/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use devkit::executor::block_on;

use crate::path::{below, normalize};
use crate::*;

/// Every path is a file that has the path itself.
#[derive(Clone, Default)]
struct Echo(Arc<Shared>);

#[derive(Default)]
struct Shared {
    /// How many bytes can be read without waiting.
    ready: AtomicUsize,
    waits: AtomicUsize,
    is_unmounted: AtomicBool,
}

impl FileSystem for Echo {
    fn open<'a>(&'a self, path: &'a str, _options: &'a OpenOptions) -> BoxFuture<'a, Result<Box<dyn FileNode>>> {
        let file = EchoFile { shared: self.0.clone(), path: path.into() };
        Box::pin(async { Ok(Box::new(file) as Box<dyn FileNode>) })
    }

    fn read_dir<'a>(&'a self, _path: &'a str) -> BoxFuture<'a, Result<Box<dyn Directory>>> {
        Box::pin(async { Err(Error::NotADirectory) })
    }

    fn metadata<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Metadata>> {
        Box::pin(async { Ok(Metadata::new(FileType::File, path.len() as u64, None)) })
    }

    fn unmount(&self) -> BoxFuture<'_, Result<()>> {
        self.0.is_unmounted.store(true, Ordering::Relaxed);
        Box::pin(async { Ok(()) })
    }
}

struct EchoFile {
    shared: Arc<Shared>,
    path: String,
}

impl EchoFile {
    fn read(&self, offset: u64, end: usize, buffer: &mut [u8]) -> usize {
        let rest = self.path.as_bytes()[..end].get(offset as usize..).unwrap_or_default();
        let len = rest.len().min(buffer.len());
        buffer[..len].copy_from_slice(&rest[..len]);
        len
    }
}

impl FileNode for EchoFile {
    fn try_read_at(&self, offset: u64, buffer: &mut [u8]) -> Option<Result<usize>> {
        let ready = self.shared.ready.load(Ordering::Relaxed).min(self.path.len());
        Some(self.read(offset, ready, buffer)).filter(|len| *len > 0).map(Ok)
    }

    fn read_at<'a>(&'a self, offset: u64, mut buffer: ReadBuffer<'a>) -> BoxFuture<'a, Result<usize>> {
        self.shared.waits.fetch_add(1, Ordering::Relaxed);
        Box::pin(async move { Ok(self.read(offset, self.path.len(), &mut buffer)) })
    }

    fn metadata(&self) -> BoxFuture<'_, Result<Metadata>> {
        Box::pin(async { Ok(Metadata::new(FileType::File, self.path.len() as u64, None)) })
    }
}

fn read(path: &str) -> Result<String> {
    let mut file = File::open(path)?;
    let mut buffer = vec![0; file.metadata()?.len() as usize];
    file.read_exact(&mut buffer)?;
    Ok(String::from_utf8(buffer).unwrap())
}

#[test]
fn paths_are_absolute() {
    for (path, expected) in [
        ("/", ""),
        ("/a", "a"),
        ("//a/./b//", "a/b"),
        ("/a/../b", "b"),
        ("/a/b/..", "a"),
        ("/../..", ""),
        ("/a..b/...", "a..b/..."),
    ] {
        assert_eq!(normalize(path).as_deref(), Ok(expected));
    }
    for path in ["", "a", "./a", "/a\0b"] {
        assert_eq!(normalize(path), Err(Error::InvalidInput));
    }
    assert_eq!(below("a/b", "a"), Some("b"));
    assert_eq!(below("a", "a"), Some(""));
    assert_eq!(below("ab", "a"), None);
    assert_eq!(below("ab", ""), Some("ab"));
}

#[test]
fn the_deepest_mount_has_a_path() {
    let outer = mount("/outer", Echo::default()).unwrap();
    let inner = mount("/outer/in/ner/", Echo::default()).unwrap();
    assert_eq!(inner.path(), "/outer/in/ner");
    assert_eq!(read("/outer/in/x").as_deref(), Ok("in/x"));
    assert_eq!(read("/outer/in/ner/x").as_deref(), Ok("x"));
    assert_eq!(read("/outer/in/ner/../nerd").as_deref(), Ok("in/nerd"));
    assert_eq!(metadata("/outer/abc").unwrap().len(), 3);
    assert_eq!(read_dir("/outer").err(), Some(Error::NotADirectory));
    assert_eq!(File::open("/outside/x").err(), Some(Error::NotFound));

    inner.unmount().unwrap();
    assert_eq!(read("/outer/in/ner/x").as_deref(), Ok("in/ner/x"));
    outer.unmount().unwrap();
}

#[test]
fn a_mount_stays_until_it_is_unmounted() {
    let echo = Echo::default();
    drop(mount("/stays", echo.clone()).unwrap());
    assert_eq!(mount("/stays", Echo::default()).err(), Some(Error::InUse));
    assert!(read("/stays/x").is_ok());
    let found = mounts().into_iter().find(|mount| mount.path() == "/stays").unwrap();
    let same = found.clone();
    found.unmount().unwrap();
    assert!(echo.0.is_unmounted.load(Ordering::Relaxed));
    assert_eq!(same.unmount(), Err(Error::Removed));
    assert_eq!(read("/stays/x"), Err(Error::NotFound));
    mount("/stays", Echo::default()).unwrap().unmount().unwrap();
}

#[test]
fn only_what_is_not_ready_is_waited_for() {
    let echo = Echo::default();
    let mount = mount("/ready", echo.clone()).unwrap();
    let mut file = File::open("/ready/0123456789").unwrap();
    echo.0.ready.store(6, Ordering::Relaxed);
    let mut buffer = [0; 4];
    assert_eq!(file.read(&mut buffer), Ok(4));
    assert_eq!(block_on(file.read_async(&mut buffer)), Ok(2));
    assert_eq!(&buffer, b"4523");
    assert_eq!(echo.0.waits.load(Ordering::Relaxed), 0);
    assert_eq!(block_on(file.read_async(&mut buffer)), Ok(4));
    assert_eq!(&buffer, b"6789");
    assert_eq!(echo.0.waits.load(Ordering::Relaxed), 1);
    assert_eq!(file.read(&mut buffer), Ok(0));
    mount.unmount().unwrap();
}

#[test]
fn the_position_moves() {
    let mount = mount("/seek", Echo::default()).unwrap();
    let mut file = File::open("/seek/0123456789").unwrap();
    let mut buffer = [0; 3];
    assert_eq!(file.seek(SeekFrom::End(-3)), Ok(7));
    file.read_exact(&mut buffer).unwrap();
    assert_eq!(&buffer, b"789");
    assert_eq!(file.read_at(&mut buffer, 1), Ok(3));
    assert_eq!(&buffer, b"123");
    assert_eq!(file.seek(SeekFrom::Current(-8)), Ok(2));
    assert_eq!(file.seek(SeekFrom::Current(-3)), Err(Error::InvalidInput));
    assert_eq!(block_on(file.seek_async(SeekFrom::Current(0))), Ok(2));
    assert_eq!(file.seek(SeekFrom::Start(100)), Ok(100));
    assert_eq!(file.read(&mut buffer), Ok(0));
    file.seek(SeekFrom::Start(8)).unwrap();
    assert_eq!(file.read_exact(&mut buffer), Err(Error::UnexpectedEof));
    mount.unmount().unwrap();
}
