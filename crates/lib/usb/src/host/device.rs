/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::future::poll_fn;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use core::task::{Poll, Waker};

use devkit::device::usb::AnyHostController;
use devkit::hal::usb::{ControlData, Pipe, PipeConfig};
use devkit::sync::Mutex;
use devkit::time::Duration;
use devkit::{IoBuffer, IoSlice, IoSliceMut, executor};

use super::{Error, Result};
use crate::descriptor::{Configuration, DeviceDescriptor, EndpointDescriptor};
use crate::request::*;
use crate::{Setup, Speed};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(1);

/// The endpoint 0 of a device, closed when this is dropped.
pub(super) struct ControlPipe {
    controller: AnyHostController,
    pipe: Pipe,
}

impl ControlPipe {
    pub fn new(controller: AnyHostController, pipe: Pipe) -> Self {
        Self { controller, pipe }
    }

    async fn transfer(&self, setup: &Setup, data: ControlData<'_>) -> Result<usize> {
        let transfer = self.controller.control(self.pipe, setup, data);
        Ok(executor::timeout(REQUEST_TIMEOUT, transfer).await.map_err(|_| Error::Timeout)??)
    }

    pub async fn request(&self, setup: Setup) -> Result<()> {
        self.transfer(&setup, ControlData::None).await.map(|_| ())
    }

    /// What the device gave of it, which may be less than `length`.
    pub async fn descriptor<'a>(
        &self,
        buffer: &'a mut IoBuffer,
        kind: u8,
        index: u8,
        language: u16,
        length: u16,
    ) -> Result<&'a [u8]> {
        let value = u16::from_be_bytes([kind, index]);
        let setup = standard(REQ_TYPE_IN | REQ_RECIPIENT_DEVICE, REQ_GET_DESCRIPTOR, value, language, length);
        let len = self.transfer(&setup, ControlData::In(buffer.slice_mut(..usize::from(length)))).await?;
        Ok(&buffer[..len])
    }
}

impl Drop for ControlPipe {
    fn drop(&mut self) {
        self.controller.close(self.pipe);
    }
}

pub(super) struct Identity {
    pub address: u8,
    pub speed: Speed,
    pub descriptor: DeviceDescriptor,
    /// One that `Configuration::parse` takes.
    pub configuration: Vec<u8>,
    pub manufacturer: String,
    pub product: String,
    pub serial: String,
}

/// Of a device while it is plugged in: it gets another one the next time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeviceId(u32);

static NEXT_ID: AtomicU32 = AtomicU32::new(0);

struct Inner {
    id: DeviceId,
    identity: Identity,
    control: ControlPipe,
    /// Those that were claimed once. Their pipes stay open in between, as the
    /// data toggles go on.
    interfaces: Mutex<Vec<InterfaceState>>,
    is_gone: AtomicBool,
    waiters: Mutex<Vec<Waker>>,
}

struct InterfaceState {
    number: u8,
    alternate: u8,
    is_claimed: bool,
    endpoints: Vec<(EndpointDescriptor, Pipe)>,
}

impl Inner {
    fn controller(&self) -> &AnyHostController {
        &self.control.controller
    }

    fn open(&self, number: u8, alternate: u8) -> Result<Vec<(EndpointDescriptor, Pipe)>> {
        let configuration = Configuration::parse(&self.identity.configuration).unwrap();
        let interface = configuration.interface(number, alternate).ok_or(Error::NotFound)?;
        let mut endpoints = Vec::new();
        for endpoint in interface.endpoints() {
            let config = PipeConfig {
                address: self.identity.address,
                speed: self.identity.speed,
                split: None,
                endpoint: endpoint.address,
                kind: endpoint.kind(),
                max_packet: endpoint.max_packet,
                interval: endpoint.interval,
            };
            match self.controller().open(&config) {
                Ok(pipe) => endpoints.push((endpoint, pipe)),
                Err(error) => {
                    self.close(&endpoints);
                    return Err(error.into());
                }
            }
        }
        Ok(endpoints)
    }

    fn close(&self, endpoints: &[(EndpointDescriptor, Pipe)]) {
        endpoints.iter().for_each(|(_, pipe)| self.controller().close(*pipe));
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        for interface in core::mem::take(self.interfaces.get_mut()) {
            self.close(&interface.endpoints);
        }
    }
}

