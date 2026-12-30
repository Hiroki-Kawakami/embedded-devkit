/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::*;
use crate::claim::{Claim, Claims};
use crate::executor::block_on;

struct Fake {
    _claim: Claim,
}

impl DeviceController for Fake {
    const SPEED: Speed = Speed::High;

    fn connect(&self) {}
    fn disconnect(&self) {}
    fn is_attached(&self) -> Option<bool> {
        Some(true)
    }
    async fn event(&self) -> Event {
        Event::Resume
    }
    async fn control_in(&self, _data: &[u8], _zlp: bool) -> hal::Result<()> {
        Ok(())
    }
    async fn control_out(&self, _buffer: &mut [u8]) -> hal::Result<usize> {
        Ok(0)
    }
    fn control_ack(&self) {}
    fn control_stall(&self) {}
    fn set_address(&self, _address: u8) {}
    fn open(&self, _address: u8, _kind: EndpointType, _max_packet: u16, _interval: u8) -> hal::Result<()> {
        Ok(())
    }
    fn close(&self, _address: u8) {}
    fn set_stall(&self, _address: u8, _stall: bool) {}
    fn is_stalled(&self, address: u8) -> bool {
        address == 0x81
    }
    async fn write(&self, _address: u8, _data: &[u8], _zlp: bool) -> hal::Result<()> {
        Err(hal::Error::Closed)
    }
    async fn read(&self, address: u8, buffer: &mut [u8]) -> hal::Result<usize> {
        buffer.fill(address);
        Ok(buffer.len())
    }
}

struct Port {
    info: Info,
    claims: &'static Claims,
}

impl Driver for Port {
    fn info(&self) -> &Info {
        &self.info
    }

    fn device(&self) -> hal::Result<DevicePort> {
        let controller = Controller::new(Fake { _claim: self.claims.claim(0)? });
        Ok(DevicePort { controller, info: DeviceInfo { vendor_id: 0x1234, ..DeviceInfo::default() } })
    }
}

struct NoRole;

impl Driver for NoRole {
    fn info(&self) -> &Info {
        &Info { device: None, host: None }
    }
}

#[test]
fn a_port_is_taken_until_the_last_controller_is_dropped() {
    static CLAIMS: Claims = Claims::new();
    crate::device::started();
    let info = Info { device: Some(DeviceRole { speed: Speed::High, detects_attach: true }), host: None };
    let port = UsbPort::register(Port { info, claims: &CLAIMS });

    let taken = port.device().unwrap();
    assert_eq!(taken.info.vendor_id, 0x1234);
    let controller = taken.controller.clone();
    drop(taken);
    assert_eq!(port.device().err(), Some(Error::InUse));
    drop(controller);
    assert!(port.device().is_ok());
}

#[test]
fn a_controller_passes_calls_on() {
    static CLAIMS: Claims = Claims::new();
    let controller = Controller::new(Fake { _claim: CLAIMS.claim(0).unwrap() });
    assert_eq!(controller.speed(), Speed::High);
    assert_eq!(controller.is_attached(), Some(true));
    assert_eq!(block_on(controller.event()), Event::Resume);
    assert!(controller.is_stalled(0x81));
    assert_eq!(block_on(controller.write(0x81, &[1], false)), Err(hal::Error::Closed));
    let mut buffer = [0; 3];
    assert_eq!(block_on(controller.read(2, &mut buffer)), Ok(3));
    assert_eq!(buffer, [2; 3]);
}

#[test]
fn ports_without_the_role_or_removed_are_refused() {
    crate::device::started();
    let port = UsbPort::register(NoRole);
    assert_eq!(port.device().err(), Some(Error::Unsupported));
    assert_eq!(port.host().err(), Some(Error::Unsupported));
    port.remove();
    assert_eq!(port.device().err(), Some(Error::Removed));
}
