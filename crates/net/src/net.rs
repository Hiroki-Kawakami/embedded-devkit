/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::future::{Future, pending, poll_fn};
use core::pin::{Pin, pin};
use core::sync::atomic::{AtomicBool, Ordering};
use core::task::{Poll, Waker};
use core::time::Duration;

use devkit::device::netif::Netif;
use devkit::device::{Change, DeviceId, Watch};
use devkit::executor::{self, JoinHandle, LocalSpawner, Spawner};
use devkit::heap::Caps;
use devkit::sync::{LazyLock, Mutex, MutexGuard, OnceLock, Receiver, Sender, Signal};
use devkit::thread::Builder;

use crate::dhcp::{self, Control, Remembered, Stop};
use crate::dns;
use crate::link::{self, DeviceLink, Events, Frame, Link, LinkRx, RxSink};
use crate::stack::{IfaceId, IfaceStats, Ipv4Config, SocketId, Stack, Tx};
use crate::time::Instant;
use crate::{Error, Result};

const RX_QUEUE: usize = 64;
const TX_RETRY: Duration = Duration::from_millis(1);

#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// Receive buffer of a UDP socket that sets none of its own.
    pub udp_rx_buffer: usize,
    pub tcp_rx_buffer: usize,
    pub tcp_tx_buffer: usize,
    /// Where socket buffers are allocated unless a socket says otherwise.
    pub caps: Caps,
    /// Sent to DHCP servers.
    pub hostname: Option<&'static str>,
}

impl Default for Config {
    fn default() -> Self {
        Self { udp_rx_buffer: 4096, tcp_rx_buffer: 16384, tcp_tx_buffer: 16384, caps: Caps::DEFAULT, hostname: None }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ipv4Mode {
    Off,
    Static(Ipv4Config),
    /// Leased while the interface is enabled and its link is up.
    Dhcp,
}

/// What the stack keeps of an interface besides its protocol state.
pub(crate) struct Slot {
    pub link: Arc<dyn Link>,
    pub device: Option<DeviceId>,
    events: Arc<Events>,
    pub mode: Ipv4Mode,
    /// Asked for by the application.
    pub enabled: bool,
    /// The link is open: from `enable` until the stack closed it.
    open: bool,
    removed: bool,
    pub remembered: Option<Remembered>,
}

pub(crate) struct Inner {
    pub stack: Stack,
    pub slots: Vec<Option<Slot>>,
    pub dns: dns::State,
    waiters: Vec<(SocketId, Waker)>,
    kick: &'static Signal<()>,
    /// When the stack's task wakes next by itself; `None` only on events.
    runner_deadline: Option<Instant>,
    link_waiting: &'static AtomicBool,
}

impl Inner {
    /// For calls from applications: wakes the stack's task only when they
    /// brought a timer forward.
    pub fn with_tx<R>(&mut self, f: impl FnOnce(&mut Stack, &mut Tx) -> R) -> R {
        let result = self.drive(f);
        if let Some(due) = self.stack.next_deadline()
            && self.runner_deadline.is_none_or(|planned| due < planned)
        {
            self.runner_deadline = Some(due);
            self.kick.signal(());
        }
        result
    }

    fn drive<R>(&mut self, f: impl FnOnce(&mut Stack, &mut Tx) -> R) -> R {
        let slots = &self.slots;
        let result = f(&mut self.stack, &mut |id, frame| {
            slots.get(id.index()).and_then(Option::as_ref).is_some_and(|s| s.open && s.link.transmit(frame).is_ok())
        });
        self.wake();
        self.note_link_waiting();
        result
    }

    fn note_link_waiting(&self) {
        self.link_waiting.store(self.stack.tcp_link_waiting(), Ordering::Release);
    }

    /// `Removed` for an interface that was.
    pub fn slot(&self, id: IfaceId) -> Result<&Slot> {
        self.slots.get(id.index()).and_then(Option::as_ref).filter(|s| !s.removed).ok_or(Error::Removed)
    }

    pub fn slot_mut(&mut self, id: IfaceId) -> Result<&mut Slot> {
        self.slots.get_mut(id.index()).and_then(Option::as_mut).filter(|s| !s.removed).ok_or(Error::Removed)
    }

    pub fn stats(&self, id: IfaceId) -> IfaceStats {
        let mut stats = self.stack.stats(id);
        if let Ok(slot) = self.slot(id) {
            stats.rx_overflow = slot.events.overflow.load(Ordering::Relaxed);
        }
        stats
    }

    pub fn wake(&mut self) {
        for socket in self.stack.woken.drain(..) {
            self.waiters.retain(|(s, w)| {
                if *s == socket {
                    w.wake_by_ref();
                }
                *s != socket
            });
        }
    }

    /// Wakes those waiting on the interface.
    pub fn changed(&mut self, id: IfaceId) {
        self.stack.woken.push(SocketId::Iface(id));
        self.wake();
    }

    /// Wakes the caller on the next event of `socket`.
    pub fn register(&mut self, socket: SocketId, waker: &Waker) {
        if !self.waiters.iter().any(|(s, w)| *s == socket && w.will_wake(waker)) {
            self.waiters.push((socket, waker.clone()));
        }
    }

    pub fn forget(&mut self, socket: SocketId) {
        self.waiters.retain(|(s, _)| *s != socket);
    }
}

/// A stack with its links, shared by the tasks that use it.
pub(crate) struct Net {
    config: OnceLock<Config>,
    started: AtomicBool,
    spawner: OnceLock<Spawner>,
    inner: Mutex<Inner>,
    kick: &'static Signal<()>,
    rx: Sender<(IfaceId, Frame)>,
    rx_queue: Mutex<Option<Receiver<(IfaceId, Frame)>>>,
    tx_wanted: AtomicBool,
    tx_waiters: Mutex<Vec<Waker>>,
    link_waiting: &'static AtomicBool,
    link_ready: AtomicBool,
    devices: OnceLock<Watch>,
}

static GLOBAL: LazyLock<Net> = LazyLock::new(Net::new);

/// The stack, started or not. The first call starts following the network
/// interfaces of `devkit::device`.
pub(crate) fn registry() -> &'static Net {
    let net = &*GLOBAL;
    net.devices.get_or_init(|| Netif::watch(move |change| net.device_changed(change)));
    net
}

pub(crate) fn global() -> Result<&'static Net> {
    let net = registry();
    if net.started.load(Ordering::Acquire) { Ok(net) } else { Err(Error::NotStarted) }
}

