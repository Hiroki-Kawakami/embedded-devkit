/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;
use std::vec::Vec;

use super::*;
use crate::device::Watch;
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

type Heard = Arc<StdMutex<Vec<(DeviceId, Event)>>>;

/// What a watch hears of the devices with `mtu`.
fn events(mtu: u16) -> (Heard, Watch) {
    let events = Heard::default();
    let heard = events.clone();
    let watch = Netif::watch(move |netif, event| {
        if netif.info().mtu == mtu {
            heard.lock().unwrap().push((netif.id(), event));
        }
    });
    (events, watch)
}

fn frames(netif: &Netif) -> &Frames {
    netif.downcast_ref::<Fake>().unwrap().frames.get().unwrap()
}

#[derive(Default)]
struct Log {
    frames: StdMutex<Vec<Vec<u8>>>,
    links: StdMutex<Vec<bool>>,
    ready: StdMutex<usize>,
    reconnected: StdMutex<usize>,
    removed: StdMutex<usize>,
}

impl Receiver for Log {
    fn receive(&self, frame: Frame) -> bool {
        self.frames.lock().unwrap().push(frame.to_vec());
        true
    }

    fn link_changed(&self, up: bool) {
        self.links.lock().unwrap().push(up);
    }

    fn reconnected(&self) {
        *self.reconnected.lock().unwrap() += 1;
    }

    fn transmit_ready(&self) {
        *self.ready.lock().unwrap() += 1;
    }

    fn removed(&self) {
        *self.removed.lock().unwrap() += 1;
    }
}

#[test]
fn a_session_gets_frames_and_the_link() {
    let netif = fake(1);
    let log = Arc::new(Log::default());
    let session = netif.open(log.clone()).unwrap();
    frames(&netif).set_up(true);
    assert!(frames(&netif).deliver(Frame::from(Box::from([1u8, 2, 3].as_slice()))));
    frames(&netif).transmit_ready();
    assert!(netif.is_up());
    assert_eq!(*log.frames.lock().unwrap(), [vec![1, 2, 3]]);
    assert_eq!(*log.links.lock().unwrap(), [false, true]);
    assert_eq!(*log.ready.lock().unwrap(), 1);
    drop(session);
    assert!(!frames(&netif).deliver(Frame::from(Box::from([4u8].as_slice()))));
    assert_eq!(log.frames.lock().unwrap().len(), 1);
}

#[test]
fn only_one_session_at_a_time() {
    let netif = fake(2);
    assert!(!netif.is_open());
    let first = netif.open(Arc::new(Log::default())).unwrap();
    assert!(netif.is_open());
    assert_eq!(netif.open(Arc::new(Log::default())).err(), Some(Error::InUse));
    drop(first);
    assert!(!netif.is_open());
    assert!(netif.open(Arc::new(Log::default())).is_ok());
}

#[test]
fn a_late_session_hears_that_the_link_is_up() {
    let netif = fake(3);
    frames(&netif).set_up(true);
    frames(&netif).set_up(true);
    let log = Arc::new(Log::default());
    let _session = netif.open(log.clone()).unwrap();
    assert_eq!(*log.links.lock().unwrap(), [true]);
}

#[test]
fn sessions_reach_the_driver() {
    let netif = fake(4);
    assert_eq!(netif.mac(), Some([2, 0, 0, 0, 0, 4]));
    let session = netif.open(Arc::new(Log::default())).unwrap();
    session.transmit(&[9, 8]).unwrap();
    assert_eq!(*netif.downcast_ref::<Fake>().unwrap().sent.lock().unwrap(), [vec![9, 8]]);
    assert!(netif.downcast_ref::<u32>().is_none());
    assert_eq!(Netif::with_id(netif.id()).map(|n| n.id()), Some(netif.id()));
    assert_eq!(session.netif().id(), netif.id());
}

#[test]
fn reconnections_are_told_while_the_link_is_up() {
    let netif = fake(5);
    let log = Arc::new(Log::default());
    let _session = netif.open(log.clone()).unwrap();
    frames(&netif).reconnected();
    assert_eq!(*log.reconnected.lock().unwrap(), 0);
    frames(&netif).set_up(true);
    frames(&netif).reconnected();
    assert_eq!(*log.reconnected.lock().unwrap(), 1);
}

