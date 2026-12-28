/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::net::Ipv4Addr;
use core::time::Duration;

use devkit::device::DeviceId;
use devkit::device::netif::Netif;

use crate::link::{Link, LinkInfo};
use crate::net::{self, Config, Ipv4Mode, wait_for};
use crate::stack::{IfaceId, IfaceStats, Ipv4Config, SocketId};
use crate::tcp_socket::{blocking, blocking_timeout};
use crate::{Error, Result};

/// At any time, for the sockets and DHCP clients that start after it.
pub fn configure(config: Config) {
    net::registry().configure(config);
}

/// Adds an interface that is not a device. It starts disabled, in
/// `Ipv4Mode::Dhcp`.
pub fn add_link(link: Arc<dyn Link>) -> Interface {
    Interface { id: net::registry().add_link(link, None) }
}

/// Those of the network interfaces of `devkit::device`, which come and go
/// with them, and those added with `add_link`, in the order they came.
pub fn interfaces() -> Vec<Interface> {
    net::registry().lock().stack.iface_ids().map(|id| Interface { id }).collect()
}

/// A network interface of the stack. Those of devices start disabled, in
/// `Ipv4Mode::Dhcp`, and of priority 0. Calls on one that was removed return
/// `Removed`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Interface {
    id: IfaceId,
}

impl Interface {
    /// That of `netif`.
    pub fn of(netif: &Netif) -> Option<Self> {
        let inner = net::registry().lock();
        inner.stack.iface_ids().find(|id| inner.slot(*id).is_ok_and(|s| s.device == Some(netif.id()))).map(|id| Self { id })
    }

    pub(crate) fn iface(&self) -> IfaceId {
        self.id
    }

    pub fn id(&self) -> IfaceId {
        self.id
    }

    /// The device it is, if it is one.
    pub fn device_id(&self) -> Result<Option<DeviceId>> {
        Ok(net::registry().lock().slot(self.id)?.device)
    }

    pub fn link_info(&self) -> Result<LinkInfo> {
        let inner = net::registry().lock();
        inner.slot(self.id)?;
        Ok(inner.stack.link_info(self.id))
    }

    /// Enabled, with its link up.
    pub fn is_up(&self) -> bool {
        net::registry().lock().stack.is_link_up(self.id)
    }

    pub fn is_enabled(&self) -> bool {
        net::registry().lock().slot(self.id).is_ok_and(|s| s.enabled)
    }

    /// Opens the network interface, which no one else can then: `InUse`
    /// while something else has it.
    pub fn enable(&self) -> Result<()> {
        net::global()?.enable(self.id)
    }

    /// Returns once the interface is closed, after a DHCP lease, if any, was
    /// released.
    pub fn disable(&self) -> Result<()> {
        blocking(net::boxed(|| self.disable_async()))
    }

    pub fn disable_timeout(&self, timeout: Duration) -> Result<()> {
        blocking_timeout(timeout, net::boxed(|| self.disable_async()))
    }

    pub async fn disable_async(&self) -> Result<()> {
        net::registry().disable(self.id).await
    }

    pub fn stats(&self) -> IfaceStats {
        net::registry().lock().stats(self.id)
    }

    /// `Static` and `Off` apply at once; `Dhcp` leases while the interface is
    /// enabled and its link is up.
    pub fn set_ipv4(&self, mode: Ipv4Mode) -> Result<()> {
        let net = net::registry();
        let mut inner = net.lock();
        inner.slot_mut(self.id)?.mode = mode;
        match mode {
            Ipv4Mode::Static(config) => inner.stack.set_ipv4(self.id, Some(config)),
            Ipv4Mode::Off => inner.stack.set_ipv4(self.id, None),
            Ipv4Mode::Dhcp => {}
        }
        if mode != Ipv4Mode::Dhcp {
            inner.stack.set_dns_servers(self.id, &[]);
        }
        inner.wake();
        drop(inner);
        net.kick();
        Ok(())
    }

    pub fn ipv4_mode(&self) -> Result<Ipv4Mode> {
        Ok(net::registry().lock().slot(self.id)?.mode)
    }

    pub fn ipv4(&self) -> Option<Ipv4Config> {
        net::registry().lock().stack.ipv4(self.id)
    }

    pub fn dns_servers(&self) -> Vec<Ipv4Addr> {
        net::registry().lock().stack.dns_servers(self.id).to_vec()
    }

    /// Only in `Static` mode; `set_ipv4` clears them.
    pub fn set_dns_servers(&self, servers: &[Ipv4Addr]) -> Result<()> {
        let mut inner = net::registry().lock();
        if !matches!(inner.slot(self.id)?.mode, Ipv4Mode::Static(_)) {
            return Err(Error::Unsupported);
        }
        inner.stack.set_dns_servers(self.id, servers);
        Ok(())
    }

    /// Of the interfaces that are up, routes go through those of the highest
    /// priority first, and their name servers are asked first.
    pub fn set_priority(&self, priority: u8) -> Result<()> {
        let mut inner = net::registry().lock();
        inner.slot(self.id)?;
        inner.stack.set_priority(self.id, priority);
        Ok(())
    }

    pub fn priority(&self) -> u8 {
        net::registry().lock().stack.priority(self.id)
    }

    /// Returns once it has an address.
    pub fn wait_ipv4(&self) -> Result<Ipv4Config> {
        blocking(net::boxed(|| self.wait_ipv4_async()))
    }

    pub fn wait_ipv4_timeout(&self, timeout: Duration) -> Result<Ipv4Config> {
        blocking_timeout(timeout, net::boxed(|| self.wait_ipv4_async()))
    }

    pub async fn wait_ipv4_async(&self) -> Result<Ipv4Config> {
        wait_for(net::registry(), SocketId::Iface(self.id), |inner, _| match inner.slot(self.id) {
            Ok(_) => inner.stack.ipv4(self.id).map(Ok),
            Err(error) => Some(Err(error)),
        })
        .await
    }
}
