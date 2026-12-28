/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;
use core::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use core::time::Duration;

use devkit::executor;
use devkit::sync::Signal;
use devkit::time::Instant;

use crate::net::{Either, Ipv4Mode, Net, first};
use crate::stack::IfaceId;
use crate::wire::{Mac, be16};
use crate::{Ipv4Config, UdpBuilder, UdpSocket};

pub(crate) const SERVER_PORT: u16 = 67;
pub(crate) const CLIENT_PORT: u16 = 68;
const MAGIC: [u8; 4] = [99, 130, 83, 99];
const FIXED: usize = 236;
const BROADCAST_FLAG: u16 = 0x8000;

pub(crate) const DISCOVER: u8 = 1;
pub(crate) const OFFER: u8 = 2;
pub(crate) const REQUEST: u8 = 3;
pub(crate) const DECLINE: u8 = 4;
pub(crate) const ACK: u8 = 5;
pub(crate) const NAK: u8 = 6;
pub(crate) const RELEASE: u8 = 7;

const OPT_PAD: u8 = 0;
const OPT_SUBNET: u8 = 1;
const OPT_ROUTER: u8 = 3;
const OPT_DNS: u8 = 6;
const OPT_HOSTNAME: u8 = 12;
const OPT_REQUESTED: u8 = 50;
const OPT_LEASE: u8 = 51;
const OPT_TYPE: u8 = 53;
const OPT_SERVER: u8 = 54;
const OPT_PARAMS: u8 = 55;
const OPT_MAX_SIZE: u8 = 57;
const OPT_T1: u8 = 58;
const OPT_T2: u8 = 59;
const OPT_CLIENT_ID: u8 = 61;
const OPT_END: u8 = 255;

const MAX_DNS: usize = 3;
const FIRST_RETRY: Duration = Duration::from_secs(4);
const MAX_RETRY: Duration = Duration::from_secs(64);
const MIN_RENEW_RETRY: Duration = Duration::from_secs(60);
const LONGEST_SLEEP: Duration = Duration::from_secs(24 * 3600);
const JITTER_MS: u32 = 1000;
const REBOOT_TRIES: u32 = 2;
const REBOOT_WAIT: Duration = Duration::from_secs(2);
const PROBES: u32 = 2;
const PROBE_INTERVAL: Duration = Duration::from_millis(500);
const DECLINE_WAIT: Duration = Duration::from_secs(10);
const MAX_MESSAGE: u16 = 1500;
/// How often the gateway's answer and the server's are looked for.
const DETECT_STEP: Duration = Duration::from_millis(50);
const RELEASE_WAIT: Duration = Duration::from_secs(1);

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Message {
    pub op: u8,
    pub xid: u32,
    pub secs: u16,
    pub flags: u16,
    pub ciaddr: Ipv4Addr,
    pub yiaddr: Ipv4Addr,
    pub chaddr: Mac,
    pub kind: u8,
    pub server: Option<Ipv4Addr>,
    pub requested: Option<Ipv4Addr>,
    pub subnet: Option<Ipv4Addr>,
    pub router: Option<Ipv4Addr>,
    pub dns: Vec<Ipv4Addr>,
    pub lease: Option<u32>,
    pub t1: Option<u32>,
    pub t2: Option<u32>,
    pub hostname: Vec<u8>,
    pub max_size: Option<u16>,
}

impl Default for Message {
    fn default() -> Self {
        Self {
            op: 0,
            xid: 0,
            secs: 0,
            flags: 0,
            ciaddr: Ipv4Addr::UNSPECIFIED,
            yiaddr: Ipv4Addr::UNSPECIFIED,
            chaddr: [0; 6],
            kind: 0,
            server: None,
            requested: None,
            subnet: None,
            router: None,
            dns: Vec::new(),
            lease: None,
            t1: None,
            t2: None,
            hostname: Vec::new(),
            max_size: None,
        }
    }
}

fn addr_at(p: &[u8], at: usize) -> Ipv4Addr {
    Ipv4Addr::new(p[at], p[at + 1], p[at + 2], p[at + 3])
}

