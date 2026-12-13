/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The thread that owns the bus: it brings the chip up, sends ioctls and
 * frames as the chip gives credit, and reads what the chip signals.
 */

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::future::{Future, poll_fn};
use core::pin::pin;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use core::task::Poll;

use devkit::device::netif::{Frame, Frames, TransmitError};
use devkit::device::wireless::wifi::{DisconnectReason, Events};
use devkit::executor::{block_on, sleep, sleep_until, timeout};
use devkit::hal::gpio::{OutputPin, SyncOutputPin, Trigger, WaitPin};
use devkit::hal::{Error, Result, spi};
use devkit::sync::{Mutex, Receiver, Sender, Signal, Spinlock, channel};
use devkit::thread;
use devkit::time::{Duration, Instant};
use devkit::{error, info, warn};

use crate::Firmware;
use crate::bus::{FUNC_BUS, Gspi, REG_BUS_INTERRUPT};
use crate::chip::{self, IRQ_COMMAND_ERROR, IRQ_DATA_ERROR, IRQ_DATA_UNAVAILABLE, IRQ_F1_OVERFLOW};
use crate::wire::{self, Bss};

const PRIORITY: u32 = 20;
const STACK_SIZE: usize = 8192;
const TX_QUEUE: usize = 8;
const PACKET_MAX: usize = 2048;
const IOCTL_TIMEOUT: Duration = Duration::from_secs(5);
/// For a runner that does not answer at all.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
const IRQ_POLL: Duration = Duration::from_millis(1);
const CLM_CHUNK: usize = 1024;
const COUNTRY_SETTLE: Duration = Duration::from_millis(100);

const DOWNLOAD_BEGIN: u16 = 0x0002;
const DOWNLOAD_END: u16 = 0x0004;
const DOWNLOAD_HANDLER_VER: u16 = 0x1000;
const DOWNLOAD_CLM: u16 = 2;
const PSK_SUP_INTERMEDIATE: u32 = 4;
const PSK_SUP_REASON_IGNORED: u32 = 14;
const REASON_HANDSHAKE_TIMEOUT: u32 = 15;

struct Request {
    id: u32,
    set: bool,
    cmd: u32,
    data: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Connecting,
    Connected,
}

pub struct Link {
    pub phase: Phase,
    pub secure: bool,
    pub channel: u8,
    joined: bool,
    keyed: bool,
    bssid: [u8; 6],
}

impl Link {
    pub fn connecting(&mut self, secure: bool, channel: u8) {
        *self = Link { phase: Phase::Connecting, secure, channel, joined: false, keyed: false, bssid: [0; 6] };
    }
}

/// What the handles and the runner share.
pub struct Shared {
    kick: Signal<()>,
    request: Spinlock<Option<Request>>,
    response: Signal<(u32, Result<Vec<u8>>)>,
    next_id: AtomicU32,
    one_at_a_time: Mutex<()>,
    tx: Sender<Box<[u8]>>,
    tx_queue: Receiver<Box<[u8]>>,
    tx_waiting: AtomicBool,
    pub link: Spinlock<Link>,
    pub mac: Spinlock<Option<[u8; 6]>>,
    pub events: devkit::sync::OnceLock<Events>,
    pub frames: devkit::sync::OnceLock<Frames>,
    pub scan: Spinlock<Option<Vec<Bss>>>,
    pub scan_done: Signal<()>,
}

impl Shared {
    pub fn new() -> Arc<Self> {
        let (tx, tx_queue) = channel(TX_QUEUE);
        Arc::new(Self {
            kick: Signal::new(),
            request: Spinlock::new(None),
            response: Signal::new(),
            next_id: AtomicU32::new(0),
            one_at_a_time: Mutex::new(()),
            tx,
            tx_queue,
            tx_waiting: AtomicBool::new(false),
            link: Spinlock::new(Link {
                phase: Phase::Idle,
                secure: false,
                channel: 0,
                joined: false,
                keyed: false,
                bssid: [0; 6],
            }),
            mac: Spinlock::new(None),
            events: devkit::sync::OnceLock::new(),
            frames: devkit::sync::OnceLock::new(),
            scan: Spinlock::new(None),
            scan_done: Signal::new(),
        })
    }

