/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * An IPv4 network stack over the network interfaces of devkit::device.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod addr;
mod arp;
mod dhcp;
pub mod dns;
mod error;
mod frag;
#[cfg(test)]
mod harness;
mod iface;
mod icmp;
mod link;
mod net;
mod ring;
mod stack;
mod tcp;
mod tcp_socket;
#[cfg(test)]
mod tests;
mod time;
mod udp;
mod udp_socket;
mod watch;
mod wire;

pub use addr::ToSocketAddrs;
pub use error::{Error, Result};
pub use iface::{Interface, add_link, configure, interfaces};
pub use link::{Frame, Link, LinkInfo, LinkRx, Medium, TxError};
pub use net::{Config, Ipv4Mode};
pub use stack::{IfaceId, IfaceStats, Ipv4Config, Stack};
pub use tcp_socket::{Shutdown, TcpBuilder, TcpListener, TcpReadLock, TcpReader, TcpStream, TcpWriter};
pub use time::Instant;
pub use udp_socket::{UdpBuilder, UdpSocket};