impl Message {
    pub fn encode(&self) -> Vec<u8> {
        let mut p = alloc::vec![0u8; FIXED];
        p[0] = self.op;
        p[1] = 1;
        p[2] = 6;
        p[4..8].copy_from_slice(&self.xid.to_be_bytes());
        p[8..10].copy_from_slice(&self.secs.to_be_bytes());
        p[10..12].copy_from_slice(&self.flags.to_be_bytes());
        p[12..16].copy_from_slice(&self.ciaddr.octets());
        p[16..20].copy_from_slice(&self.yiaddr.octets());
        p[28..34].copy_from_slice(&self.chaddr);
        p.extend_from_slice(&MAGIC);
        p.extend_from_slice(&[OPT_TYPE, 1, self.kind]);
        let mut addr = |code: u8, a: Option<Ipv4Addr>| {
            if let Some(a) = a {
                p.extend_from_slice(&[code, 4]);
                p.extend_from_slice(&a.octets());
            }
        };
        addr(OPT_SERVER, self.server);
        addr(OPT_REQUESTED, self.requested);
        addr(OPT_SUBNET, self.subnet);
        addr(OPT_ROUTER, self.router);
        if !self.dns.is_empty() {
            p.extend_from_slice(&[OPT_DNS, (self.dns.len() * 4) as u8]);
            for a in &self.dns {
                p.extend_from_slice(&a.octets());
            }
        }
        for (code, value) in [(OPT_LEASE, self.lease), (OPT_T1, self.t1), (OPT_T2, self.t2)] {
            if let Some(v) = value {
                p.extend_from_slice(&[code, 4]);
                p.extend_from_slice(&v.to_be_bytes());
            }
        }
        if self.op == 1 {
            p.extend_from_slice(&[OPT_PARAMS, 4, OPT_SUBNET, OPT_ROUTER, OPT_DNS, OPT_LEASE]);
            p.extend_from_slice(&[OPT_CLIENT_ID, 7, 1]);
            p.extend_from_slice(&self.chaddr);
        }
        if !self.hostname.is_empty() {
            let name = &self.hostname[..self.hostname.len().min(255)];
            p.extend_from_slice(&[OPT_HOSTNAME, name.len() as u8]);
            p.extend_from_slice(name);
        }
        if let Some(size) = self.max_size {
            p.extend_from_slice(&[OPT_MAX_SIZE, 2]);
            p.extend_from_slice(&size.to_be_bytes());
        }
        p.push(OPT_END);
        p
    }