#[test]
fn a_session_is_closed_only_after_the_calls_under_way() {
    struct Slow {
        entered: crate::sync::Signal<()>,
        done: AtomicBool,
    }
    impl Receiver for Slow {
        fn receive(&self, _frame: Frame) -> bool {
            self.entered.signal(());
            std::thread::sleep(std::time::Duration::from_millis(50));
            self.done.store(true, Ordering::Release);
            true
        }
        fn link_changed(&self, _up: bool) {}
        fn reconnected(&self) {}
        fn transmit_ready(&self) {}
        fn removed(&self) {}
    }
    let netif = fake(6);
    let slow = Arc::new(Slow { entered: crate::sync::Signal::new(), done: AtomicBool::new(false) });
    let session = netif.open(slow.clone()).unwrap();
    let delivering = frames(&netif).clone();
    let thread = std::thread::spawn(move || delivering.deliver(Frame::from(Box::from([1u8].as_slice()))));
    slow.entered.wait();
    drop(session);
    assert!(slow.done.load(Ordering::Acquire));
    assert!(thread.join().unwrap());
}

#[test]
fn removal_ends_sessions_and_handles() {
    let netif = fake(7);
    let log = Arc::new(Log::default());
    let session = netif.open(log.clone()).unwrap();
    frames(&netif).set_up(true);
    let id = netif.id();
    let (events, _watch) = events(7);
    netif.remove();
    assert!(netif.is_removed());
    let all = [Event::DeviceAdded, Event::LinkUp, Event::LinkDown, Event::DeviceRemoved].map(|event| (id, event));
    assert_eq!(*events.lock().unwrap(), all);
    assert_eq!(*log.links.lock().unwrap(), [false, true, false]);
    assert_eq!(*log.removed.lock().unwrap(), 1);
    assert_eq!(session.transmit(&[1]), Err(TransmitError::Removed));
    assert_eq!(netif.open(Arc::new(Log::default())).err(), Some(Error::Removed));
    assert!(Netif::with_id(id).is_none());
    frames(&netif).set_up(true);
    netif.remove();
    assert_eq!(events.lock().unwrap().len(), all.len());
}

#[test]
fn watches_hear_devices_before_and_after_them() {
    let before = fake(8);
    let (events, watch) = events(8);
    let after = fake(8);
    drop(watch);
    let _ignored = fake(8);
    assert_eq!(*events.lock().unwrap(), [before.id(), after.id()].map(|id| (id, Event::DeviceAdded)));
}

#[test]
fn watches_hear_each_change_of_the_link_once() {
    let netif = fake(9);
    let (events, _watch) = events(9);
    for up in [false, true, true, false, false, true] {
        frames(&netif).set_up(up);
    }
    let heard: Vec<_> = events.lock().unwrap().iter().map(|(_, event)| *event).collect();
    assert_eq!(heard, [Event::DeviceAdded, Event::LinkUp, Event::LinkDown, Event::LinkUp]);
}

#[test]
fn a_link_that_is_up_as_the_driver_is_attached_is_told() {
    struct Up(Info);
    impl Driver for Up {
        fn info(&self) -> &Info {
            &self.0
        }
        fn mac(&self) -> Option<[u8; 6]> {
            None
        }
        fn transmit(&self, _frame: &[u8]) -> core::result::Result<(), TransmitError> {
            Ok(())
        }
        fn attach(&self, frames: Frames) {
            frames.set_up(true);
        }
    }
    crate::device::started();
    let (events, _watch) = events(10);
    let id = Netif::register(Up(Info { medium: Medium::Ethernet, mtu: 10 })).id();
    assert_eq!(*events.lock().unwrap(), [(id, Event::DeviceAdded), (id, Event::LinkUp)]);
}

#[test]
fn a_callback_can_find_devices() {
    let netif = fake(11);
    let found = Arc::new(StdMutex::new(0));
    let count = found.clone();
    let _watch = Netif::watch(move |netif, event| {
        if netif.info().mtu == 11 && event == Event::LinkUp {
            *count.lock().unwrap() += Netif::find(|info| info.mtu == 11).filter(Netif::is_up).count();
        }
    });
    frames(&netif).set_up(true);
    assert_eq!(*found.lock().unwrap(), 1);
}
