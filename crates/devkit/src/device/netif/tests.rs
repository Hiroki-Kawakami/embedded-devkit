/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;
use std::vec::Vec;

use super::*;
use crate::sync::OnceLock;

struct Fake {
    info: Info,
    frames: OnceLock<Frames>,
    sent: StdMutex<Vec<Vec<u8>>>,
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &self.info
    }

    fn mac(&self) -> Option<[u8; 6]> {
        Some([2, 0, 0, 0, 0, self.info.mtu as u8])
    }

    fn transmit(&self, frame: &[u8]) -> core::result::Result<(), TransmitError> {
        self.sent.lock().unwrap().push(frame.to_vec());
        Ok(())
    }

    fn attach(&self, frames: Frames) {
        assert!(self.frames.set(frames).is_ok(), "attached twice");
    }
}

/// The tests share the devices, so each tells its own apart by the MTU.
fn fake(mtu: u16) -> Netif {
    crate::device::started();
    let info = Info { medium: Medium::Ethernet, mtu };
    Netif::register(Fake { info, frames: OnceLock::new(), sent: StdMutex::new(Vec::new()) })
}

fn frames(netif: &Netif) -> &Frames {
    netif.downcast_ref::<Fake>().unwrap().frames.get().unwrap()
}

#[derive(Default)]
struct Log {
    frames: StdMutex<Vec<Vec<u8>>>,
    links: StdMutex<Vec<bool>>,
    ready: StdMutex<usize>,
}

impl Receiver for Log {
    fn receive(&self, frame: Frame) -> bool {
        self.frames.lock().unwrap().push(frame.to_vec());
        true
    }

    fn link_changed(&self, up: bool) {
        self.links.lock().unwrap().push(up);
    }

    fn transmit_ready(&self) {
        *self.ready.lock().unwrap() += 1;
    }
}

#[test]
fn a_receiver_gets_frames_and_the_link() {
    let netif = fake(1);
    let log = Arc::new(Log::default());
    let attachment = netif.attach(log.clone()).unwrap();
    frames(&netif).set_up(true);
    assert!(frames(&netif).deliver(Frame::from(Box::from([1u8, 2, 3].as_slice()))));
    frames(&netif).transmit_ready();
    assert!(netif.is_up());
    assert_eq!(*log.frames.lock().unwrap(), [vec![1, 2, 3]]);
    assert_eq!(*log.links.lock().unwrap(), [false, true]);
    assert_eq!(*log.ready.lock().unwrap(), 1);
    drop(attachment);
    assert!(!frames(&netif).deliver(Frame::from(Box::from([4u8].as_slice()))));
    assert_eq!(log.frames.lock().unwrap().len(), 1);
}

#[test]
fn only_one_receiver_is_attached_at_a_time() {
    let netif = fake(2);
    let first = netif.attach(Arc::new(Log::default())).unwrap();
    assert_eq!(netif.attach(Arc::new(Log::default())).err(), Some(Error::InUse));
    drop(first);
    assert!(netif.attach(Arc::new(Log::default())).is_ok());
}

#[test]
fn a_late_receiver_hears_that_the_link_is_up() {
    let netif = fake(3);
    frames(&netif).set_up(true);
    frames(&netif).set_up(true);
    let log = Arc::new(Log::default());
    let _attachment = netif.attach(log.clone()).unwrap();
    assert_eq!(*log.links.lock().unwrap(), [true]);
}

#[test]
fn handles_reach_the_driver() {
    let netif = fake(4);
    assert_eq!(netif.mac(), Some([2, 0, 0, 0, 0, 4]));
    netif.transmit(&[9, 8]).unwrap();
    assert_eq!(*netif.downcast_ref::<Fake>().unwrap().sent.lock().unwrap(), [vec![9, 8]]);
    assert!(netif.downcast_ref::<u32>().is_none());
    assert_eq!(Netif::with_id(netif.id()).map(|n| n.id()), Some(netif.id()));
}