    pub fn decode(p: &[u8]) -> Option<Self> {
        if p.len() < FIXED + MAGIC.len() || p[1] != 1 || p[2] != 6 || p[FIXED..FIXED + 4] != MAGIC {
            return None;
        }
        let mut m = Self {
            op: p[0],
            xid: u32::from_be_bytes(p[4..8].try_into().unwrap()),
            secs: be16(p, 8),
            flags: be16(p, 10),
            ciaddr: addr_at(p, 12),
            yiaddr: addr_at(p, 16),
            chaddr: p[28..34].try_into().unwrap(),
            ..Self::default()
        };
        let mut opts = &p[FIXED + 4..];
        while let [code, rest @ ..] = opts {
            match *code {
                OPT_PAD => {
                    opts = rest;
                    continue;
                }
                OPT_END => break,
                _ => {}
            }
            let (&len, rest) = rest.split_first()?;
            let value = rest.get(..usize::from(len))?;
            let addr = || (value.len() >= 4).then(|| addr_at(value, 0));
            let secs = || value.try_into().ok().map(u32::from_be_bytes);
            match *code {
                OPT_TYPE => m.kind = *value.first()?,
                OPT_SERVER => m.server = addr(),
                OPT_REQUESTED => m.requested = addr(),
                OPT_SUBNET => m.subnet = addr(),
                OPT_ROUTER => m.router = addr(),
                OPT_DNS => m.dns = value.chunks_exact(4).take(MAX_DNS).map(|c| addr_at(c, 0)).collect(),
                OPT_LEASE => m.lease = secs(),
                OPT_T1 => m.t1 = secs(),
                OPT_T2 => m.t2 = secs(),
                OPT_HOSTNAME => m.hostname = value.to_vec(),
                OPT_MAX_SIZE if value.len() == 2 => m.max_size = Some(be16(value, 0)),
                _ => {}
            }
            opts = &rest[usize::from(len)..];
        }
        (m.kind != 0).then_some(m)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Lease {
    pub config: Ipv4Config,
    pub dns: Vec<Ipv4Addr>,
    pub server: Ipv4Addr,
    pub lease: Duration,
    pub t1: Duration,
    pub t2: Duration,
}

impl Lease {
    fn from_ack(ack: &Message) -> Option<Self> {
        if ack.yiaddr.is_unspecified() {
            return None;
        }
        let prefix_len = ack.subnet.map_or(24, |m| m.to_bits().leading_ones() as u8);
        let lease = u64::from(ack.lease?);
        Some(Self {
            config: Ipv4Config { address: ack.yiaddr, prefix_len, gateway: ack.router },
            dns: ack.dns.clone(),
            server: ack.server?,
            lease: Duration::from_secs(lease),
            t1: Duration::from_secs(ack.t1.map_or(lease / 2, u64::from)),
            t2: Duration::from_secs(ack.t2.map_or(lease * 7 / 8, u64::from)),
        })
    }
}

/// The last lease of an interface, to ask for again, and the gateway's MAC,
/// to tell whether the link reached the same network (RFC 4436).
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Remembered {
    pub lease: Lease,
    pub bound_at: Instant,
    pub gateway_mac: Option<Mac>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Stop {
    /// Sends RELEASE for the lease in use first.
    Release,
    Quiet,
}

/// How the stack's task steers a client.
pub(crate) struct Control {
    pub stop: Signal<Stop>,
    /// The link came back, maybe to another network.
    pub recheck: Signal<()>,
}

impl Control {
    pub fn new() -> Self {
        Self { stop: Signal::new(), recheck: Signal::new() }
    }
}

enum Confirmed {
    /// The gateway answered from the MAC it had: the lease holds.
    Reachable,
    Acked(Lease),
    Failed,
}

struct Client {
    net: &'static Net,
    iface: IfaceId,
    mac: Mac,
    socket: UdpSocket,
    hostname: Option<String>,
    /// When the current exchange began, for `secs`.
    started: Cell<Instant>,
    /// Address and server of the lease in use.
    bound: Cell<Option<(Ipv4Addr, Ipv4Addr)>>,
}

fn broadcast() -> SocketAddr {
    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::BROADCAST, SERVER_PORT))
}

fn server(addr: Ipv4Addr) -> SocketAddr {
    SocketAddr::V4(SocketAddrV4::new(addr, SERVER_PORT))
}

async fn sleep(d: Duration) {
    let mut left = d;
    while !left.is_zero() {
        let step = left.min(LONGEST_SLEEP);
        executor::sleep(step).await;
        left -= step;
    }
}

/// RFC 2131 4.1: within a second either way.
fn jittered(d: Duration) -> Duration {
    let ms = devkit::random::u32() % (2 * JITTER_MS + 1);
    (d + Duration::from_millis(u64::from(ms))).saturating_sub(Duration::from_millis(u64::from(JITTER_MS)))
}

impl Client {
    fn request(&self, kind: u8, xid: u32) -> Message {
        Message {
            op: 1,
            xid,
            secs: self.started.get().elapsed().as_secs().min(u64::from(u16::MAX)) as u16,
            flags: BROADCAST_FLAG,
            chaddr: self.mac,
            kind,
            hostname: self.hostname.as_ref().map_or(Vec::new(), |h| h.as_bytes().to_vec()),
            max_size: Some(MAX_MESSAGE),
            ..Message::default()
        }
    }

    fn send(&self, m: &Message, to: SocketAddr) {
        let _ = self.socket.send_to(&m.encode(), to);
    }