pub(crate) fn now() -> Instant {
    Instant::from_micros(devkit::time::Instant::now().since_boot().as_micros() as u64)
}

/// Calls `f` under the lock until it returns `Some`, sleeping in between
/// until an event on `socket`.
pub(crate) async fn wait_for<T>(net: &Net, socket: SocketId, mut f: impl FnMut(&mut Inner, Instant) -> Option<T>) -> T {
    let waker = current_waker().await;
    loop {
        let mut inner = net.lock_async().await;
        if let Some(value) = f(&mut inner, now()) {
            return value;
        }
        inner.register(socket, &waker);
        drop(inner);
        woken().await;
    }
}

/// Calls `f` until it returns anything but `WouldBlock`, waiting in between
/// for a link to have room.
pub(crate) async fn retry_while_busy<T>(net: &Net, mut f: impl FnMut() -> Result<T>) -> Result<T> {
    loop {
        match f() {
            Err(Error::WouldBlock) => {}
            other => return other,
        }
        let waker = current_waker().await;
        {
            let mut waiters = net.tx_waiters.lock();
            if !waiters.iter().any(|w| w.will_wake(&waker)) {
                waiters.push(waker);
            }
            net.tx_wanted.store(true, Ordering::Release);
        }
        match f() {
            Err(Error::WouldBlock) => {}
            other => return other,
        }
        let notified = woken();
        let timer = executor::sleep(TX_RETRY);
        first(notified, timer).await;
    }
}

pub(crate) enum Either<A, B> {
    Left(A),
    Right(B),
}

