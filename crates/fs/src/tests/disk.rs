/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A block device in memory, and the images of `tools/gen_images.py`.
 */

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex as StdMutex, Once};

use devkit::device::block::{BlockDevice, Driver, Info, Kind, MediaInfo, Medium, Session};
use devkit::device::{self, Error};
use devkit::heap::{Caps, HeapRegion, add_region};
use devkit::sync::Signal;
use devkit::{IoSlice, IoSliceMut};

pub const BLOCK: usize = 512;

/// The blocks that are not all zeros.
#[derive(Clone)]
pub struct Image {
    pub blocks: u64,
    data: BTreeMap<u64, [u8; BLOCK]>,
}

impl Image {
    pub fn zeroed(blocks: u64) -> Self {
        Self { blocks, data: BTreeMap::new() }
    }

    pub fn unpack(mut packed: &[u8]) -> Self {
        let mut take = |len: usize| packed.split_off(..len).unwrap();
        let blocks = u32::from_le_bytes(take(4).try_into().unwrap()).into();
        let mut image = Self::zeroed(blocks);
        while !packed.is_empty() {
            let mut take = |len: usize| packed.split_off(..len).unwrap();
            let lba = u32::from_le_bytes(take(4).try_into().unwrap());
            let len = u16::from_le_bytes(take(2).try_into().unwrap());
            image.block(lba.into())[..len.into()].copy_from_slice(take(len.into()));
        }
        image
    }

    pub fn block(&mut self, lba: u64) -> &mut [u8; BLOCK] {
        self.data.entry(lba).or_insert([0; BLOCK])
    }

    /// Moves it to `lba` of a medium with as much room after it as before.
    pub fn moved(self, lba: u64) -> Self {
        let data = self.data.into_iter().map(|(at, block)| (at + lba, block)).collect();
        Self { blocks: self.blocks + 2 * lba, data }
    }

    /// Changes the bytes at `offset`.
    pub fn patch(&mut self, offset: usize, bytes: &[u8]) {
        for (i, byte) in bytes.iter().enumerate() {
            self.block(((offset + i) / BLOCK) as u64)[(offset + i) % BLOCK] = *byte;
        }
    }

    pub fn bytes(&self, offset: usize, len: usize) -> Vec<u8> {
        let byte = |at: usize| self.data.get(&((at / BLOCK) as u64)).map_or(0, |block| block[at % BLOCK]);
        (offset..offset + len).map(byte).collect()
    }
}

struct State {
    image: Image,
    reads: Vec<(u64, usize)>,
}

struct Fake {
    info: Info,
    state: Arc<StdMutex<State>>,
    remove: Arc<Signal<()>>,
    inserted: Arc<Signal<()>>,
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, medium: &Medium) {
        loop {
            let blocks = self.state.lock().unwrap().image.blocks;
            medium.inserted(MediaInfo { block_size: BLOCK, blocks, read_only: false });
            self.inserted.signal(());
            self.remove.wait_async().await;
            medium.removed().await;
        }
    }

    async fn read(&self, lba: u64, mut out: IoSliceMut<'_>) -> device::Result<()> {
        let mut state = self.state.lock().unwrap();
        state.reads.push((lba, out.len() / BLOCK));
        for (i, block) in out.chunks_mut(BLOCK).enumerate() {
            block.copy_from_slice(state.image.data.get(&(lba + i as u64)).unwrap_or(&[0; BLOCK]));
        }
        Ok(())
    }

    async fn write(&self, _lba: u64, _data: IoSlice<'_>) -> device::Result<()> {
        Err(Error::Unsupported)
    }
}

pub struct Disk {
    pub device: BlockDevice,
    state: Arc<StdMutex<State>>,
    remove: Arc<Signal<()>>,
    inserted: Arc<Signal<()>>,
}

impl Disk {
    pub fn new(image: Image) -> Self {
        static START: Once = Once::new();
        START.call_once(|| {
            let memory = Box::leak(vec![0u64; 512 * 1024].into_boxed_slice());
            let region = HeapRegion {
                start: memory.as_mut_ptr().cast(),
                len: memory.len() * 8,
                caps: Caps::DEFAULT | Caps::INTERNAL | Caps::DMA,
                cache_line: 1,
            };
            unsafe { add_region(region) }.unwrap();
            device::start().unwrap();
        });
        let state = Arc::new(StdMutex::new(State { image, reads: Vec::new() }));
        let (remove, inserted) = <(Arc<Signal<()>>, Arc<Signal<()>>)>::default();
        let device = BlockDevice::register(Fake {
            info: Info { kind: Kind::SdCard, removable: true },
            state: state.clone(),
            remove: remove.clone(),
            inserted: inserted.clone(),
        });
        inserted.wait();
        Self { device, state, remove, inserted }
    }

    pub fn open(&self) -> Session {
        self.device.open().unwrap()
    }

    /// Takes the medium out and puts it back.
    pub fn swap(&self) {
        self.remove.signal(());
        self.inserted.wait();
    }

    /// The first block and the number of each read since the last call.
    pub fn reads(&self) -> Vec<(u64, usize)> {
        std::mem::take(&mut self.state.lock().unwrap().reads)
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        self.device.remove();
    }
}