/// A device at the port. Once it is unplugged, all that is done with it ends
/// with `NoDevice`.
#[derive(Clone)]
pub struct Device(Arc<Inner>);

impl fmt::Debug for Device {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Device").field(&self.0.id).finish()
    }
}

impl Device {
    pub(super) fn new(identity: Identity, control: ControlPipe) -> Self {
        Self(Arc::new(Inner {
            id: DeviceId(NEXT_ID.fetch_add(1, Ordering::Relaxed)),
            identity,
            control,
            interfaces: Mutex::new(Vec::new()),
            is_gone: AtomicBool::new(false),
            waiters: Mutex::new(Vec::new()),
        }))
    }

    pub fn id(&self) -> DeviceId {
        self.0.id
    }

    pub fn address(&self) -> u8 {
        self.0.identity.address
    }

    pub fn speed(&self) -> Speed {
        self.0.identity.speed
    }

    pub fn descriptor(&self) -> &DeviceDescriptor {
        &self.0.identity.descriptor
    }

    /// The one that is selected.
    pub fn configuration(&self) -> Configuration<'_> {
        Configuration::parse(&self.0.identity.configuration).unwrap()
    }

    /// Empty if the device does not tell, as the next two.
    pub fn manufacturer(&self) -> &str {
        &self.0.identity.manufacturer
    }

    pub fn product(&self) -> &str {
        &self.0.identity.product
    }

    pub fn serial(&self) -> &str {
        &self.0.identity.serial
    }

    pub fn is_gone(&self) -> bool {
        self.0.is_gone.load(Ordering::Acquire)
    }

    pub async fn gone(&self) {
        poll_fn(|cx| {
            let mut waiters = self.0.waiters.lock();
            if self.is_gone() {
                return Poll::Ready(());
            }
            if !waiters.iter().any(|waker| waker.will_wake(cx.waker())) {
                waiters.push(cx.waker().clone());
            }
            Poll::Pending
        })
        .await
    }

    pub(super) fn set_gone(&self) {
        let mut waiters = self.0.waiters.lock();
        self.0.is_gone.store(true, Ordering::Release);
        waiters.drain(..).for_each(Waker::wake);
    }

    fn check_present(&self) -> Result<()> {
        if self.is_gone() { Err(Error::NoDevice) } else { Ok(()) }
    }

    async fn control(&self, setup: &Setup, data: ControlData<'_>) -> Result<usize> {
        self.check_present()?;
        Ok(self.0.control.controller.control(self.0.control.pipe, setup, data).await?)
    }

    /// Returns how much the device sent of `setup.length`, which is the length
    /// of `buffer`. Waits for as long as the device does.
    pub async fn control_in(&self, setup: &Setup, buffer: impl Into<IoSliceMut<'_>>) -> Result<usize> {
        let buffer = buffer.into();
        if !setup.is_in() || buffer.len() != setup.length.into() {
            return Err(Error::InvalidArgument);
        }
        self.control(setup, ControlData::In(buffer)).await
    }

    /// Sends `data`, whose length is `setup.length`, as `control_in`.
    pub async fn control_out(&self, setup: &Setup, data: impl Into<IoSlice<'_>>) -> Result<()> {
        let data = data.into();
        if setup.is_in() || data.len() != setup.length.into() {
            return Err(Error::InvalidArgument);
        }
        self.control(setup, ControlData::Out(data)).await.map(|_| ())
    }

    pub async fn control_none(&self, setup: &Setup) -> Result<()> {
        if setup.length != 0 {
            return Err(Error::InvalidArgument);
        }
        self.control(setup, ControlData::None).await.map(|_| ())
    }

    /// Takes an interface, with the alternate that was selected last: 0 at
    /// first. Nobody else can until the `Interface` and its endpoints are
    /// dropped.
    pub fn claim(&self, number: u8) -> Result<Interface> {
        self.check_present()?;
        let mut interfaces = self.0.interfaces.lock();
        match interfaces.iter_mut().find(|interface| interface.number == number) {
            Some(InterfaceState { is_claimed: true, .. }) => return Err(Error::InUse),
            Some(interface) => interface.is_claimed = true,
            None => {
                let endpoints = self.0.open(number, 0)?;
                interfaces.push(InterfaceState { number, alternate: 0, is_claimed: true, endpoints });
            }
        }
        Ok(Interface(Arc::new(Claim { device: self.clone(), number })))
    }
}