/// The output of whichever of `a` and `b` is ready first, `a` if both are.
pub(crate) async fn first<A: Future, B: Future>(a: A, b: B) -> Either<A::Output, B::Output> {
    let (mut a, mut b) = (pin!(a), pin!(b));
    poll_fn(|cx| {
        if let Poll::Ready(value) = a.as_mut().poll(cx) {
            return Poll::Ready(Either::Left(value));
        }
        if let Poll::Ready(value) = b.as_mut().poll(cx) {
            return Poll::Ready(Either::Right(value));
        }
        Poll::Pending
    })
    .await
}

/// `make`'s future on the heap. Out of line, so the future is built in this
/// frame, gone before the caller polls, instead of in the caller's.
#[inline(never)]
pub(crate) fn boxed<F: Future>(make: impl FnOnce() -> F) -> Pin<Box<F>> {
    Box::pin(make())
}

/// Resolves on the first poll after it was woken, or spuriously.
async fn woken() {
    let mut first = true;
    poll_fn(|_| {
        if first {
            first = false;
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    })
    .await
}

async fn current_waker() -> Waker {
    poll_fn(|cx| Poll::Ready(cx.waker().clone())).await
}

struct Sink {
    net: &'static Net,
    id: IfaceId,
    events: Arc<Events>,
}

impl RxSink for Sink {
    fn deliver(&self, frame: Frame) -> bool {
        if !self.net.started.load(Ordering::Acquire) {
            return false;
        }
        let queued = self.net.rx.try_send((self.id, frame)).is_ok();
        if !queued {
            self.events.overflow.fetch_add(1, Ordering::Relaxed);
        }
        queued
    }

    fn tx_ready(&self) {
        if self.net.link_waiting.load(Ordering::Acquire) && !self.net.link_ready.swap(true, Ordering::AcqRel) {
            self.net.kick.signal(());
        }
        if !self.net.tx_wanted.swap(false, Ordering::AcqRel) {
            return;
        }
        let waiters = core::mem::take(&mut *self.net.tx_waiters.lock());
        for waker in waiters {
            waker.wake();
        }
    }

    fn events(&self) -> &Events {
        &self.events
    }

    fn kick(&self) {
        self.net.kick.signal(());
    }
}

/// A DHCP client of an interface, on the stack's task.
struct Client {
    task: JoinHandle<()>,
    control: Arc<Control>,
    stopping: bool,
}

impl Net {
    pub fn new() -> Self {
        let kick: &'static Signal<()> = Box::leak(Box::new(Signal::new()));
        let (rx, rx_queue) = devkit::sync::channel(RX_QUEUE);
        let link_waiting: &'static AtomicBool = Box::leak(Box::new(AtomicBool::new(false)));
        let inner = Inner {
            stack: Stack::new(),
            slots: alloc::vec![None],
            dns: dns::State::default(),
            waiters: Vec::new(),
            kick,
            runner_deadline: None,
            link_waiting,
        };
        Self {
            config: OnceLock::new(),
            started: AtomicBool::new(false),
            spawner: OnceLock::new(),
            inner: Mutex::new(inner),
            kick,
            rx,
            rx_queue: Mutex::new(Some(rx_queue)),
            tx_wanted: AtomicBool::new(false),
            tx_waiters: Mutex::new(Vec::new()),
            link_waiting,
            link_ready: AtomicBool::new(false),
            devices: OnceLock::new(),
        }
    }

    /// A stack that sockets can use without `start`, driven by the caller.
    #[cfg(test)]
    pub fn with_config(config: Config) -> Self {
        crate::harness::heap();
        let net = Self::new();
        let _ = net.config.set(config);
        net
    }

    #[cfg(test)]
    pub fn set_spawner(&self, spawner: Spawner) {
        let _ = self.spawner.set(spawner);
    }

    pub fn config(&self) -> Config {
        self.config.get().copied().unwrap_or_default()
    }

    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock()
    }

    pub async fn lock_async(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock_async().await
    }

    pub fn kick(&self) {
        self.kick.signal(());
    }

    fn device_changed(&'static self, change: Change<devkit::device::netif::NetifClass>) {
        match change {
            Change::Added(netif) => {
                let device = netif.id();
                self.add_link(Arc::new(DeviceLink::new(netif)), Some(device));
            }
            Change::Removed(netif) => {
                let inner = self.lock();
                let slot = inner.slots.iter().flatten().find(|s| s.device == Some(netif.id()));
                if let Some(slot) = slot {
                    slot.events.flags.fetch_or(link::REMOVED, Ordering::AcqRel);
                }
                drop(inner);
                self.kick();
            }
        }
    }

    /// The interface starts disabled, in `Ipv4Mode::Dhcp`.
    pub fn add_link(&'static self, link: Arc<dyn Link>, device: Option<DeviceId>) -> IfaceId {
        let mut inner = self.lock();
        let id = inner.stack.add_interface(link.info());
        let index = id.index();
        if inner.slots.len() <= index {
            inner.slots.resize_with(index + 1, || None);
        }
        inner.slots[index] = Some(Slot {
            link,
            device,
            events: Arc::new(Events::new()),
            mode: Ipv4Mode::Dhcp,
            enabled: false,
            open: false,
            removed: false,
            remembered: None,
        });
        id
    }

    /// Opens the link under the lock, which a `Link` therefore must not take
    /// through the stack's calls.
    pub fn enable(&'static self, id: IfaceId) -> Result<()> {
        let mut inner = self.lock();
        let slot = inner.slot_mut(id)?;
        if !slot.open {
            let sink = Sink { net: self, id, events: slot.events.clone() };
            slot.link.open(LinkRx::new(Arc::new(sink)))?;
            slot.open = true;
        }
        slot.enabled = true;
        drop(inner);
        self.kick();
        Ok(())
    }

    /// Returns once the stack closed the link, after releasing a lease.
    pub async fn disable(&'static self, id: IfaceId) -> Result<()> {
        self.lock().slot_mut(id)?.enabled = false;
        self.kick();
        wait_for(self, SocketId::Iface(id), |inner, _| match inner.slot(id) {
            Ok(slot) if slot.open => None,
            Ok(_) => Some(Ok(())),
            Err(error) => Some(Err(error)),
        })
        .await
    }

    pub fn receive(&self, id: IfaceId, frame: &[u8], now: Instant) {
        self.lock().drive(|stack, tx| stack.receive(id, frame, now, tx));
    }

    /// Also records when the stack's task will look again.
    pub fn poll(&self, now: Instant) -> Option<Instant> {
        let mut inner = self.lock();
        let next = inner.drive(|stack, tx| stack.poll(now, tx));
        inner.runner_deadline = next;
        next
    }

    pub fn start(&'static self, config: Config) -> Result<()> {
        self.config.set(config).map_err(|_| Error::AlreadyStarted)?;
        let spawner = Builder::new()
            .name("net")
            .stack_size(devkit_config::net::STACK_SIZE as usize)
            .spawn_local_executor(move |local| {
                local.spawn_local(run(self));
            })
            .map_err(|_| Error::NoMemory)?;
        let _ = self.spawner.set(spawner);
        self.started.store(true, Ordering::Release);
        Ok(())
    }

    /// The stack's own executor; `None` until started.
    pub fn spawner(&self) -> Option<&Spawner> {
        self.spawner.get()
    }

    /// Takes in what the links reported.
    fn link_events(&self, clients: &[Option<Client>]) {
        let mut inner = self.lock();
        for index in 1..inner.slots.len() {
            let id = IfaceId::from_index(index);
            let Some(slot) = inner.slots[index].as_mut() else { continue };
            let flags = slot.events.flags.swap(0, Ordering::AcqRel);
            if flags == 0 {
                continue;
            }
            if flags & link::REMOVED != 0 {
                slot.removed = true;
                slot.enabled = false;
            }
            let up = slot.open && !slot.removed && slot.events.up.load(Ordering::Acquire);
            let info = slot.link.info();
            if inner.stack.is_link_up(id) != up {
                if up {
                    inner.stack.set_link_info(id, info);
                } else {
                    let gateway = inner.stack.ipv4(id).and_then(|c| c.gateway);
                    let mac = gateway.and_then(|g| inner.stack.arp_lookup(id, g));
                    if let Some(Some(slot)) = inner.slots.get_mut(index)
                        && let Some(remembered) = slot.remembered.as_mut()
                        && mac.is_some()
                    {
                        remembered.gateway_mac = mac;
                    }
                }
                inner.stack.set_link_up(id, up);
                inner.changed(id);
            }
            if flags & link::RECONNECTED != 0
                && up
                && let Some(Some(client)) = clients.get(index)
            {
                client.control.recheck.signal(());
            }
        }
    }

    /// Runs a DHCP client on each interface that wants one, stops the others,
    /// and closes the links of interfaces that were disabled or removed once
    /// their clients are done.
    fn supervise(&'static self, spawner: &LocalSpawner, clients: &mut Vec<Option<Client>>) {
        let mut inner = self.lock();
        if clients.len() < inner.slots.len() {
            clients.resize_with(inner.slots.len(), || None);
        }
        for index in 1..inner.slots.len() {
            let Some(slot) = inner.slots[index].as_ref() else { continue };
            let id = IfaceId::from_index(index);
            let dhcp = slot.mode == Ipv4Mode::Dhcp;
            let up = inner.stack.is_link_up(id);
            let wanted = slot.open && slot.enabled && !slot.removed && dhcp && up;
            let release = up && !slot.removed && (!slot.enabled || !dhcp);
            let client = &mut clients[index];
            if client.as_ref().is_some_and(|c| c.stopping && c.task.is_finished()) {
                *client = None;
                if dhcp {
                    inner.stack.set_ipv4(id, None);
                    inner.stack.set_dns_servers(id, &[]);
                }
                inner.changed(id);
            }
            match client {
                None if wanted => {
                    let control = Arc::new(Control::new());
                    let task = spawner.spawn_local(dhcp::run(self, id, control.clone()));
                    *client = Some(Client { task, control, stopping: false });
                }
                Some(running) if !wanted && !running.stopping => {
                    running.control.stop.signal(if release { Stop::Release } else { Stop::Quiet });
                    running.stopping = true;
                }
                _ => {}
            }
            let slot = inner.slots[index].as_mut().unwrap();
            if clients[index].is_none() && slot.open && (!slot.enabled || slot.removed) {
                slot.link.close();
                slot.open = false;
                inner.stack.set_link_up(id, false);
                inner.changed(id);
            }
            let slot = inner.slots[index].as_ref().unwrap();
            if slot.removed && !slot.open && clients[index].is_none() {
                inner.stack.remove_interface(id);
                inner.slots[index] = None;
                inner.changed(id);
            }
        }
    }
}