    /// Waits while the chip comes up. What the firmware returns, or `Bus` if
    /// it refused.
    pub async fn ioctl(&self, set: bool, cmd: u32, data: &[u8]) -> Result<Vec<u8>> {
        let _one = self.one_at_a_time.lock_async().await;
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        self.request.with(|request| *request = Some(Request { id, set, cmd, data: data.to_vec() }));
        self.kick.signal(());
        let answer = async {
            loop {
                let (answered, result) = self.response.wait_async().await;
                if answered == id {
                    return result;
                }
            }
        };
        timeout(ANSWER_TIMEOUT, answer).await.map_err(|_| Error::Timeout)?
    }

    pub async fn set_u32(&self, cmd: u32, value: u32) -> Result<()> {
        self.ioctl(true, cmd, &value.to_le_bytes()).await.map(drop)
    }

    pub async fn set_var(&self, name: &str, value: &[u8]) -> Result<()> {
        self.ioctl(true, wire::IOCTL_SET_VAR, &var(name, value, 0)).await.map(drop)
    }

    pub async fn get_var(&self, name: &str, len: usize) -> Result<Vec<u8>> {
        self.ioctl(false, wire::IOCTL_GET_VAR, &var(name, &[], len)).await
    }

    pub fn transmit(&self, frame: &[u8]) -> core::result::Result<(), TransmitError> {
        if self.tx.try_send(Box::from(frame)).is_err() {
            self.tx_waiting.store(true, Ordering::Release);
            return Err(TransmitError::Busy);
        }
        self.kick.signal(());
        Ok(())
    }

    pub fn set_up(&self, up: bool) {
        if let Some(frames) = self.frames.get() {
            frames.set_up(up);
        }
    }
}

/// The name of a variable, its terminator, and `value`, or room for `len`
/// bytes of the answer.
fn var(name: &str, value: &[u8], len: usize) -> Vec<u8> {
    let mut data = Vec::with_capacity((name.len() + 1 + value.len()).max(len));
    data.extend_from_slice(name.as_bytes());
    data.push(0);
    data.extend_from_slice(value);
    if data.len() < len {
        data.resize(len, 0);
    }
    data
}

/// Starts the thread, which brings the chip up at once.
pub fn spawn<B, S, P, I>(shared: Arc<Shared>, bus: Gspi<B, S>, power: P, irq: I, firmware: Firmware) -> Result<()>
where
    B: spi::Bus,
    S: SyncOutputPin,
    P: OutputPin,
    I: WaitPin,
{
    thread::Builder::new()
        .name("cyw43")
        .priority(PRIORITY)
        .stack_size(STACK_SIZE)
        .spawn(move || {
            let mut runner = Runner {
                bus,
                irq,
                shared,
                sequence: 0,
                credit: 1,
                ioctl_id: 0,
                pending: None,
                answer: None,
                irq_failed: false,
                tx: vec![0; PACKET_MAX + 4],
                rx: vec![0; PACKET_MAX],
            };
            block_on(runner.run(power, firmware))
        })
        .map(|_| ())
        .map_err(|_| {
            error!("cyw43: no memory for the thread");
            Error::Unsupported
        })
}

struct Runner<B, S, I> {
    bus: Gspi<B, S>,
    irq: I,
    shared: Arc<Shared>,
    sequence: u8,
    credit: u8,
    ioctl_id: u16,
    pending: Option<u16>,
    answer: Option<Result<Vec<u8>>>,
    irq_failed: bool,
    tx: Vec<u8>,
    rx: Vec<u8>,
}

/// Either future, whichever is ready first.
async fn either(a: impl Future, b: impl Future) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    poll_fn(|cx| {
        if a.as_mut().poll(cx).is_ready() || b.as_mut().poll(cx).is_ready() { Poll::Ready(()) } else { Poll::Pending }
    })
    .await
}

impl<B: spi::Bus, S: SyncOutputPin, I: WaitPin> Runner<B, S, I> {
    async fn run<P: OutputPin>(&mut self, mut power: P, firmware: Firmware) {
        let mut up = chip::bring_up(&mut self.bus, &mut power, &firmware).await;
        if up.is_ok() {
            up = self.configure(&firmware).await;
        }
        match up {
            Ok(()) => self.serve().await,
            Err(error) => {
                error!("cyw43: the chip did not come up: {error:?}");
                self.refuse(error).await
            }
        }
    }

