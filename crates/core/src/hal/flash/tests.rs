/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::future::Future;
use std::pin::pin;
use std::sync::{Arc, Mutex as StdMutex};
use std::task::{Context, Poll, Waker};

use super::*;
use crate::executor::block_on;

const SIZE: usize = 0x4000;
const SECTOR: usize = 0x1000;
const PAGE: usize = 0x100;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Op {
    Program(usize),
    Erase(usize),
}

#[derive(Clone)]
struct Fake {
    data: Arc<StdMutex<Vec<u8>>>,
    ops: Arc<StdMutex<Vec<Op>>>,
}

impl Fake {
    fn new() -> Self {
        Self { data: Arc::new(StdMutex::new(vec![0xff; SIZE])), ops: Arc::default() }
    }

    fn take_ops(&self) -> Vec<Op> {
        core::mem::take(&mut self.ops.lock().unwrap())
    }
}

impl Flash for Fake {
    fn size(&self) -> usize {
        SIZE
    }

    fn erase_size(&self) -> usize {
        SECTOR
    }

    fn page_size(&self) -> usize {
        PAGE
    }

    async fn read(&self, offset: usize, buf: &mut [u8]) -> Result<()> {
        buf.copy_from_slice(&self.data.lock().unwrap()[offset..offset + buf.len()]);
        Ok(())
    }

    async fn program(&self, offset: usize, data: &[u8]) -> Result<()> {
        assert!(offset % PAGE == 0 && data.len() == PAGE);
        self.ops.lock().unwrap().push(Op::Program(offset));
        for (byte, new) in self.data.lock().unwrap()[offset..offset + PAGE].iter_mut().zip(data) {
            *byte &= new;
        }
        Ok(())
    }

    async fn erase(&self, offset: usize) -> Result<()> {
        assert!(offset % SECTOR == 0);
        self.ops.lock().unwrap().push(Op::Erase(offset));
        self.data.lock().unwrap()[offset..offset + SECTOR].fill(0xff);
        Ok(())
    }
}

impl MappedFlash for Fake {
    fn map(&self, offset: usize, _: usize) -> Result<*const u8> {
        Ok(unsafe { self.data.lock().unwrap().as_ptr().add(offset) })
    }

    fn unmap(&self, _: usize, _: usize) {}
}

fn shared() -> (Fake, SharedFlash) {
    let fake = Fake::new();
    (fake.clone(), SharedFlash::mapped(fake))
}

fn read(flash: &SharedFlash, offset: usize, len: usize) -> Vec<u8> {
    let mut buf = vec![0; len];
    block_on(flash.read(offset, &mut buf)).unwrap();
    buf
}

#[test]
fn writes_across_pages_and_leaves_the_rest() {
    let (fake, flash) = shared();
    let data: Vec<u8> = (0..300).map(|i| i as u8).collect();
    block_on(flash.write(0xf0, &data)).unwrap();
    assert_eq!(fake.take_ops(), [Op::Program(0), Op::Program(0x100), Op::Program(0x200)]);
    assert_eq!(read(&flash, 0xf0, 300), data);
    assert!(read(&flash, 0, 0xf0).iter().all(|&b| b == 0xff));
    assert!(read(&flash, 0xf0 + 300, 0x100).iter().all(|&b| b == 0xff));
}

#[test]
fn writing_only_clears_bits() {
    let (_, flash) = shared();
    block_on(flash.write(8, &[0x0f])).unwrap();
    block_on(flash.write(8, &[0xf3])).unwrap();
    assert_eq!(read(&flash, 8, 1), [0x03]);
}

#[test]
fn erases_sector_by_sector() {
    let (fake, flash) = shared();
    block_on(flash.write(0x1800, &[0; 4])).unwrap();
    fake.take_ops();
    block_on(flash.erase(0x1000, 0x2000)).unwrap();
    assert_eq!(fake.take_ops(), [Op::Erase(0x1000), Op::Erase(0x2000)]);
    assert_eq!(read(&flash, 0x1800, 4), [0xff; 4]);
}

#[test]
fn rejects_what_is_out_of_range_or_unaligned() {
    let (_, flash) = shared();
    assert_eq!(block_on(flash.write(SIZE - 1, &[0, 0])), Err(Error::InvalidArgument));
    assert_eq!(block_on(flash.write(usize::MAX, &[0])), Err(Error::InvalidArgument));
    assert_eq!(block_on(flash.erase(0x800, SECTOR)), Err(Error::InvalidArgument));
    assert_eq!(block_on(flash.erase(0, 0x800)), Err(Error::InvalidArgument));
    assert_eq!(block_on(flash.erase(0, SIZE + SECTOR)), Err(Error::InvalidArgument));
    assert!(flash.map(SIZE, 1).is_err());
}

#[test]
fn keeps_what_is_mapped() {
    let (_, flash) = shared();
    block_on(flash.write(0x1000, b"abcd")).unwrap();
    let mapping = flash.map(0x1000, 4).unwrap();
    assert_eq!(&*mapping, b"abcd");
    assert_eq!(block_on(flash.erase(0x1000, SECTOR)), Err(Error::InUse));
    assert_eq!(block_on(flash.write(0x1003, &[0])), Err(Error::InUse));
    block_on(flash.write(0x1004, &[0])).unwrap();
    drop(mapping);
    block_on(flash.erase(0x1000, SECTOR)).unwrap();
}

#[test]
fn keeps_what_it_was_told_to() {
    let flash = SharedFlash::mapped(Fake::new()).keep(0..0x1000);
    assert_eq!(block_on(flash.erase(0, SECTOR)), Err(Error::InUse));
    block_on(flash.erase(SECTOR, SECTOR)).unwrap();
}

#[test]
fn does_not_map_what_is_written() {
    let (_, flash) = shared();
    let data = vec![0; 3 * PAGE];
    let mut write = pin!(flash.write(0, &data));
    let mut cx = Context::from_waker(Waker::noop());
    assert!(write.as_mut().poll(&mut cx).is_pending());
    assert!(matches!(flash.map(0x200, 1), Err(Error::InUse)));
    flash.map(0x300, 1).unwrap();
    while write.as_mut().poll(&mut cx).is_pending() {}
    flash.map(0x200, 1).unwrap();
}

#[test]
fn returns_pending_between_pages_and_sectors() {
    let (_, flash) = shared();
    let data = vec![0; 2 * PAGE];
    let mut cx = Context::from_waker(Waker::noop());
    let mut write = pin!(flash.write(0, &data));
    let mut pending = 0;
    while let Poll::Pending = write.as_mut().poll(&mut cx) {
        pending += 1;
    }
    assert_eq!(pending, 1);
    let mut erase = pin!(flash.erase(0, 3 * SECTOR));
    let mut pending = 0;
    while let Poll::Pending = erase.as_mut().poll(&mut cx) {
        pending += 1;
    }
    assert_eq!(pending, 2);
}

#[test]
fn cannot_map_an_unmapped_flash() {
    let flash = SharedFlash::new(Fake::new());
    assert!(matches!(flash.map(0, 1), Err(Error::Unsupported)));
}
