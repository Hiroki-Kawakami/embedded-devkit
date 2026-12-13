/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::alloc::{AllocError, Allocator, Layout as MemoryLayout};
use core::future::Future;
use core::ptr::NonNull;

use super::Result;
use crate::heap::Caps;
use crate::sync::{Mutex, MutexGuard};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Width {
    One,
    Four,
    Eight,
}

/// How a slot of a host is driven.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    pub slot: u8,
    pub width: Width,
    pub frequency_hz: u32,
}

/// The response a command has, by the names of the SD specifications.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Response {
    None,
    R1,
    /// R1, then busy on DAT0 until the card is done.
    R1b,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Command {
    pub index: u8,
    pub argument: u32,
    pub response: Response,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Read,
    Write,
}

/// The data of a command: the first `len` bytes of `buffer`, in blocks of
/// `block_size`, which `len` is a multiple of.
pub struct Data {
    pub buffer: Buffer,
    pub len: usize,
    pub block_size: usize,
    pub direction: Direction,
}

/// What a host needs of the memory it moves data to and from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Layout {
    pub align: usize,
    pub caps: Caps,
}

impl Layout {
    /// From memory that also has `caps`, such as `Caps::INTERNAL`.
    pub fn allocate(&self, len: usize, caps: Caps) -> core::result::Result<Buffer, AllocError> {
        let caps = self.caps | caps | Caps::CACHE_ALIGNED;
        let layout = MemoryLayout::from_size_align(len, self.align).map_err(|_| AllocError)?;
        let ptr = caps.allocate_zeroed(layout)?;
        Ok(Buffer { ptr: ptr.cast(), layout, caps })
    }
}

/// Memory that a host moves data to and from past the CPU's caches. It shares
/// no cache line with other memory.
pub struct Buffer {
    ptr: NonNull<u8>,
    layout: MemoryLayout,
    caps: Caps,
}

unsafe impl Send for Buffer {}
unsafe impl Sync for Buffer {}

impl Buffer {
    /// Memory allocated elsewhere, if it has what `layout` asks for and was
    /// allocated with `Caps::CACHE_ALIGNED`. Otherwise it is given back.
    pub fn from_box(memory: Box<[u8], Caps>, layout: &Layout) -> core::result::Result<Self, Box<[u8], Caps>> {
        let caps = *Box::allocator(&memory);
        if !caps.contains(layout.caps | Caps::CACHE_ALIGNED) || memory.as_ptr().addr() % layout.align != 0 {
            return Err(memory);
        }
        let len = memory.len();
        let (ptr, caps) = Box::into_raw_with_allocator(memory);
        let ptr = NonNull::new(ptr.cast::<u8>()).unwrap_or(NonNull::dangling());
        Ok(Self { ptr, layout: MemoryLayout::array::<u8>(len).unwrap_or(MemoryLayout::new::<()>()), caps })
    }

    pub fn len(&self) -> usize {
        self.layout.size()
    }

    pub fn is_empty(&self) -> bool {
        self.layout.size() == 0
    }

    pub fn bytes(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.ptr.as_ptr(), self.layout.size()) }
    }

    pub fn bytes_mut(&mut self) -> &mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.layout.size()) }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        if self.layout.size() != 0 {
            unsafe { self.caps.deallocate(self.ptr, self.layout) };
        }
    }
}

/// A controller of SD buses, with one or more slots. A command to a slot runs
/// with its `Config`. The first command to a slot, and each CMD0, follows 74
/// clocks for the card to start.
pub trait Host: Send + 'static {
    type CardInterrupt: CardInterrupt;

    fn layout(&self) -> Layout;

    /// The response, in `[0]` unless it is `R2`. `Timeout` if the card does
    /// not respond, `Bus` for a CRC error.
    fn command(&mut self, config: &Config, command: &Command) -> impl Future<Output = Result<[u32; 4]>> + Send;

    /// A command with data, which gives the buffer back however it ends.
    /// `InvalidArgument` for a buffer that `layout` does not allow, or a `len`
    /// that is not a multiple of `block_size` or is past the buffer.
    fn transfer(
        &mut self,
        config: &Config,
        command: &Command,
        data: Data,
    ) -> impl Future<Output = (Result<[u32; 4]>, Buffer)> + Send;

    /// Waits for the interrupts of the SDIO card in `slot`.
    fn card_interrupt(&mut self, slot: u8) -> Result<Self::CardInterrupt>;
}

/// Waits without the host, so that commands go on meanwhile.
pub trait CardInterrupt: Clone + Send + Sync + 'static {
    /// Returns once the card holds DAT1 low for an interrupt, at once if it
    /// does already.
    fn wait(&self) -> impl Future<Output = Result<()>> + Send;
}

pub struct SharedHost<H> {
    host: Mutex<H>,
    layout: Layout,
}

impl<H: Host> SharedHost<H> {
    pub fn new(host: H) -> Arc<Self> {
        let layout = host.layout();
        Arc::new(Self { host: Mutex::new(host), layout })
    }

    pub fn layout(&self) -> Layout {
        self.layout
    }

    pub async fn lock(&self) -> MutexGuard<'_, H> {
        self.host.lock_async().await
    }
}

/// A slot of a shared host, with how it is driven.
pub struct Slot<H> {
    host: Arc<SharedHost<H>>,
    config: Config,
}

impl<H: Host> Slot<H> {
    pub fn new(host: Arc<SharedHost<H>>, config: Config) -> Self {
        Self { host, config }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn set_width(&mut self, width: Width) {
        self.config.width = width;
    }

    pub fn set_frequency(&mut self, frequency_hz: u32) {
        self.config.frequency_hz = frequency_hz;
    }

    pub fn host(&self) -> &Arc<SharedHost<H>> {
        &self.host
    }

    pub async fn command(&self, command: &Command) -> Result<[u32; 4]> {
        self.host.lock().await.command(&self.config, command).await
    }

    pub async fn transfer(&self, command: &Command, data: Data) -> (Result<[u32; 4]>, Buffer) {
        self.host.lock().await.transfer(&self.config, command, data).await
    }

    pub async fn card_interrupt(&self) -> Result<H::CardInterrupt> {
        self.host.lock().await.card_interrupt(self.config.slot)
    }
}