    /// The first reply to `xid` of one of `kinds` within `timeout`.
    async fn reply(&self, xid: u32, kinds: &[u8], timeout: Duration) -> Option<Message> {
        let deadline = Instant::now() + timeout;
        let mut buf = alloc::vec![0u8; usize::from(MAX_MESSAGE)];
        loop {
            let left = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
            let (n, _) = executor::timeout(left, self.socket.recv_from_async(&mut buf)).await.ok()?.ok()?;
            if let Some(m) = Message::decode(&buf[..n])
                && m.op == 2
                && m.xid == xid
                && m.chaddr == self.mac
                && kinds.contains(&m.kind)
            {
                return Some(m);
            }
        }
    }

    /// An ACK for `address`, or `None` on a NAK or any other address.
    fn accepted(ack: &Message, address: Ipv4Addr) -> Option<Lease> {
        (ack.kind == ACK && ack.yiaddr == address).then(|| Lease::from_ack(ack)).flatten()
    }

    async fn acquire(&self) -> Lease {
        self.started.set(Instant::now());
        let mut retry = FIRST_RETRY;
        loop {
            let xid = devkit::random::u32();
            self.send(&self.request(DISCOVER, xid), broadcast());
            if let Some(offer) = self.reply(xid, &[OFFER], jittered(retry)).await
                && let Some(lease) = self.select(&offer).await
            {
                return lease;
            }
            retry = (retry * 2).min(MAX_RETRY);
        }
    }

    async fn select(&self, offer: &Message) -> Option<Lease> {
        let xid = devkit::random::u32();
        let mut retry = FIRST_RETRY;
        for _ in 0..4 {
            let mut request = self.request(REQUEST, xid);
            request.requested = Some(offer.yiaddr);
            request.server = offer.server;
            self.send(&request, broadcast());
            match self.reply(xid, &[ACK, NAK], jittered(retry)).await {
                Some(ack) => return Self::accepted(&ack, offer.yiaddr),
                None => retry = (retry * 2).min(MAX_RETRY),
            }
        }
        None
    }

    /// INIT-REBOOT: asks for the address held before; `None` sends the
    /// client to DISCOVER.
    async fn reboot(&self, address: Ipv4Addr) -> Option<Lease> {
        self.started.set(Instant::now());
        let xid = devkit::random::u32();
        for _ in 0..REBOOT_TRIES {
            let mut request = self.request(REQUEST, xid);
            request.requested = Some(address);
            self.send(&request, broadcast());
            if let Some(ack) = self.reply(xid, &[ACK, NAK], jittered(REBOOT_WAIT)).await {
                return Self::accepted(&ack, address);
            }
        }
        None
    }

    /// RFC 4436: whether the lease still holds where the link now is. Asks
    /// the gateway for its MAC and the server for the address (INIT-REBOOT)
    /// at once, and takes whichever answers first.
    async fn confirm(&self, remembered: &Remembered) -> Confirmed {
        self.started.set(Instant::now());
        let config = remembered.lease.config;
        let ethernet = self.net.lock().stack.link_info(self.iface).medium == crate::link::Medium::Ethernet;
        let gateway = config.gateway.filter(|_| ethernet).and_then(|gateway| {
            let mac = remembered.gateway_mac.or_else(|| self.net.lock().stack.arp_lookup(self.iface, gateway));
            mac.map(|mac| (gateway, mac))
        });
        let xid = devkit::random::u32();
        let mut outcome = Confirmed::Failed;
        'tries: for _ in 0..REBOOT_TRIES {
            let mut request = self.request(REQUEST, xid);
            request.requested = Some(config.address);
            self.send(&request, broadcast());
            if let Some((gateway, mac)) = gateway {
                self.net.lock().with_tx(|stack, tx| stack.detect_network(self.iface, config.address, gateway, mac, tx));
            }
            let deadline = Instant::now() + jittered(REBOOT_WAIT);
            while Instant::now() < deadline {
                let ack = self.reply(xid, &[ACK, NAK], DETECT_STEP).await;
                if self.net.lock().stack.detection_done(self.iface) {
                    outcome = Confirmed::Reachable;
                    break 'tries;
                }
                if let Some(ack) = ack {
                    outcome = Self::accepted(&ack, config.address).map_or(Confirmed::Failed, Confirmed::Acked);
                    break 'tries;
                }
            }
        }
        let mut inner = self.net.lock();
        inner.stack.stop_detection(self.iface);
        if !matches!(outcome, Confirmed::Reachable) {
            inner.stack.forget_neighbors(self.iface);
        }
        drop(inner);
        outcome
    }

