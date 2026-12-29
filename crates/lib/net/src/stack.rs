/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::mem;
use core::net::Ipv4Addr;

use core::time::Duration;

use crate::Error;
use crate::arp::{self, Resolve};
use crate::icmp::{self, CODE_PORT, CODE_PROTOCOL};
use crate::link::{LinkInfo, Medium};
use crate::time::Instant;
use crate::{frag, tcp, udp};
use crate::wire::{
    ARP_LEN, ARP_REPLY, ARP_REQUEST, Arp, BROADCAST_MAC, DEFAULT_TTL, ETHERNET_HEADER, ETHERNET_MIN_FRAME,
    ETHERTYPE_ARP, ETHERTYPE_IPV4, Ethernet, IPV4_HEADER, Ipv4, Mac, PROTO_ICMP, PROTO_TCP, PROTO_UDP,
};

const LOOPBACK_MTU: usize = 16384;
const LOOPBACK_QUEUE: usize = 16;
const ANNOUNCEMENTS: u8 = 2;
const ANNOUNCE_INTERVAL: Duration = Duration::from_secs(2);

pub(crate) type Tx<'a> = dyn FnMut(IfaceId, &[u8]) -> bool + 'a;

/// Not given to another interface after.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IfaceId(u16);

impl IfaceId {
    pub const LOOPBACK: IfaceId = IfaceId(0);

    pub(crate) fn index(self) -> usize {
        usize::from(self.0)
    }

    pub(crate) fn from_index(index: usize) -> Self {
        Self(index as u16)
    }
}