    async fn refuse(&mut self, error: Error) -> ! {
        loop {
            self.shared.kick.wait_async().await;
            if let Some(request) = self.shared.request.with(|r| r.take()) {
                self.shared.response.signal((request.id, Err(error)));
            }
            while self.shared.tx_queue.try_recv().is_some() {}
        }
    }

    async fn configure(&mut self, firmware: &Firmware) -> Result<()> {
        let mut offset = 0;
        for chunk in firmware.clm.chunks(CLM_CHUNK) {
            let mut flag = DOWNLOAD_HANDLER_VER;
            if offset == 0 {
                flag |= DOWNLOAD_BEGIN;
            }
            offset += chunk.len();
            if offset == firmware.clm.len() {
                flag |= DOWNLOAD_END;
            }
            let mut header = [0; 12];
            header[0..2].copy_from_slice(&flag.to_le_bytes());
            header[2..4].copy_from_slice(&DOWNLOAD_CLM.to_le_bytes());
            header[4..8].copy_from_slice(&(chunk.len() as u32).to_le_bytes());
            let mut value = Vec::from(header);
            value.extend_from_slice(chunk);
            self.set_var("clmload", &value).await?;
        }
        let status = self.get_var("clmload_status", 4).await?;
        if status.get(..4) != Some(&[0, 0, 0, 0]) {
            error!("cyw43: the CLM did not load: {status:02x?}");
            return Err(Error::Bus);
        }
        self.set_var("bus:txglom", &0u32.to_le_bytes()).await?;
        self.set_var("apsta", &1u32.to_le_bytes()).await?;
        let mac = self.get_var("cur_etheraddr", 6).await?;
        let mac: [u8; 6] = mac.get(..6).and_then(|m| m.try_into().ok()).ok_or(Error::Bus)?;
        self.shared.mac.with(|slot| *slot = Some(mac));

        let mut country = [0; 12];
        country[0..2].copy_from_slice(b"XX");
        country[4..8].copy_from_slice(&(-1i32).to_le_bytes());
        country[8..10].copy_from_slice(b"XX");
        self.set_var("country", &country).await?;
        // The next ioctls fail while the country is being set.
        sleep(COUNTRY_SETTLE).await;
        self.ioctl(true, wire::IOCTL_SET_ANTDIV, &0u32.to_le_bytes()).await?;
        self.set_var("ampdu_ba_wsize", &8u32.to_le_bytes()).await?;
        self.set_var("ampdu_mpdu", &4u32.to_le_bytes()).await?;

        let mut mask = [0; 4 + 24];
        for event in wire::EVENTS {
            mask[4 + event as usize / 8] |= 1 << (event % 8);
        }
        self.set_var("bsscfg:event_msgs", &mask).await?;

        let version = self.get_var("ver", 128).await?;
        let version = version.split(|&b| b == 0 || b == b'\n').next().unwrap_or_default();
        info!("cyw43: up, MAC {mac:02x?}, {}", String::from_utf8_lossy(version));
        Ok(())
    }

    async fn serve(&mut self) -> ! {
        loop {
            if self.has_credit() {
                if let Some(request) = self.shared.request.with(|r| r.take()) {
                    let result = self.ioctl(request.set, request.cmd, &request.data).await;
                    self.shared.response.signal((request.id, result));
                    continue;
                }
                if let Some(frame) = self.shared.tx_queue.try_recv() {
                    if let Err(error) = self.send_frame(&frame).await {
                        warn!("cyw43: a frame was not sent: {error:?}");
                    }
                    if self.shared.tx_waiting.swap(false, Ordering::AcqRel)
                        && let Some(frames) = self.shared.frames.get()
                    {
                        frames.transmit_ready();
                    }
                    continue;
                }
            }
            if self.has_credit() {
                let shared = self.shared.clone();
                either(self.wait_irq(), shared.kick.wait_async()).await;
            } else {
                self.wait_irq().await;
            }
            if let Err(error) = self.handle_irq().await {
                warn!("cyw43: reading the chip failed: {error:?}");
            }
        }
    }

    async fn wait_irq(&mut self) {
        if self.irq_failed {
            sleep(IRQ_POLL).await;
        } else if let Err(error) = self.irq.wait(Trigger::High).await {
            error!("cyw43: cannot wait for the interrupt ({error:?}), polling instead");
            self.irq_failed = true;
        }
    }

