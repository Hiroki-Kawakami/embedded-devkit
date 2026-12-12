/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use core::future::Future;
use core::ops::{Deref, Range};
use core::pin::Pin;
use core::sync::atomic::{AtomicPtr, Ordering};
use core::task::{Context, Poll};

use super::{Error, Result};
use crate::sync::Mutex;

/// A NOR flash, by offsets from its start. What its users need is in
/// [`SharedFlash`].
pub trait Flash: Send + Sync + 'static {
    fn size(&self) -> usize;

    /// What `erase` erases, a power of two.
    fn erase_size(&self) -> usize;

    /// What `program` writes, a power of two.
    fn page_size(&self) -> usize;

    fn read(&self, offset: usize, buf: &mut [u8]) -> impl Future<Output = Result<()>> + Send;

    /// Clears the bits that are 0 in `data`, which is a whole page in RAM, at a
    /// multiple of `page_size`.
    fn program(&self, offset: usize, data: &[u8]) -> impl Future<Output = Result<()>> + Send;

    /// Sets all bits of the `erase_size` bytes at `offset`, a multiple of it.
    fn erase(&self, offset: usize) -> impl Future<Output = Result<()>> + Send;
}

/// A flash that can be read through the address space.
pub trait MappedFlash: Flash {
    /// Where `len` bytes at `offset` can be read until `unmap`. Fails if the
    /// address space has no room for them.
    fn map(&self, offset: usize, len: usize) -> Result<*const u8>;

    fn unmap(&self, offset: usize, len: usize);
}

type BoxFuture<'a> = Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;

trait DynFlash: Send + Sync {
    fn size(&self) -> usize;
    fn erase_size(&self) -> usize;
    fn page_size(&self) -> usize;
    fn read<'a>(&'a self, offset: usize, buf: &'a mut [u8]) -> BoxFuture<'a>;
    fn program<'a>(&'a self, offset: usize, data: &'a [u8]) -> BoxFuture<'a>;
    fn erase(&self, offset: usize) -> BoxFuture<'_>;
    fn map(&self, offset: usize, len: usize) -> Result<*const u8>;
    fn unmap(&self, offset: usize, len: usize);
}

struct Unmapped<F>(F);
struct Mapped<F>(F);

macro_rules! forward {
    () => {
        fn size(&self) -> usize {
            self.0.size()
        }

        fn erase_size(&self) -> usize {
            self.0.erase_size()
        }

        fn page_size(&self) -> usize {
            self.0.page_size()
        }

        fn read<'a>(&'a self, offset: usize, buf: &'a mut [u8]) -> BoxFuture<'a> {
            Box::pin(self.0.read(offset, buf))
        }

        fn program<'a>(&'a self, offset: usize, data: &'a [u8]) -> BoxFuture<'a> {
            Box::pin(self.0.program(offset, data))
        }

        fn erase(&self, offset: usize) -> BoxFuture<'_> {
            Box::pin(self.0.erase(offset))
        }
    };
}

impl<F: Flash> DynFlash for Unmapped<F> {
    forward!();

    fn map(&self, _: usize, _: usize) -> Result<*const u8> {
        Err(Error::Unsupported)
    }

    fn unmap(&self, _: usize, _: usize) {}
}

impl<F: MappedFlash> DynFlash for Mapped<F> {
    forward!();

    fn map(&self, offset: usize, len: usize) -> Result<*const u8> {
        self.0.map(offset, len)
    }

    fn unmap(&self, offset: usize, len: usize) {
        self.0.unmap(offset, len)
    }
}

struct State {
    mapped: Vec<Range<usize>>,
    writing: Option<Range<usize>>,
}

/// A flash for any number of users. Writing and erasing are split into pages
/// and sectors, and the future returns `Pending` between them. Where a
/// [`Mapping`] is, nothing is written or erased.
pub struct SharedFlash {
    flash: Box<dyn DynFlash>,
    operation: Mutex<()>,
    state: Mutex<State>,
}

impl SharedFlash {
    pub fn new<F: Flash>(flash: F) -> Self {
        Self::with(Box::new(Unmapped(flash)))
    }

    pub fn mapped<F: MappedFlash>(flash: F) -> Self {
        Self::with(Box::new(Mapped(flash)))
    }

    fn with(flash: Box<dyn DynFlash>) -> Self {
        let state = State { mapped: Vec::new(), writing: None };
        Self { flash, operation: Mutex::new(()), state: Mutex::new(state) }
    }

    /// Keeps `range` from being written or erased, for good, as for code that
    /// runs from it. Before the first use.
    pub fn keep(mut self, range: Range<usize>) -> Self {
        self.state.get_mut().mapped.push(range);
        self
    }

    pub fn size(&self) -> usize {
        self.flash.size()
    }

    pub fn erase_size(&self) -> usize {
        self.flash.erase_size()
    }