/// The stack's task: frames from the links, timers, and DHCP.
async fn run(net: &'static Net) {
    let rx = net.rx_queue.lock().take().unwrap();
    let spawner = executor::local_spawner().await;
    let mut clients = Vec::new();
    loop {
        net.link_events(&clients);
        net.supervise(&spawner, &mut clients);
        while let Some((id, frame)) = rx.try_recv() {
            net.receive(id, &frame, now());
        }
        if net.link_ready.swap(false, Ordering::AcqRel) {
            net.lock().drive(|stack, tx| stack.tcp_link_ready(now(), tx));
        }
        let next = net.poll(now());
        let wait = next.map(|at| at.saturating_duration_since(now()));
        if wait == Some(Duration::ZERO) {
            continue;
        }
        if let Some((id, frame)) = next_event(&rx, net.kick, wait).await {
            net.receive(id, &frame, now());
        }
    }
}

/// A frame, or `None` once kicked or after `wait`.
async fn next_event<T: Send>(rx: &Receiver<T>, kick: &Signal<()>, wait: Option<Duration>) -> Option<T> {
    let timer = async {
        match wait {
            Some(d) => executor::sleep(d).await,
            None => pending().await,
        }
    };
    match first(rx.recv_async(), first(kick.wait_async(), timer)).await {
        Either::Left(frame) => frame,
        Either::Right(_) => None,
    }
}
