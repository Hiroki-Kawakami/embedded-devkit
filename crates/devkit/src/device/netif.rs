/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Network interfaces, which send and receive frames.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::any::Any;
use core::ops::Deref;
use core::ptr::NonNull;
use core::sync::atomic::{AtomicBool, Ordering};

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass, DeviceId, Error, Result};
use crate::sync::Spinlock;

/// What a frame is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Medium {
    /// Ethernet frames, with their headers and without their checksums.
    Ethernet,
    Ip,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Info {
    pub medium: Medium,
    /// The largest payload of a frame.
    pub mtu: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransmitError {
    Down,
    /// There is no room until the receiver hears `transmit_ready`.
    Busy,
}

/// A received frame, in memory of the driver until it is dropped.
pub struct Frame {
    ptr: NonNull<u8>,
    len: usize,
    context: usize,
    release: unsafe fn(NonNull<u8>, usize, usize),
}

unsafe impl Send for Frame {}

impl Frame {
    /// # Safety
    /// `len` bytes at `ptr` must stay valid and unchanged until `release` is
    /// called with `ptr`, `len` and `context`, which it is once, from any
    /// thread.
    pub unsafe fn from_raw(
        ptr: NonNull<u8>,
        len: usize,
        context: usize,
        release: unsafe fn(NonNull<u8>, usize, usize),
    ) -> Self {
        Self { ptr, len, context, release }
    }
}

impl From<Box<[u8]>> for Frame {
    fn from(data: Box<[u8]>) -> Self {
        unsafe fn free(ptr: NonNull<u8>, len: usize, _: usize) {
            drop(unsafe { Box::from_raw(core::ptr::slice_from_raw_parts_mut(ptr.as_ptr(), len)) });
        }
        let len = data.len();
        let ptr = NonNull::new(Box::into_raw(data).cast::<u8>()).unwrap_or(NonNull::dangling());
        unsafe { Self::from_raw(ptr, len, 0, free) }
    }
}

impl Deref for Frame {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        unsafe { (self.release)(self.ptr, self.len, self.context) };
    }
}

/// What uses an interface: a network stack, usually.
pub trait Receiver: Send + Sync {
    /// On the driver's thread, which it must not hold up. `false` if the
    /// frame was dropped.
    fn receive(&self, frame: Frame) -> bool;

    fn link_changed(&self, up: bool);

    /// There is room to transmit again after `Busy`.
    fn transmit_ready(&self);
}

pub trait Driver: Any + Send + Sync {
    fn info(&self) -> &Info;

    /// For Ethernet, once the driver knows it.
    fn mac(&self) -> Option<[u8; 6]>;

    /// Copies `frame` and returns without waiting.
    fn transmit(&self, frame: &[u8]) -> core::result::Result<(), TransmitError>;

    /// Called once, as the device is registered, with what it reports to.
    fn attach(&self, frames: Frames);
}

/// What a driver reports received frames and its link to, from any thread.
#[derive(Clone)]
pub struct Frames(Arc<Shared>);

struct Shared {
    receiver: Spinlock<Option<Arc<dyn Receiver>>>,
    up: AtomicBool,
}

impl Frames {
    /// `false` if the frame was dropped, as when nothing is attached.
    pub fn deliver(&self, frame: Frame) -> bool {
        match self.receiver() {
            Some(receiver) => receiver.receive(frame),
            None => false,
        }
    }

    pub fn set_up(&self, up: bool) {
        if self.0.up.swap(up, Ordering::AcqRel) != up
            && let Some(receiver) = self.receiver()
        {
            receiver.link_changed(up);
        }
    }

    pub fn transmit_ready(&self) {
        if let Some(receiver) = self.receiver() {
            receiver.transmit_ready();
        }
    }

    fn receiver(&self) -> Option<Arc<dyn Receiver>> {
        self.0.receiver.with(|receiver| receiver.clone())
    }
}

pub struct Interface<T: ?Sized> {
    frames: Frames,
    driver: T,
}

pub enum NetifClass {}

impl DeviceClass for NetifClass {
    type Dyn = Interface<dyn Driver>;
    type Info = Info;

    fn info(interface: &Self::Dyn) -> &Info {
        interface.driver.info()
    }

    fn as_any(interface: &Self::Dyn) -> &dyn Any {
        &interface.driver
    }
}

impl<T: Driver> Cast<Interface<T>> for NetifClass {
    fn cast(entry: Arc<Entry<Self, Interface<T>>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(_entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async {})
    }
}

pub type Netif = Device<NetifClass>;

/// Detaches the receiver when dropped. A call to it that has begun may still
/// end after that.
pub struct Attachment {
    netif: Netif,
}

impl Netif {
    pub fn register<T: Driver>(driver: T) -> Self {
        let frames = Frames(Arc::new(Shared { receiver: Spinlock::new(None), up: AtomicBool::new(false) }));
        registry::register(Interface { frames, driver }, |netif: &Self| {
            let interface = netif.driver();
            interface.driver.attach(interface.frames.clone());
        })
    }

    /// The one that `id` names.
    pub fn with_id(id: DeviceId) -> Option<Self> {
        Self::find(|_| true).find(|netif| netif.id() == id)
    }

    pub fn mac(&self) -> Option<[u8; 6]> {
        self.driver().driver.mac()
    }

    pub fn is_up(&self) -> bool {
        self.driver().frames.0.up.load(Ordering::Acquire)
    }

    pub fn transmit(&self, frame: &[u8]) -> core::result::Result<(), TransmitError> {
        self.driver().driver.transmit(frame)
    }

    /// Makes `receiver` get what the interface receives, and hear of its link,
    /// first whether it is up. `InUse` while another one is attached.
    pub fn attach(&self, receiver: Arc<dyn Receiver>) -> Result<Attachment> {
        let shared = &self.driver().frames.0;
        shared.receiver.with(|attached| {
            if attached.is_some() {
                return Err(Error::InUse);
            }
            *attached = Some(receiver.clone());
            Ok(())
        })?;
        receiver.link_changed(shared.up.load(Ordering::Acquire));
        Ok(Attachment { netif: self.clone() })
    }
}

impl Drop for Attachment {
    fn drop(&mut self) {
        let receiver = self.netif.driver().frames.0.receiver.with(|attached| attached.take());
        drop(receiver);
    }
}

#[cfg(test)]
mod tests;
