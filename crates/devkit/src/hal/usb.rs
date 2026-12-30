/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;

use super::Result;
use crate::{IoSlice, IoSliceMut};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Speed {
    /// Only of devices at a host.
    Low,
    Full,
    High,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EndpointType {
    Control = 0,
    Isochronous = 1,
    Bulk = 2,
    Interrupt = 3,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Setup {
    pub request_type: u8,
    pub request: u8,
    pub value: u16,
    pub index: u16,
    pub length: u16,
}

impl Setup {
    pub fn from_bytes(bytes: [u8; 8]) -> Self {
        Self {
            request_type: bytes[0],
            request: bytes[1],
            value: u16::from_le_bytes([bytes[2], bytes[3]]),
            index: u16::from_le_bytes([bytes[4], bytes[5]]),
            length: u16::from_le_bytes([bytes[6], bytes[7]]),
        }
    }

    pub fn to_bytes(&self) -> [u8; 8] {
        let [v0, v1] = self.value.to_le_bytes();
        let [i0, i1] = self.index.to_le_bytes();
        let [l0, l1] = self.length.to_le_bytes();
        [self.request_type, self.request, v0, v1, i0, i1, l0, l1]
    }

    /// Whether the data stage, if any, goes to the host.
    pub fn is_in(&self) -> bool {
        self.request_type & 0x80 != 0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    /// There is a host at the cable. Only of controllers that can tell, as
    /// `Detached`.
    Attached,
    /// The host is gone. Only EP0 is open.
    Detached,
    /// The host reset the bus, and the device runs at the speed: the address
    /// is 0 and only EP0 is open.
    Reset(Speed),
    /// The bus has idled for 3 ms: the host suspended it, or is gone if the
    /// controller cannot tell.
    Suspend,
    Resume,
    Setup(Setup),
}

/// A USB device controller. Endpoints are addresses, with bit 7 set for IN.
/// The events and EP0 are for one task; other endpoints can be used from any
/// task, one transfer at a time each.
pub trait DeviceController: Send + Sync + 'static {
    /// The fastest it runs at.
    const SPEED: Speed;

    /// Shows the device to the host, which then resets the bus.
    fn connect(&self);

    /// Leaves the bus. Endpoints other than EP0 are closed.
    fn disconnect(&self);

    /// Whether there is a host at the cable, or `None` if it cannot tell.
    fn is_attached(&self) -> Option<bool> {
        None
    }

    /// The next event. One that came while none was awaited is kept, but only
    /// the latest SETUP is.
    fn event(&self) -> impl Future<Output = Event> + Send;

    /// The data stage of a control read: `data`, at most the requested length,
    /// then a zero-length packet if `zlp`. The status stage is then left to the
    /// controller. `Closed` if a SETUP or a reset came first.
    fn control_in(&self, data: &[u8], zlp: bool) -> impl Future<Output = Result<()>> + Send;

    /// The data stage of a control write, into all of `buffer`, of the
    /// requested length. Returns the length received, which is shorter if the
    /// host ended early. `Closed` if a SETUP or a reset came first.
    fn control_out(&self, buffer: &mut [u8]) -> impl Future<Output = Result<usize>> + Send;

    /// Ends a control transfer without a data stage, or with one from the host,
    /// with a zero-length status packet.
    fn control_ack(&self);

    /// Refuses the control transfer, until the next SETUP.
    fn control_stall(&self);

    /// Takes effect after the status stage of the SET_ADDRESS, which the next
    /// `control_ack` starts.
    fn set_address(&self, address: u8);

    /// `interval` is that of the endpoint's descriptor. Starts with DATA0, and
    /// keeps what the endpoint needs of the controller until the next reset.
    fn open(&self, address: u8, kind: EndpointType, max_packet: u16, interval: u8) -> Result<()>;

    /// Transfers on the endpoint end with `Closed`.
    fn close(&self, address: u8);

    /// Clearing also resets the data toggle to DATA0.
    fn set_stall(&self, address: u8, stall: bool);

    fn is_stalled(&self, address: u8) -> bool;

    /// Sends `data` in packets, then a zero-length one if `zlp` and the last
    /// was full. An empty `data` is one zero-length packet. Returns once the
    /// host has taken all. If the future is dropped, a packet that the
    /// controller already has still goes.
    fn write(&self, address: u8, data: &[u8], zlp: bool) -> impl Future<Output = Result<()>> + Send;

    /// Receives packets into `buffer`, whose length is a multiple of the
    /// endpoint's max packet size, until it is full or a short packet ends the
    /// transfer. Returns the length received.
    fn read(&self, address: u8, buffer: &mut [u8]) -> impl Future<Output = Result<usize>> + Send;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HostEvent {
    /// There is a device at the port, which may still bounce. Nothing can be
    /// sent to it before a `reset`.
    Connected,
    Disconnected,
}

/// The high-speed hub that talks to a slower device for the host.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Split {
    pub hub: u8,
    /// Of the hub, from 1.
    pub port: u8,
}

/// An endpoint of a device at the port or behind hubs, and how to reach it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PipeConfig {
    pub address: u8,
    pub speed: Speed,
    /// For a device of a lower speed than the bus of the port: the high-speed
    /// hub closest to it.
    pub split: Option<Split>,
    /// With bit 7 set for IN, but for the endpoint 0.
    pub endpoint: u8,
    pub kind: EndpointType,
    /// As the endpoint's descriptor has it: bits 11 and 12 are the additional
    /// packets per microframe.
    pub max_packet: u16,
    /// As the endpoint's descriptor has it.
    pub interval: u8,
}

/// What `HostController::open` gave to an endpoint, until `close`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pipe(pub u8);

/// The data stage of a control transfer, of the length in its SETUP.
pub enum ControlData<'a> {
    None,
    In(IoSliceMut<'a>),
    Out(IoSlice<'a>),
}

/// A USB host controller, with one port. The events and `reset` are for one
/// task, all else is for any.
///
/// Transfers of a pipe are done in the order in which they are first polled.
/// They wait for as long as the device does, and one that is dropped is
/// cancelled: what was moved until then is lost. They end with `Stall`,
/// `Overflow` if the device sent more than there is room for, `Bus` if it did
/// not answer properly, and `Closed` once the device is gone or the bus was
/// reset. After `Stall` and `Bus`, a pipe other than a control pipe needs
/// `clear`.
pub trait HostController: Send + Sync + 'static {
    /// The fastest it runs at.
    const SPEED: Speed;

    /// Powers the port and begins to look for devices.
    fn start(&self) -> impl Future<Output = Result<()>> + Send;

    /// Lets go of the device that is there, and takes the power from the port.
    /// All transfers end with `Closed`.
    fn stop(&self) -> impl Future<Output = ()> + Send;

    /// The next event. Those that came while none was awaited are kept, but for
    /// a device that came and went meanwhile. Dropping this loses none.
    fn event(&self) -> impl Future<Output = HostEvent> + Send;

    fn is_connected(&self) -> bool;

    /// Resets the bus, and returns the speed of the device once it can be sent
    /// something. The pipes that are open can only be closed from then on.
    /// `Closed` if there is no device.
    fn reset(&self) -> impl Future<Output = Result<Speed>> + Send;

    /// Starts with DATA0. `Unsupported` if it cannot reach such an endpoint, and
    /// `InUse` without a free pipe.
    fn open(&self, config: &PipeConfig) -> Result<Pipe>;

    /// After all its transfers.
    fn close(&self, pipe: Pipe);

    /// Goes on after an error, with DATA0.
    fn clear(&self, pipe: Pipe);

    /// Returns the length of the data stage.
    fn control(&self, pipe: Pipe, setup: &Setup, data: ControlData<'_>) -> impl Future<Output = Result<usize>> + Send;

    /// Sends `data` in packets, then a zero-length one if `zlp` and the last
    /// was full. An empty `data` is one zero-length packet.
    fn write(&self, pipe: Pipe, data: IoSlice<'_>, zlp: bool) -> impl Future<Output = Result<()>> + Send;

    /// Receives packets until `buffer` is full or a short one ends the
    /// transfer. Returns the length received.
    fn read(&self, pipe: Pipe, buffer: IoSliceMut<'_>) -> impl Future<Output = Result<usize>> + Send;
}
