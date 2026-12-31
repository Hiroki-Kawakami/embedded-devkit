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
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass, DeviceId, Error, Event, Result};
use crate::sync::{OnceLock, Spinlock};
use crate::time::Duration;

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
    /// The device was removed.
    Removed,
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

/// What has an interface open: a network stack, usually. It is called from
/// the driver's threads, which it must not hold up, and from two of them at
/// once the later call may come first: `Netif::is_up` tells how the link is.
pub trait Receiver: Send + Sync {
    /// `false` if the frame was dropped.
    fn receive(&self, frame: Frame) -> bool;

    fn link_changed(&self, up: bool);

    /// The link came back without going down, maybe to another network.
    fn reconnected(&self);

    /// There is room to transmit again after `Busy`.
    fn transmit_ready(&self);

    /// The device was removed. The last call, after the link went down.
    fn removed(&self);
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
/// What comes while the interface is not open is dropped.
#[derive(Clone)]
pub struct Frames(Arc<Shared>);

struct Shared {
    device: OnceLock<DeviceId>,
    receiver: Spinlock<Option<Arc<dyn Receiver>>>,
    /// Calls of the receiver under way.
    calls: AtomicUsize,
    up: AtomicBool,
    removed: AtomicBool,
}

impl Frames {
    /// `false` if the frame was dropped, as when the interface is not open.
    pub fn deliver(&self, frame: Frame) -> bool {
        self.call(|receiver| receiver.receive(frame)).unwrap_or(false)
    }

    /// Not from an interrupt, nor with a lock that the callback of a `watch`
    /// may take.
    pub fn set_up(&self, up: bool) {
        if self.change_link(up) {
            self.report();
        }
    }

    fn change_link(&self, up: bool) -> bool {
        let is_changed = self.0.up.swap(up, Ordering::AcqRel) != up;
        if is_changed {
            self.call(|receiver| receiver.link_changed(up));
        }
        is_changed
    }

    fn report(&self) {
        if let Some(&device) = self.0.device.get() {
            registry::report(device, |tell| tell(0, self.0.up.load(Ordering::Acquire)));
        }
    }

    /// While the link is up: it came back, maybe to another network.
    pub fn reconnected(&self) {
        if self.0.up.load(Ordering::Acquire) {
            self.call(|receiver| receiver.reconnected());
        }
    }

    pub fn transmit_ready(&self) {
        self.call(|receiver| receiver.transmit_ready());
    }

    fn call<R>(&self, f: impl FnOnce(&dyn Receiver) -> R) -> Option<R> {
        let receiver = self.0.receiver.with(|receiver| {
            let receiver = receiver.clone();
            if receiver.is_some() {
                self.0.calls.fetch_add(1, Ordering::Acquire);
            }
            receiver
        })?;
        let result = f(&*receiver);
        drop(receiver);
        self.0.calls.fetch_sub(1, Ordering::Release);
        Some(result)
    }
}

pub struct Interface<T: ?Sized> {
    frames: Frames,
    driver: T,
}

pub enum NetifClass {}

impl DeviceClass for NetifClass {
    type Dyn = Interface<dyn Driver>;
    type Info<'a> = &'a Info;

    const CONNECTIONS: &'static [(Event, Event)] = &[(Event::LinkUp, Event::LinkDown)];

    fn info(interface: &Self::Dyn) -> &Info {
        interface.driver.info()
    }

    fn as_any(interface: &Self::Dyn) -> &dyn Any {
        &interface.driver
    }

    fn removed(interface: &Self::Dyn) {
        let frames = &interface.frames;
        frames.0.removed.store(true, Ordering::Release);
        frames.change_link(false);
        frames.call(|receiver| receiver.removed());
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

/// An interface open for one receiver, which sends through it. Dropping it
/// closes the interface: once that returns, the receiver is not called any
/// more. It must not be dropped from a call of the receiver.
pub struct Session {
    netif: Netif,
}

impl Netif {
    pub fn register<T: Driver>(driver: T) -> Self {
        let frames = Frames(Arc::new(Shared {
            device: OnceLock::new(),
            receiver: Spinlock::new(None),
            calls: AtomicUsize::new(0),
            up: AtomicBool::new(false),
            removed: AtomicBool::new(false),
        }));
        let netif = registry::register(Interface { frames, driver }, |netif: &Self| {
            let interface = netif.driver();
            let _ = interface.frames.0.device.set(netif.id());
            interface.driver.attach(interface.frames.clone());
        });
        // The link may have come up before the device was in the list.
        netif.driver().frames.report();
        netif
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

    /// Whether a `Session` has it.
    pub fn is_open(&self) -> bool {
        self.driver().frames.0.receiver.with(|receiver| receiver.is_some())
    }

    /// Gives `receiver` what the interface receives, and tells it of the
    /// link, first whether it is up, until the `Session` is dropped. `InUse`
    /// while another one has it.
    pub fn open(&self, receiver: Arc<dyn Receiver>) -> Result<Session> {
        let frames = &self.live()?.frames;
        frames.0.receiver.with(|open| {
            if frames.0.removed.load(Ordering::Acquire) {
                return Err(Error::Removed);
            }
            if open.is_some() {
                return Err(Error::InUse);
            }
            *open = Some(receiver);
            Ok(())
        })?;
        let up = frames.0.up.load(Ordering::Acquire);
        frames.call(|receiver| receiver.link_changed(up));
        Ok(Session { netif: self.clone() })
    }
}

impl Session {
    pub fn netif(&self) -> &Netif {
        &self.netif
    }

    /// Copies `frame` and returns without waiting.
    pub fn transmit(&self, frame: &[u8]) -> core::result::Result<(), TransmitError> {
        let interface = self.netif.driver();
        if interface.frames.0.removed.load(Ordering::Acquire) {
            return Err(TransmitError::Removed);
        }
        interface.driver.transmit(frame)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let shared = &self.netif.driver().frames.0;
        let receiver = shared.receiver.with(|open| open.take());
        while shared.calls.load(Ordering::Acquire) != 0 {
            crate::thread::sleep(Duration::from_millis(1));
        }
        drop(receiver);
    }
}

#[cfg(test)]
mod tests;
