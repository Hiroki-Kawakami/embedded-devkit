/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::collections::VecDeque;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use devkit::device::netif::{self, Frames, Netif, TransmitError};
use devkit::thread;

use super::dhcp::{LEASED, Renewals, serve};
use super::{IP_B, MAC_A, MAC_B, TestLink, config, eth, in_task};
use crate::dhcp::RELEASE;
use crate::net::{self, Net};
use crate::{Config, Error, Frame, Interface, Ipv4Mode, TcpBuilder, TcpStream};

const INFO: netif::Info = netif::Info { medium: netif::Medium::Ethernet, mtu: 1500 };

struct FakeNetif {
    frames: OnceLock<Frames>,
    out: Mutex<VecDeque<Vec<u8>>>,
}

impl netif::Driver for FakeNetif {
    fn info(&self) -> &netif::Info {
        &INFO
    }

    fn mac(&self) -> Option<[u8; 6]> {
        Some(MAC_A)
    }

    fn transmit(&self, frame: &[u8]) -> Result<(), TransmitError> {
        self.out.lock().unwrap().push_back(frame.to_vec());
        Ok(())
    }

    fn attach(&self, frames: Frames) {
        self.frames.set(frames).ok().unwrap();
    }
}

fn frames(netif: &Netif) -> &Frames {
    netif.downcast_ref::<FakeNetif>().unwrap().frames.get().unwrap()
}

/// A peer `Net` with a static address, wired to the device.
fn peer_for(netif: Netif) -> (&'static Net, Arc<AtomicBool>) {
    let peer: &'static Net = Box::leak(Box::new(Net::with_config(Config::default())));
    let peer_link = Arc::new(TestLink { info: eth(MAC_B), out: Mutex::new(VecDeque::new()) });
    let id = peer.add_link(peer_link.clone(), None);
    peer.enable(id).unwrap();
    {
        let mut inner = peer.lock();
        inner.stack.set_ipv4(id, config(IP_B));
        inner.stack.set_link_up(id, true);
    }
    let stop = Arc::new(AtomicBool::new(false));
    let running = stop.clone();
    thread::spawn(move || {
        let fake = netif.downcast_ref::<FakeNetif>().unwrap();
        while !running.load(Ordering::Relaxed) {
            let frames: Vec<_> = fake.out.lock().unwrap().drain(..).collect();
            for f in frames {
                peer.receive(id, &f, net::now());
            }
            let frames: Vec<_> = peer_link.out.lock().unwrap().drain(..).collect();
            for f in frames {
                fake.frames.get().unwrap().deliver(Frame::from(f.into_boxed_slice()));
            }
            peer.poll(net::now());
            thread::sleep(Duration::from_millis(1));
        }
    });
    (peer, stop)
}

fn eventually(within: Duration, condition: impl Fn() -> bool) -> bool {
    let deadline = devkit::time::Instant::now() + within;
    while devkit::time::Instant::now() < deadline {
        if condition() {
            return true;
        }
        thread::sleep(Duration::from_millis(10));
    }
    condition()
}

struct Nobody;

impl netif::Receiver for Nobody {
    fn receive(&self, _: Frame) -> bool {
        false
    }
    fn link_changed(&self, _: bool) {}
    fn reconnected(&self) {}
    fn transmit_ready(&self) {}
    fn removed(&self) {}
}

#[test]
fn a_device_is_listed_enabled_leased_disabled_and_removed() {
    in_task(|| {
        devkit::device::start().unwrap();
        let named = |hostname: &str| Config { hostname: Some(hostname.into()), ..Config::default() };
        crate::configure(named("first"));
        let netif = Netif::register(FakeNetif { frames: OnceLock::new(), out: Mutex::new(VecDeque::new()) });
        let (peer, stop) = peer_for(netif.clone());

        let sta = Interface::of(&netif).expect("not listed");
        assert_eq!(crate::interfaces(), vec![sta]);
        assert_eq!(sta.device_id(), Ok(Some(netif.id())));
        assert_eq!(sta.ipv4_mode(), Ok(Ipv4Mode::Dhcp));
        assert!(!sta.is_enabled() && !netif.is_open());
        assert_eq!(TcpStream::connect(SocketAddr::V4(SocketAddrV4::new(IP_B, 7))).err(), Some(Error::NoRoute));

        let other = netif.open(Arc::new(Nobody)).unwrap();
        assert_eq!(sta.enable(), Err(Error::InUse));
        drop(other);
        sta.enable().unwrap();
        assert!(sta.is_enabled() && netif.is_open());
        assert!(netif.open(Arc::new(Nobody)).is_err());

        let seen = serve(peer, 3600, Renewals::Answer, Duration::from_secs(20));
        assert_eq!(sta.ipv4(), None);
        frames(&netif).set_up(true);
        let lease = sta.wait_ipv4_timeout(Duration::from_secs(3)).unwrap();
        assert_eq!(lease.address, LEASED);
        assert!(sta.is_up());

        let listener = TcpBuilder::default().listen_in(peer, SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 7))).unwrap();
        let echo = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut buf = [0; 64];
            let n = stream.read(&mut buf).unwrap();
            stream.write_all(&buf[..n]).unwrap();
        });
        let stream = TcpBuilder::default().interface(sta).connect(SocketAddr::V4(SocketAddrV4::new(IP_B, 7))).unwrap();
        stream.write_all(b"through the device").unwrap();
        let mut buf = [0; 64];
        let n = stream.read_timeout(&mut buf, Duration::from_secs(2)).unwrap();
        assert_eq!(&buf[..n], b"through the device");
        echo.join();
        drop(stream);

        frames(&netif).set_up(false);
        assert!(eventually(Duration::from_secs(1), || sta.ipv4().is_none()));
        assert!(!sta.is_up());
        frames(&netif).set_up(true);
        assert_eq!(sta.wait_ipv4_timeout(Duration::from_secs(3)).map(|c| c.address), Ok(LEASED));

        let before = seen.lock().unwrap().len();
        frames(&netif).reconnected();
        thread::sleep(Duration::from_millis(500));
        assert_eq!(sta.ipv4().map(|c| c.address), Some(LEASED));
        assert!(seen.lock().unwrap().len() > before, "no recheck after the reconnection");

        sta.disable_timeout(Duration::from_secs(2)).unwrap();
        assert!(!sta.is_enabled() && !netif.is_open());
        assert_eq!(sta.ipv4(), None);
        assert!(eventually(Duration::from_secs(1), || seen.lock().unwrap().iter().any(|m| m.kind == RELEASE)));
        let other = netif.open(Arc::new(Nobody)).unwrap();
        drop(other);
        let before = seen.lock().unwrap().len();
        assert!(seen.lock().unwrap().iter().all(|m| m.hostname == b"first"));

        crate::configure(named("second"));
        sta.enable().unwrap();
        assert_eq!(sta.wait_ipv4_timeout(Duration::from_secs(3)).map(|c| c.address), Ok(LEASED));
        assert!(seen.lock().unwrap()[before..].iter().all(|m| m.hostname == b"second"));
        netif.remove();
        assert!(eventually(Duration::from_secs(1), || crate::interfaces().is_empty()));
        assert_eq!(sta.enable(), Err(Error::Removed));
        assert_eq!(sta.wait_ipv4_timeout(Duration::from_secs(1)), Err(Error::Removed));
        assert_eq!(Interface::of(&netif), None);
        stop.store(true, Ordering::Relaxed);
    });
}