struct Claim {
    device: Device,
    number: u8,
}

impl Claim {
    fn with<T>(&self, f: impl FnOnce(&mut InterfaceState) -> T) -> T {
        let mut interfaces = self.device.0.interfaces.lock();
        f(interfaces.iter_mut().find(|interface| interface.number == self.number).unwrap())
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        self.with(|interface| interface.is_claimed = false);
    }
}

pub struct Interface(Arc<Claim>);

impl Interface {
    pub fn device(&self) -> &Device {
        &self.0.device
    }

    pub fn number(&self) -> u8 {
        self.0.number
    }

    pub fn alternate(&self) -> u8 {
        self.0.with(|interface| interface.alternate)
    }

    /// That of the alternate with this address, whose bit 7 is set for IN.
    pub fn endpoint(&self, address: u8) -> Option<Endpoint> {
        let (descriptor, pipe) = self.0.with(|interface| {
            interface.endpoints.iter().find(|(descriptor, _)| descriptor.address == address).copied()
        })?;
        Some(Endpoint { claim: self.0.clone(), descriptor, pipe })
    }

    /// Selects another alternate, or the same one anew. `InUse` while there are
    /// endpoints of the one there is.
    pub async fn set_alternate(&mut self, alternate: u8) -> Result<()> {
        let Claim { device, number } = &*self.0;
        device.check_present()?;
        if Arc::strong_count(&self.0) != 1 {
            return Err(Error::InUse);
        }
        if device.configuration().interface(*number, alternate).is_none() {
            return Err(Error::NotFound);
        }
        let setup = standard(REQ_RECIPIENT_INTERFACE, REQ_SET_INTERFACE, alternate.into(), (*number).into(), 0);
        device.0.control.request(setup).await?;
        self.0.with(|interface| {
            device.0.close(&core::mem::take(&mut interface.endpoints));
            interface.alternate = alternate;
            interface.endpoints = device.0.open(*number, alternate)?;
            Ok(())
        })
    }
}

/// An endpoint of a claimed interface. Its transfers wait for as long as the
/// device does. One that is dropped is cancelled, and what it moved is lost.
#[derive(Clone)]
pub struct Endpoint {
    claim: Arc<Claim>,
    descriptor: EndpointDescriptor,
    pipe: Pipe,
}

impl Endpoint {
    pub fn descriptor(&self) -> &EndpointDescriptor {
        &self.descriptor
    }

    fn controller(&self, is_in: bool) -> Result<&AnyHostController> {
        self.claim.device.check_present()?;
        if self.descriptor.is_in() == is_in {
            Ok(self.claim.device.0.controller())
        } else {
            Err(Error::InvalidArgument)
        }
    }

    /// Receives until `buffer` is full or the device ends the transfer with a
    /// packet that is not. Returns the length. The device can only send whole
    /// packets: with less room than for one, that may be an `Overflow`.
    pub async fn read(&self, buffer: impl Into<IoSliceMut<'_>>) -> Result<usize> {
        Ok(self.controller(true)?.read(self.pipe, buffer.into()).await?)
    }

    /// Sends `data`. A device that waits for more sees no end of it if the last
    /// packet is full.
    pub async fn write(&self, data: impl Into<IoSlice<'_>>) -> Result<()> {
        Ok(self.controller(false)?.write(self.pipe, data.into(), false).await?)
    }

    /// As `write`, but the device always sees the end, by an empty packet if the
    /// last one is full.
    pub async fn write_to_end(&self, data: impl Into<IoSlice<'_>>) -> Result<()> {
        Ok(self.controller(false)?.write(self.pipe, data.into(), true).await?)
    }

    /// Has the device go on after a `Stall`. No transfer may run.
    pub async fn clear_halt(&self) -> Result<()> {
        let device = &self.claim.device;
        device.check_present()?;
        let address = self.descriptor.address.into();
        let setup = standard(REQ_RECIPIENT_ENDPOINT, REQ_CLEAR_FEATURE, FEATURE_ENDPOINT_HALT, address, 0);
        device.0.control.request(setup).await?;
        device.0.controller().clear(self.pipe);
        Ok(())
    }
}