    /// What one program writes: writing within one page takes the time of one.
    pub fn page_size(&self) -> usize {
        self.flash.page_size()
    }

    pub async fn read(&self, offset: usize, buf: &mut [u8]) -> Result<()> {
        self.check(offset, buf.len())?;
        let _operation = self.operation.lock_async().await;
        self.flash.read(offset, buf).await
    }

    /// Clears the bits that are 0 in `data`. Erasing sets them.
    pub async fn write(&self, offset: usize, data: &[u8]) -> Result<()> {
        let range = self.check(offset, data.len())?;
        let _operation = self.operation.lock_async().await;
        let _writing = self.start_writing(range)?;
        let page = self.flash.page_size();
        let mut buf = vec![0xff; page];
        let mut done = 0;
        while done < data.len() {
            let at = offset + done;
            let start = at & !(page - 1);
            let len = (start + page - at).min(data.len() - done);
            buf.fill(0xff);
            buf[at - start..at - start + len].copy_from_slice(&data[done..done + len]);
            self.flash.program(start, &buf).await?;
            done += len;
            if done < data.len() {
                YieldOnce(false).await;
            }
        }
        Ok(())
    }

    /// `offset` and `len` are multiples of `erase_size`.
    pub async fn erase(&self, offset: usize, len: usize) -> Result<()> {
        let range = self.check(offset, len)?;
        let sector = self.flash.erase_size();
        if !offset.is_multiple_of(sector) || !len.is_multiple_of(sector) {
            return Err(Error::InvalidArgument);
        }
        let _operation = self.operation.lock_async().await;
        let _writing = self.start_writing(range.clone())?;
        for at in range.step_by(sector) {
            self.flash.erase(at).await?;
            if at + sector < offset + len {
                YieldOnce(false).await;
            }
        }
        Ok(())
    }

    /// Fails with `InUse` while it is written or erased, and with `Unsupported`
    /// if the flash cannot be mapped.
    pub fn map(&self, offset: usize, len: usize) -> Result<Mapping<'_>> {
        let range = self.check(offset, len)?;
        let mut state = self.state.lock();
        if state.writing.as_ref().is_some_and(|w| overlap(w, &range)) {
            return Err(Error::InUse);
        }
        let address = self.flash.map(offset, len)?;
        state.mapped.push(range.clone());
        Ok(Mapping { flash: self, range, address })
    }

    fn check(&self, offset: usize, len: usize) -> Result<Range<usize>> {
        match offset.checked_add(len) {
            Some(end) if end <= self.flash.size() => Ok(offset..end),
            _ => Err(Error::InvalidArgument),
        }
    }

    fn start_writing(&self, range: Range<usize>) -> Result<Writing<'_>> {
        let mut state = self.state.lock();
        if state.mapped.iter().any(|m| overlap(m, &range)) {
            return Err(Error::InUse);
        }
        state.writing = Some(range);
        Ok(Writing(self))
    }
}

fn overlap(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

struct Writing<'a>(&'a SharedFlash);

impl Drop for Writing<'_> {
    fn drop(&mut self) {
        self.0.state.lock().writing = None;
    }
}

/// A part of a flash, readable as a slice. It is not written or erased until
/// this is dropped.
pub struct Mapping<'a> {
    flash: &'a SharedFlash,
    range: Range<usize>,
    address: *const u8,
}

unsafe impl Send for Mapping<'_> {}
unsafe impl Sync for Mapping<'_> {}

impl<'a> Mapping<'a> {
    /// Keeps it for good.
    pub fn leak(self) -> &'a [u8] {
        let data = unsafe { core::slice::from_raw_parts(self.address, self.range.len()) };
        core::mem::forget(self);
        data
    }
}

impl Deref for Mapping<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.address, self.range.len()) }
    }
}

impl Drop for Mapping<'_> {
    fn drop(&mut self) {
        let mut state = self.flash.state.lock();
        if let Some(i) = state.mapped.iter().position(|m| *m == self.range) {
            state.mapped.swap_remove(i);
        }
        self.flash.flash.unmap(self.range.start, self.range.len());
    }
}

struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

static BOOT: AtomicPtr<SharedFlash> = AtomicPtr::new(core::ptr::null_mut());

/// Makes `flash` the one the program boots from, which holds the partitions.
/// Once.
pub fn set_boot(flash: SharedFlash) {
    let flash = Box::into_raw(Box::new(flash));
    let set = BOOT.compare_exchange(core::ptr::null_mut(), flash, Ordering::Release, Ordering::Relaxed);
    assert!(set.is_ok(), "the boot flash is already set");
}

/// None until the SoC sets it, and on the host.
pub fn boot() -> Option<&'static SharedFlash> {
    unsafe { BOOT.load(Ordering::Acquire).as_ref() }
}

#[cfg(test)]
mod tests;