    /// RFC 5227 probes; `false` when another host has the address.
    async fn probe(&self, address: Ipv4Addr) -> bool {
        let medium = self.net.lock().stack.link_info(self.iface).medium;
        if medium != crate::link::Medium::Ethernet {
            return true;
        }
        for _ in 0..PROBES {
            self.net.lock().with_tx(|stack, tx| stack.arp_probe(self.iface, address, tx));
            executor::sleep(PROBE_INTERVAL).await;
        }
        executor::sleep(PROBE_INTERVAL).await;
        !self.net.lock().stack.arp_probe_done(self.iface)
    }

    fn decline(&self, lease: &Lease) {
        let mut decline = self.request(DECLINE, devkit::random::u32());
        decline.requested = Some(lease.config.address);
        decline.server = Some(lease.server);
        decline.flags = 0;
        self.send(&decline, broadcast());
    }

    /// Renews toward the server, then rebinds toward anyone, until the lease
    /// runs out. `None` on a NAK, another address, or the end of the lease.
    async fn extend(&self, lease: &Lease, bound_at: Instant) -> Option<Lease> {
        self.started.set(Instant::now());
        loop {
            let elapsed = bound_at.elapsed();
            if elapsed >= lease.lease {
                return None;
            }
            let rebinding = elapsed >= lease.t2;
            let until = if rebinding { lease.lease } else { lease.t2 } - elapsed;
            let wait = (until / 2).max(MIN_RENEW_RETRY).min(until);
            let xid = devkit::random::u32();
            let mut request = self.request(REQUEST, xid);
            request.ciaddr = lease.config.address;
            request.flags = 0;
            let to = if rebinding { broadcast() } else { server(lease.server) };
            self.send(&request, to);
            if let Some(ack) = self.reply(xid, &[ACK, NAK], wait).await {
                return Self::accepted(&ack, lease.config.address);
            }
        }
    }

    /// Not once the interface left `Ipv4Mode::Dhcp`.
    fn apply(&self, lease: Option<(&Lease, Instant)>) {
        let mut inner = self.net.lock();
        let Ok(slot) = inner.slot_mut(self.iface) else { return };
        if slot.mode != Ipv4Mode::Dhcp {
            return;
        }
        let same_gateway = |r: &&Remembered| lease.is_some_and(|(l, _)| r.lease.config.gateway == l.config.gateway);
        let gateway_mac = slot.remembered.as_ref().filter(same_gateway).and_then(|r| r.gateway_mac);
        slot.remembered = lease.map(|(lease, bound_at)| Remembered { lease: lease.clone(), bound_at, gateway_mac });
        self.bound.set(lease.map(|(l, _)| (l.config.address, l.server)));
        let config = lease.map(|(l, _)| l.config);
        if inner.stack.ipv4(self.iface) != config {
            inner.stack.set_ipv4(self.iface, config);
        }
        inner.stack.set_dns_servers(self.iface, lease.map_or(&[][..], |(l, _)| &l.dns));
        inner.wake();
    }

    fn forget(&self) {
        if let Ok(slot) = self.net.lock().slot_mut(self.iface) {
            slot.remembered = None;
        }
    }

    /// Returns once the RELEASE left: its next hop is known by ARP, or a
    /// while passed.
    async fn release(&self) {
        let Some(server) = self.send_release() else { return };
        let deadline = Instant::now() + RELEASE_WAIT;
        while Instant::now() < deadline {
            let inner = self.net.lock();
            if inner.stack.link_info(self.iface).medium != crate::link::Medium::Ethernet {
                return;
            }
            let hop = inner.stack.next_hop_on(self.iface, server);
            if hop.is_none_or(|hop| inner.stack.arp_lookup(self.iface, hop).is_some()) {
                return;
            }
            drop(inner);
            executor::sleep(DETECT_STEP).await;
        }
    }

