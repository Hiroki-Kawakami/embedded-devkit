/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;

use super::Result;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Speed {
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