    fn has_credit(&self) -> bool {
        self.sequence != self.credit && self.credit.wrapping_sub(self.sequence) & 0x80 == 0
    }

    async fn ioctl(&mut self, set: bool, cmd: u32, data: &[u8]) -> Result<Vec<u8>> {
        if wire::CONTROL_HEADERS + data.len() > PACKET_MAX {
            return Err(Error::InvalidArgument);
        }
        let deadline = Instant::now() + IOCTL_TIMEOUT;
        while !self.has_credit() {
            self.wait_until(deadline).await?;
            self.handle_irq().await?;
        }
        self.ioctl_id = self.ioctl_id.wrapping_add(1);
        let len = wire::control(&mut self.tx, self.sequence, self.ioctl_id, set, cmd, data);
        self.sequence = self.sequence.wrapping_add(1);
        self.pending = Some(self.ioctl_id);
        self.answer = None;
        let sent = self.bus.wlan_write(&self.tx[..len]).await;
        if let Err(error) = sent {
            self.pending = None;
            return Err(error);
        }
        loop {
            self.read_packets().await?;
            if let Some(answer) = self.answer.take() {
                return answer;
            }
            if let Err(error) = self.wait_until(deadline).await {
                self.pending = None;
                warn!("cyw43: no answer to ioctl {cmd}");
                return Err(error);
            }
            self.handle_irq().await?;
        }
    }

    async fn wait_until(&mut self, deadline: Instant) -> Result<()> {
        if Instant::now() >= deadline {
            return Err(Error::Timeout);
        }
        either(self.wait_irq(), sleep_until(deadline)).await;
        Ok(())
    }

    async fn set_var(&mut self, name: &str, value: &[u8]) -> Result<()> {
        self.ioctl(true, wire::IOCTL_SET_VAR, &var(name, value, 0)).await.map(drop)
    }

    async fn get_var(&mut self, name: &str, len: usize) -> Result<Vec<u8>> {
        self.ioctl(false, wire::IOCTL_GET_VAR, &var(name, &[], len)).await
    }

    async fn send_frame(&mut self, frame: &[u8]) -> Result<()> {
        if wire::DATA_HEADERS + frame.len() > PACKET_MAX {
            return Err(Error::InvalidArgument);
        }
        let len = wire::data(&mut self.tx, self.sequence, frame);
        self.sequence = self.sequence.wrapping_add(1);
        self.bus.wlan_write(&self.tx[..len]).await?;
        self.read_packets().await
    }

    async fn handle_irq(&mut self) -> Result<()> {
        let irq = self.bus.read16(FUNC_BUS, REG_BUS_INTERRUPT).await?;
        let errors = irq & (IRQ_COMMAND_ERROR | IRQ_DATA_ERROR | IRQ_F1_OVERFLOW);
        if errors != 0 {
            warn!("cyw43: bus errors {errors:#06x}");
        }
        let clear = errors | (irq & IRQ_DATA_UNAVAILABLE);
        if clear != 0 {
            self.bus.write16(FUNC_BUS, REG_BUS_INTERRUPT, clear).await?;
        }
        self.read_packets().await
    }

    /// While the status that came with the last transaction tells of one.
    async fn read_packets(&mut self) -> Result<()> {
        while let Some(len) = self.bus.packet_len() {
            if len == 0 {
                break;
            }
            let mut rx = core::mem::take(&mut self.rx);
            let read = self.bus.wlan_read(&mut rx[..len]).await;
            if read.is_ok() {
                self.receive(&rx[..len]);
            }
            self.rx = rx;
            read?;
        }
        Ok(())
    }