impl core::fmt::Display for IfaceId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "if{}", self.0)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SocketId {
    Udp(usize),
    Tcp(usize),
    Listener(usize),
    Iface(IfaceId),
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct IfaceStats {
    pub rx_frames: u32,
    pub rx_dropped: u32,
    /// Frames the link handed over while the stack's queue was full.
    pub rx_overflow: u32,
    pub tx_frames: u32,
    pub tx_dropped: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ipv4Config {
    pub address: Ipv4Addr,
    pub prefix_len: u8,
    pub gateway: Option<Ipv4Addr>,
}

impl Ipv4Config {
    fn mask(&self) -> u32 {
        u32::MAX.checked_shl(32 - u32::from(self.prefix_len)).unwrap_or(0)
    }

    pub fn contains(&self, ip: Ipv4Addr) -> bool {
        (ip.to_bits() ^ self.address.to_bits()) & self.mask() == 0
    }

    pub fn broadcast(&self) -> Ipv4Addr {
        Ipv4Addr::from_bits(self.address.to_bits() | !self.mask())
    }
}

struct Iface {
    info: LinkInfo,
    up: bool,
    removed: bool,
    /// Routes and name servers of higher ones come first.
    priority: u8,
    ipv4: Option<Ipv4Config>,
    dns: Vec<Ipv4Addr>,
    stats: IfaceStats,
    /// Gratuitous ARPs still to send for the address, from `announce_at`.
    announce: u8,
    announce_at: Instant,
    /// An address being checked before use, and whether someone else has it.
    probing: Option<Ipv4Addr>,
    conflict: bool,
    /// RFC 4436: the gateway asked whether it is still there, and whether it
    /// answered.
    detecting: Option<(Ipv4Addr, Mac)>,
    reachable: bool,
}

impl Iface {
    fn announce_soon(&mut self) {
        let announce = self.up && self.info.medium == Medium::Ethernet && self.ipv4.is_some();
        self.announce = if announce { ANNOUNCEMENTS } else { 0 };
        self.announce_at = Instant::ZERO;
    }

    fn header_len(&self) -> usize {
        match self.info.medium {
            Medium::Ethernet => ETHERNET_HEADER,
            Medium::Ip => 0,
        }
    }
}

/// The protocol state of every interface, driven by `receive` and `poll`.
/// Performs no I/O and reads no clock of its own; frames go out through the
/// `tx` passed to either, which returns whether the link took the frame.
pub struct Stack {
    ifaces: Vec<Iface>,
    loopback: VecDeque<Vec<u8>>,
    arp: arp::Cache,
    buf: Vec<u8>,
    ident: u16,
    frag: frag::Reassembly,
    pub(crate) icmp_limit: icmp::Limiter,
    pub(crate) udp: udp::Sockets,
    pub(crate) tcp: tcp::Sockets,
    pub(crate) woken: Vec<SocketId>,
    dns_generation: u32,
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

impl Stack {
    pub fn new() -> Self {
        let mut stack = Self {
            ifaces: Vec::new(),
            loopback: VecDeque::new(),
            arp: arp::Cache::default(),
            buf: Vec::new(),
            ident: 0,
            frag: frag::Reassembly::default(),
            icmp_limit: icmp::Limiter::default(),
            udp: udp::Sockets::default(),
            tcp: tcp::Sockets::default(),
            woken: Vec::new(),
            dns_generation: 0,
        };
        let lo = stack.add_interface(LinkInfo { medium: Medium::Ip, mac: [0; 6], mtu: LOOPBACK_MTU });
        stack.set_ipv4(lo, Some(Ipv4Config { address: Ipv4Addr::LOCALHOST, prefix_len: 8, gateway: None }));
        stack.set_link_up(lo, true);
        stack
    }

    /// The interface starts down, without an address, of priority 0.
    pub fn add_interface(&mut self, info: LinkInfo) -> IfaceId {
        let id = IfaceId(u16::try_from(self.ifaces.len()).expect("too many interfaces"));
        self.ifaces.push(Iface {
            info,
            up: false,
            removed: false,
            priority: 0,
            ipv4: None,
            dns: Vec::new(),
            stats: IfaceStats::default(),
            announce: 0,
            announce_at: Instant::ZERO,
            probing: None,
            conflict: false,
            detecting: None,
            reachable: false,
        });
        id
    }

    /// Down and without an address for good; its id is not given again.
    pub fn remove_interface(&mut self, id: IfaceId) {
        self.set_link_up(id, false);
        self.set_ipv4(id, None);
        self.set_dns_servers(id, &[]);
        self.iface_mut(id).removed = true;
    }

    pub fn set_priority(&mut self, id: IfaceId, priority: u8) {
        if self.iface(id).priority != priority {
            self.iface_mut(id).priority = priority;
            self.dns_generation = self.dns_generation.wrapping_add(1);
        }
    }

    pub fn priority(&self, id: IfaceId) -> u8 {
        self.iface(id).priority
    }

    /// Interfaces that are up, of the highest priority first, then in the
    /// order they were added.
    fn by_priority(&self) -> impl Iterator<Item = (IfaceId, &Iface)> {
        let mut ids: Vec<usize> = (1..self.ifaces.len()).filter(|&n| self.ifaces[n].up).collect();
        ids.sort_by_key(|&n| core::cmp::Reverse(self.ifaces[n].priority));
        ids.into_iter().map(|n| (IfaceId(n as u16), &self.ifaces[n]))
    }

    pub fn set_link_up(&mut self, id: IfaceId, up: bool) {
        let iface = self.iface_mut(id);
        iface.up = up;
        iface.announce_soon();
        if !up {
            self.arp.forget_iface(id);
        }
    }

    pub fn is_link_up(&self, id: IfaceId) -> bool {
        self.iface(id).up
    }

    pub fn set_ipv4(&mut self, id: IfaceId, config: Option<Ipv4Config>) {
        assert!(config.is_none_or(|c| c.prefix_len <= 32));
        let iface = self.iface_mut(id);
        iface.ipv4 = config;
        iface.announce_soon();
        self.arp.forget_iface(id);
        if !self.woken.contains(&SocketId::Iface(id)) {
            self.woken.push(SocketId::Iface(id));
        }
    }

    pub fn ipv4(&self, id: IfaceId) -> Option<Ipv4Config> {
        self.iface(id).ipv4
    }

    pub fn set_dns_servers(&mut self, id: IfaceId, servers: &[Ipv4Addr]) {
        let dns = &mut self.iface_mut(id).dns;
        if dns != servers {
            dns.clear();
            dns.extend_from_slice(servers);
            self.dns_generation = self.dns_generation.wrapping_add(1);
        }
    }

    pub fn dns_servers(&self, id: IfaceId) -> &[Ipv4Addr] {
        &self.iface(id).dns
    }

    /// Changes whenever an interface's DNS servers do.
    pub(crate) fn dns_generation(&self) -> u32 {
        self.dns_generation
    }

    /// The DNS servers of the interfaces that are up, in the order of routes.
    pub(crate) fn name_servers(&self) -> Vec<Ipv4Addr> {
        let mut servers: Vec<Ipv4Addr> = Vec::new();
        for (_, iface) in self.by_priority() {
            for server in &iface.dns {
                if !servers.contains(server) {
                    servers.push(*server);
                }
            }
        }
        servers
    }

    pub fn link_info(&self, id: IfaceId) -> LinkInfo {
        self.iface(id).info
    }

    /// A link may learn its address only once it comes up.
    pub(crate) fn set_link_info(&mut self, id: IfaceId, info: LinkInfo) {
        self.iface_mut(id).info = info;
    }

    /// Those not removed, but the loopback interface.
    pub(crate) fn iface_ids(&self) -> impl Iterator<Item = IfaceId> + use<'_> {
        (1..self.ifaces.len()).filter(|&n| !self.ifaces[n].removed).map(|n| IfaceId(n as u16))
    }

    pub(crate) fn arp_lookup(&self, id: IfaceId, ip: Ipv4Addr) -> Option<Mac> {
        self.arp.lookup(id, ip)
    }

    /// For a link that may have reached another network.
    pub(crate) fn forget_neighbors(&mut self, id: IfaceId) {
        self.arp.forget_iface(id);
    }

    pub fn stats(&self, id: IfaceId) -> IfaceStats {
        self.iface(id).stats
    }

    pub fn receive(&mut self, id: IfaceId, frame: &[u8], now: Instant, tx: &mut Tx) {
        let iface = self.iface_mut(id);
        let header = iface.header_len();
        if !iface.up || frame.len() <= header || frame.len() > header + iface.info.mtu {
            iface.stats.rx_dropped += 1;
            return;
        }
        iface.stats.rx_frames += 1;
        match iface.info.medium {
            Medium::Ip => self.ipv4_input(id, frame, now, tx),
            Medium::Ethernet => {
                let mac = iface.info.mac;
                let Some(eth) = Ethernet::parse(frame) else { return };
                if eth.src == mac || (eth.dst != mac && eth.dst != BROADCAST_MAC) {
                    return;
                }
                match eth.ethertype {
                    ETHERTYPE_ARP => self.arp_input(id, eth.payload, now, tx),
                    ETHERTYPE_IPV4 => self.ipv4_input(id, eth.payload, now, tx),
                    _ => {}
                }
            }
        }
    }

    /// Sends what is due by `now` and returns when to poll next; `None` waits
    /// for the next `receive` or call on the stack.
    pub fn poll(&mut self, now: Instant, tx: &mut Tx) -> Option<Instant> {
        for _ in 0..self.loopback.len() {
            let Some(frame) = self.loopback.pop_front() else { break };
            self.receive(IfaceId::LOOPBACK, &frame, now, tx);
        }
        let mut requests = Vec::new();
        let arp = self.arp.poll(now, |id, ip| requests.push((id, ip)));
        for (id, ip) in requests {
            self.send_arp_request(id, ip, tx);
        }
        let announce = self.announce(now, tx);
        let frag = self.frag.poll(now);
        let tcp = self.tcp_poll(now, tx);
        let next = [arp, announce, frag, tcp].into_iter().flatten().min();
        if self.loopback.is_empty() { next } else { Some(now) }
    }

    /// The earliest time `poll` has work, without doing it.
    pub(crate) fn next_deadline(&self) -> Option<Instant> {
        if !self.loopback.is_empty() {
            return Some(Instant::ZERO);
        }
        let announce = self.ifaces.iter().filter(|i| i.announce > 0).map(|i| i.announce_at).min();
        [self.arp.next_deadline(), announce, self.frag.next_deadline(), self.tcp_next_deadline()]
            .into_iter()
            .flatten()
            .min()
    }

    /// Out of `via` if given, as `route_from` chooses.
    #[inline(always)]
    pub(crate) fn send_ipv4(
        &mut self,
        via: Option<IfaceId>,
        src: Option<Ipv4Addr>,
        dst: Ipv4Addr,
        protocol: u8,
        len: usize,
        now: Instant,
        tx: &mut Tx,
        fill: impl FnOnce(&mut [u8], Ipv4Addr),
    ) -> Result<(), Error> {
        let (id, next_hop) = self.route_from(via, src, dst).ok_or(Error::NoRoute)?;
        self.send_ipv4_on(id, next_hop, src, dst, protocol, len, now, tx, fill)
    }

    /// The next hop toward `dst` out of interface `id`.
    pub(crate) fn next_hop_on(&self, id: IfaceId, dst: Ipv4Addr) -> Option<Ipv4Addr> {
        if dst.is_broadcast() {
            return Some(dst);
        }
        let config = self.iface(id).ipv4?;
        if config.contains(dst) { Some(dst) } else { config.gateway }
    }

    /// `src` defaults to the interface's address.
    #[inline(always)]
    pub(crate) fn send_ipv4_on(
        &mut self,
        id: IfaceId,
        next_hop: Ipv4Addr,
        src: Option<Ipv4Addr>,
        dst: Ipv4Addr,
        protocol: u8,
        len: usize,
        now: Instant,
        tx: &mut Tx,
        fill: impl FnOnce(&mut [u8], Ipv4Addr),
    ) -> Result<(), Error> {
        let iface = self.iface(id);
        let src = match src {
            Some(src) => src,
            None => iface.ipv4.ok_or(Error::NoRoute)?.address,
        };
        if IPV4_HEADER + len > iface.info.mtu {
            return Err(Error::MessageTooLarge);
        }
        let header = iface.header_len();
        let medium = iface.info.medium;
        let broadcast = next_hop.is_broadcast() || iface.ipv4.is_some_and(|c| next_hop == c.broadcast());

        let mut buf = mem::take(&mut self.buf);
        buf.clear();
        buf.resize(header + IPV4_HEADER + len, 0);
        self.ident = self.ident.wrapping_add(1);
        let ip = Ipv4 { src, dst, protocol, ttl: DEFAULT_TTL, ident: self.ident, frag: 0 };
        ip.write_header(&mut buf[header..], len);
        fill(&mut buf[header + IPV4_HEADER..], src);
        let sent = match medium {
            Medium::Ip => self.emit(id, &buf, tx),
            Medium::Ethernet if broadcast => self.emit_ethernet(id, BROADCAST_MAC, ETHERTYPE_IPV4, &mut buf, tx),
            Medium::Ethernet => match self.arp.resolve(id, next_hop, now, &buf[header..]) {
                Resolve::Known(mac) => self.emit_ethernet(id, mac, ETHERTYPE_IPV4, &mut buf, tx),
                Resolve::Refresh(mac) => {
                    let sent = self.emit_ethernet(id, mac, ETHERTYPE_IPV4, &mut buf, tx);
                    self.send_arp_to(id, mac, next_hop, tx);
                    sent
                }
                Resolve::Request => {
                    self.send_arp_request(id, next_hop, tx);
                    true
                }
                Resolve::Waiting => true,
            },
        };
        self.buf = buf;
        if sent { Ok(()) } else { Err(Error::WouldBlock) }
    }

    /// RFC 5227: asks who has `address` without claiming it. Answers and
    /// other probes for it count until `arp_probe_done`.
    pub(crate) fn arp_probe(&mut self, id: IfaceId, address: Ipv4Addr, tx: &mut Tx) {
        let iface = self.iface_mut(id);
        if iface.probing != Some(address) {
            iface.probing = Some(address);
            iface.conflict = false;
        }
        let probe = Arp { op: ARP_REQUEST, sha: iface.info.mac, spa: Ipv4Addr::UNSPECIFIED, tha: [0; 6], tpa: address };
        self.send_arp(id, BROADCAST_MAC, &probe, tx);
    }

    /// RFC 4436: asks the gateway at `mac` for itself, from `address`, which
    /// the interface may not have yet. Its answer counts until
    /// `detection_done`.
    pub(crate) fn detect_network(&mut self, id: IfaceId, address: Ipv4Addr, gateway: Ipv4Addr, mac: Mac, tx: &mut Tx) {
        let iface = self.iface_mut(id);
        if iface.detecting != Some((gateway, mac)) {
            iface.detecting = Some((gateway, mac));
            iface.reachable = false;
        }
        let request = Arp { op: ARP_REQUEST, sha: iface.info.mac, spa: address, tha: [0; 6], tpa: gateway };
        self.send_arp(id, mac, &request, tx);
    }

    /// Whether the gateway answered from the same MAC. Ends the detection
    /// when it did.
    pub(crate) fn detection_done(&mut self, id: IfaceId) -> bool {
        let iface = self.iface_mut(id);
        if iface.reachable {
            iface.detecting = None;
            iface.reachable = false;
            return true;
        }
        false
    }

    pub(crate) fn stop_detection(&mut self, id: IfaceId) {
        let iface = self.iface_mut(id);
        iface.detecting = None;
        iface.reachable = false;
    }

    /// Whether another host claimed the probed address.
    pub(crate) fn arp_probe_done(&mut self, id: IfaceId) -> bool {
        let iface = self.iface_mut(id);
        iface.probing = None;
        mem::take(&mut iface.conflict)
    }

    #[cold]
    #[inline(never)]
    fn arp_input(&mut self, id: IfaceId, p: &[u8], now: Instant, tx: &mut Tx) {
        let Some(arp) = Arp::parse(p) else { return };
        let iface = self.iface_mut(id);
        if let Some(probed) = iface.probing
            && arp.sha != iface.info.mac
            && (arp.spa == probed || (arp.spa.is_unspecified() && arp.tpa == probed))
        {
            iface.conflict = true;
        }
        if arp.op == ARP_REPLY && iface.detecting == Some((arp.spa, arp.sha)) {
            iface.reachable = true;
        }
        let iface = self.iface(id);
        let Some(config) = iface.ipv4 else { return };
        let mac = iface.info.mac;
        let for_us = arp.tpa == config.address;
        if !arp.spa.is_unspecified()
            && let Some(packet) = self.arp.update(id, arp.spa, arp.sha, now, for_us)
        {
            let mut buf = mem::take(&mut self.buf);
            buf.clear();
            buf.resize(ETHERNET_HEADER, 0);
            buf.extend_from_slice(&packet);
            let _ = self.emit_ethernet(id, arp.sha, ETHERTYPE_IPV4, &mut buf, tx);
            self.buf = buf;
        }
        if for_us && arp.op == ARP_REQUEST {
            let reply = Arp { op: ARP_REPLY, sha: mac, spa: config.address, tha: arp.sha, tpa: arp.spa };
            self.send_arp(id, arp.sha, &reply, tx);
        }
    }

    fn send_arp_request(&mut self, id: IfaceId, ip: Ipv4Addr, tx: &mut Tx) {
        self.send_arp_to(id, BROADCAST_MAC, ip, tx);
    }

    fn send_arp_to(&mut self, id: IfaceId, dst: Mac, ip: Ipv4Addr, tx: &mut Tx) {
        let iface = self.iface(id);
        let spa = iface.ipv4.map_or(Ipv4Addr::UNSPECIFIED, |c| c.address);
        let request = Arp { op: ARP_REQUEST, sha: iface.info.mac, spa, tha: [0; 6], tpa: ip };
        self.send_arp(id, dst, &request, tx);
    }

    /// Sends the gratuitous ARPs that are due; returns when the next is.
    fn announce(&mut self, now: Instant, tx: &mut Tx) -> Option<Instant> {
        let mut next: Option<Instant> = None;
        for n in 0..self.ifaces.len() {
            let id = IfaceId(n as u16);
            let iface = &mut self.ifaces[n];
            if iface.announce == 0 {
                continue;
            }
            if iface.announce_at <= now {
                iface.announce -= 1;
                iface.announce_at = now + ANNOUNCE_INTERVAL;
                let (mac, address) = (iface.info.mac, iface.ipv4.unwrap().address);
                let gratuitous = Arp { op: ARP_REQUEST, sha: mac, spa: address, tha: [0; 6], tpa: address };
                self.send_arp(id, BROADCAST_MAC, &gratuitous, tx);
            }
            let iface = &self.ifaces[n];
            if iface.announce > 0 {
                next = Some(next.map_or(iface.announce_at, |t: Instant| t.min(iface.announce_at)));
            }
        }
        next
    }

    fn send_arp(&mut self, id: IfaceId, dst: Mac, arp: &Arp, tx: &mut Tx) {
        let mut buf = mem::take(&mut self.buf);
        buf.clear();
        buf.resize(ETHERNET_HEADER + ARP_LEN, 0);
        arp.write(&mut buf[ETHERNET_HEADER..]);
        let _ = self.emit_ethernet(id, dst, ETHERTYPE_ARP, &mut buf, tx);
        self.buf = buf;
    }

    /// `buf` holds the payload after room for the header.
    fn emit_ethernet(&mut self, id: IfaceId, dst: Mac, ethertype: u16, buf: &mut Vec<u8>, tx: &mut Tx) -> bool {
        Ethernet::write_header(buf, dst, self.iface(id).info.mac, ethertype);
        if buf.len() < ETHERNET_MIN_FRAME {
            buf.resize(ETHERNET_MIN_FRAME, 0);
        }
        self.emit(id, buf, tx)
    }

    fn ipv4_input(&mut self, id: IfaceId, p: &[u8], now: Instant, tx: &mut Tx) {
        let Some((ip, payload)) = Ipv4::parse(p) else { return };
        if !self.valid_source(id, ip.src) {
            return;
        }
        let whole;
        let payload = if ip.is_fragment() {
            let Some(data) = self.frag.add(&ip, payload, now) else { return };
            whole = data;
            &whole[..]
        } else {
            payload
        };
        let Some(config) = self.iface(id).ipv4 else {
            if ip.protocol == PROTO_UDP {
                self.udp_input(id, &ip, payload);
            }
            return;
        };
        let unicast = if id == IfaceId::LOOPBACK {
            ip.dst.is_loopback() || self.is_own_address(ip.dst)
        } else {
            ip.dst == config.address
        };
        if !unicast && !ip.dst.is_broadcast() && ip.dst != config.broadcast() {
            return;
        }
        match ip.protocol {
            PROTO_ICMP => self.icmp_input(&ip, unicast, payload, now, tx),
            PROTO_UDP => {
                if !self.udp_input(id, &ip, payload) && unicast {
                    self.send_unreachable(&ip, payload, CODE_PORT, now, tx);
                }
            }
            PROTO_TCP => self.tcp_input(id, &ip, unicast, payload, now, tx),
            _ if unicast => self.send_unreachable(&ip, payload, CODE_PROTOCOL, now, tx),
            _ => {}
        }
    }

    /// RFC 1122 3.2.1.3: no host sends from a broadcast or multicast address,
    /// and 127/8 never arrives from outside.
    fn valid_source(&self, id: IfaceId, src: Ipv4Addr) -> bool {
        if src.is_broadcast() || src.is_multicast() || src.octets()[0] >= 240 {
            return false;
        }
        if id == IfaceId::LOOPBACK {
            return true;
        }
        let subnet_broadcast = self.iface(id).ipv4.is_some_and(|c| c.prefix_len < 31 && src == c.broadcast());
        !src.is_loopback() && !subnet_broadcast
    }

    pub(crate) fn is_own_address(&self, ip: Ipv4Addr) -> bool {
        self.ifaces.iter().any(|i| i.ipv4.is_some_and(|c| c.address == ip))
    }

    /// The interface and next hop for `dst`: of the interfaces that are up,
    /// the highest in priority whose subnet holds it, else the highest with a
    /// gateway.
    pub(crate) fn route_v4(&self, dst: Ipv4Addr) -> Option<(IfaceId, Ipv4Addr)> {
        if dst.is_loopback() || self.is_own_address(dst) {
            return Some((IfaceId::LOOPBACK, dst));
        }
        self.best_route(|c| (dst.is_broadcast() || c.contains(dst)).then_some(dst))
            .or_else(|| self.best_route(|c| c.gateway))
    }

    fn best_route(&self, hop: impl Fn(&Ipv4Config) -> Option<Ipv4Addr>) -> Option<(IfaceId, Ipv4Addr)> {
        let mut best: Option<(u8, IfaceId, Ipv4Addr)> = None;
        for (n, iface) in self.ifaces.iter().enumerate().skip(1) {
            if !iface.up {
                continue;
            }
            if let Some(next_hop) = iface.ipv4.as_ref().and_then(&hop)
                && best.is_none_or(|(priority, ..)| iface.priority > priority)
            {
                best = Some((iface.priority, IfaceId(n as u16), next_hop));
            }
        }
        best.map(|(_, id, next_hop)| (id, next_hop))
    }

    /// Out of `via`, or else of the interface that has `src`, so that a
    /// connection keeps to the interface of its address, or else by `route_v4`.
    pub(crate) fn route_from(&self, via: Option<IfaceId>, src: Option<Ipv4Addr>, dst: Ipv4Addr) -> Option<(IfaceId, Ipv4Addr)> {
        if let Some(id) = via {
            return self.next_hop_on(id, dst).map(|next_hop| (id, next_hop));
        }
        if dst.is_loopback() || self.is_own_address(dst) {
            return Some((IfaceId::LOOPBACK, dst));
        }
        let owner = src.filter(|src| !src.is_unspecified()).and_then(|src| {
            (1..self.ifaces.len()).find(|&n| self.ifaces[n].up && self.ifaces[n].ipv4.is_some_and(|c| c.address == src))
        });
        match owner {
            Some(n) => {
                let id = IfaceId(n as u16);
                self.next_hop_on(id, dst).map(|next_hop| (id, next_hop))
            }
            None => self.route_v4(dst),
        }
    }

    /// `false` when the frame was dropped.
    pub(crate) fn emit(&mut self, id: IfaceId, frame: &[u8], tx: &mut Tx) -> bool {
        let loopback_full = self.loopback.len() >= LOOPBACK_QUEUE;
        let iface = self.iface_mut(id);
        let sent = if !iface.up {
            false
        } else if id == IfaceId::LOOPBACK {
            !loopback_full
        } else {
            tx(id, frame)
        };
        if !sent {
            iface.stats.tx_dropped += 1;
            return false;
        }
        iface.stats.tx_frames += 1;
        if id == IfaceId::LOOPBACK {
            self.loopback.push_back(frame.to_vec());
        }
        true
    }

    fn iface(&self, id: IfaceId) -> &Iface {
        &self.ifaces[usize::from(id.0)]
    }

    fn iface_mut(&mut self, id: IfaceId) -> &mut Iface {
        &mut self.ifaces[usize::from(id.0)]
    }
}