    fn send_release(&self) -> Option<Ipv4Addr> {
        let (address, at) = self.bound.take()?;
        let mut release = self.request(RELEASE, devkit::random::u32());
        release.ciaddr = address;
        release.server = Some(at);
        release.flags = 0;
        self.send(&release, server(at));
        if let Ok(slot) = self.net.lock().slot_mut(self.iface)
            && let Some(remembered) = slot.remembered.as_mut()
        {
            remembered.lease.lease = Duration::ZERO;
        }
        Some(at)
    }

    /// A lease, from what was remembered if it still holds.
    async fn lease(&self) -> (Lease, Instant) {
        let remembered = self.net.lock().slot(self.iface).ok().and_then(|s| s.remembered.clone());
        if let Some(remembered) = remembered {
            if remembered.bound_at.elapsed() < remembered.lease.lease {
                match self.confirm(&remembered).await {
                    Confirmed::Reachable => return (remembered.lease, remembered.bound_at),
                    // Not probed: the server confirmed the address that the
                    // interface held until the link went down.
                    Confirmed::Acked(lease) => return (lease, Instant::now()),
                    Confirmed::Failed => self.forget(),
                }
            } else if let Some(lease) = self.reboot(remembered.lease.config.address).await {
                if self.probe(lease.config.address).await {
                    return (lease, Instant::now());
                }
                self.declined(&lease).await;
            } else {
                self.forget();
            }
        }
        loop {
            let lease = self.acquire().await;
            if self.probe(lease.config.address).await {
                return (lease, Instant::now());
            }
            self.declined(&lease).await;
        }
    }

    async fn declined(&self, lease: &Lease) {
        self.decline(lease);
        self.forget();
        sleep(DECLINE_WAIT).await;
    }

    /// Keeps a lease until it is lost.
    async fn serve(&self, control: &Control) -> ! {
        loop {
            let (mut lease, mut bound_at) = self.lease().await;
            loop {
                self.apply(Some((&lease, bound_at)));
                let renew = sleep((bound_at + lease.t1).checked_duration_since(Instant::now()).unwrap_or_default());
                match first(renew, control.recheck.wait_async()).await {
                    Either::Left(()) => match self.extend(&lease, bound_at).await {
                        Some(next) => (lease, bound_at) = (next, Instant::now()),
                        None => break,
                    },
                    Either::Right(()) => {
                        let remembered = Remembered { lease: lease.clone(), bound_at, gateway_mac: None };
                        match self.confirm(&remembered).await {
                            Confirmed::Reachable => {}
                            Confirmed::Acked(next) => (lease, bound_at) = (next, Instant::now()),
                            Confirmed::Failed => break,
                        }
                    }
                }
            }
            self.apply(None);
            self.bound.set(None);
        }
    }
}

/// Keeps a DHCP lease on `iface` until `control` stops it.
pub(crate) async fn run(net: &'static Net, iface: IfaceId, control: alloc::sync::Arc<Control>) {
    let mac = net.lock().stack.link_info(iface).mac;
    let any = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, CLIENT_PORT));
    let Ok(socket) = UdpBuilder::default().iface_id(iface).rx_buffer(2048).bind_in(net, any) else {
        devkit::error!("dhcp: port {CLIENT_PORT} on {iface} is taken");
        control.stop.wait_async().await;
        return;
    };
    let hostname = net.config().hostname.clone();
    let client =
        Client { net, iface, mac, socket, hostname, started: Cell::new(Instant::now()), bound: Cell::new(None) };
    let stop = match first(control.stop.wait_async(), client.serve(&control)).await {
        Either::Left(stop) => stop,
        Either::Right(never) => never,
    };
    if stop == Stop::Release {
        client.release().await;
    }
    net.kick();
}