    fn receive(&mut self, packet: &[u8]) {
        let Some(frame) = wire::sdpcm(packet) else { return };
        if frame.channel < 3 {
            let mut credit = frame.credit;
            if credit.wrapping_sub(self.sequence) > 0x40 {
                credit = self.sequence.wrapping_add(2);
            }
            self.credit = credit;
        }
        match frame.channel {
            wire::CHANNEL_CONTROL => {
                let Some(response) = wire::response(frame.payload) else { return };
                if Some(response.id) != self.pending {
                    return;
                }
                self.pending = None;
                self.answer = Some(if response.status == 0 {
                    Ok(response.data.to_vec())
                } else {
                    warn!("cyw43: ioctl failed with {}", response.status as i32);
                    Err(Error::Bus)
                });
            }
            wire::CHANNEL_EVENT => {
                if let Some(event) = wire::bdc(frame.payload).and_then(wire::event) {
                    self.event(&event);
                }
            }
            wire::CHANNEL_DATA => {
                if let (Some(data), Some(frames)) = (wire::bdc(frame.payload), self.shared.frames.get()) {
                    frames.deliver(Frame::from(Box::<[u8]>::from(data)));
                }
            }
            _ => {}
        }
    }

    fn event(&mut self, event: &wire::Event<'_>) {
        if event.kind == wire::EVENT_ESCAN_RESULT {
            if event.status == wire::STATUS_PARTIAL {
                if let Some(bss) = wire::bss(event.data) {
                    self.shared.scan.with(|scan| {
                        if let Some(scan) = scan {
                            match scan.iter_mut().find(|known| known.bssid == bss.bssid) {
                                Some(known) if known.rssi < bss.rssi => *known = bss,
                                Some(_) => {}
                                None => scan.push(bss),
                            }
                        }
                    });
                }
            } else {
                self.shared.scan_done.signal(());
            }
            return;
        }
        let change = self.shared.link.with(|link| link_event(link, event));
        match change {
            Change::None => {}
            Change::Up(bssid, channel) => {
                self.shared.set_up(true);
                if let Some(events) = self.shared.events.get() {
                    events.connected(bssid, channel);
                }
            }
            Change::Down(reason) => {
                self.shared.set_up(false);
                if let Some(events) = self.shared.events.get() {
                    events.disconnected(reason);
                }
            }
        }
    }
}

enum Change {
    None,
    Up([u8; 6], u8),
    Down(DisconnectReason),
}

fn link_event(link: &mut Link, event: &wire::Event<'_>) -> Change {
    let lost = match event.kind {
        wire::EVENT_LINK => event.flags & 1 == 0,
        wire::EVENT_DEAUTH => event.status == wire::STATUS_SUCCESS,
        wire::EVENT_DEAUTH_IND | wire::EVENT_DISASSOC_IND => true,
        _ => false,
    };
    match link.phase {
        Phase::Idle => Change::None,
        Phase::Connected => {
            if !lost {
                return Change::None;
            }
            link.phase = Phase::Idle;
            Change::Down(DisconnectReason::Lost)
        }
        Phase::Connecting => {
            let failed = match event.kind {
                wire::EVENT_SET_SSID if event.status == wire::STATUS_NO_NETWORKS => Some(DisconnectReason::NotFound),
                wire::EVENT_SET_SSID if event.status != wire::STATUS_SUCCESS => {
                    Some(DisconnectReason::Other(event.status as u16))
                }
                wire::EVENT_SET_SSID | wire::EVENT_JOIN if event.status == wire::STATUS_SUCCESS => {
                    link.joined = true;
                    link.bssid = event.addr;
                    None
                }
                wire::EVENT_LINK if event.flags & 1 != 0 => {
                    link.bssid = event.addr;
                    None
                }
                wire::EVENT_AUTH if link.secure && event.status == wire::STATUS_FAIL => {
                    Some(DisconnectReason::AuthFailed)
                }
                wire::EVENT_PSK_SUP if link.secure => {
                    if event.status == wire::STATUS_UNSOLICITED && event.reason == 0 {
                        link.keyed = true;
                        None
                    } else if (event.status == PSK_SUP_INTERMEDIATE && event.reason == 0)
                        || event.reason == PSK_SUP_REASON_IGNORED
                    {
                        None
                    } else {
                        Some(DisconnectReason::AuthFailed)
                    }
                }
                _ if lost && event.reason == REASON_HANDSHAKE_TIMEOUT => Some(DisconnectReason::AuthFailed),
                _ if lost => Some(DisconnectReason::Other(event.reason as u16)),
                _ => None,
            };
            if let Some(reason) = failed {
                link.phase = Phase::Idle;
                return Change::Down(reason);
            }
            if link.joined && (!link.secure || link.keyed) {
                link.phase = Phase::Connected;
                return Change::Up(link.bssid, link.channel);
            }
            Change::None
        }
    }
}
