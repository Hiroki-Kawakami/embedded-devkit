/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The station: scanning, joining, the keys, and the frames of its link.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::future::Future;
use core::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, Ordering};

use devkit::device::netif::{Frame, Frames, TransmitError};
use devkit::device::wireless::wifi::{
    self, Auth, Bandwidth, Country, DisconnectReason, Events, PowerSave, Roaming, ScanRecord, StationConfig,
};
use devkit::executor::{Spawner, sleep, timeout};
use devkit::hal::wlan::{
    self, BlockAck, Delivery, Filter, HeGi, HeLink, LegacyRate, Mac, Rate, Received, Secondary, Width,
};
use devkit::sync::{Mutex, OnceLock, Receiver, Sender, Signal, channel};
use devkit::thread;
use devkit::time::{Duration, Instant};
use devkit_supplicant::{Action, Akm, Cipher, Handshake, Network, Proto, Sae, SaeCommit, ccmp};

use crate::block_ack::{self, Reorder, TxBlockAck};
use crate::frame::{self, Bss};
use crate::regulatory::{self, Rules};
use crate::tkip;
use roaming::{Credentials, Request};

mod roaming;

const CHANNELS: core::ops::RangeInclusive<u8> = 1..=13;
const DWELL: Duration = Duration::from_millis(120);
const REPLY_WAIT: Duration = Duration::from_millis(500);
const TRIES: usize = 3;
const COMEBACK_MAX: Duration = Duration::from_secs(2);
const HANDSHAKE_WAIT: Duration = Duration::from_secs(10);
const EAPOL_SENT_WAIT: Duration = Duration::from_secs(1);
const KEY_INSTALL_WAIT: Duration = Duration::from_millis(100);
const BEACON_LOSS: Duration = Duration::from_secs(10);
const WATCH: Duration = Duration::from_secs(1);
const QUEUE: usize = 16;
const REQUESTS: usize = 4;
const THREAD_STACK: usize = devkit_config::ieee80211::STACK_SIZE as usize;
const TRANSMISSIONS: u8 = 8;
const TRIES_AT_RATE: u8 = 2;
const TRIES_LOWER: u8 = 2;
const TRIES_ROBUST: u8 = 4;
const RATE_UP_AFTER: u32 = 20;
const FIRST_MCS: u8 = 3;
const AGGREGATE_TRIES: u8 = 8;
/// Of the frames that a Block Ack answers, the share below which the rate
/// goes down, in percent.
const AGGREGATE_RATE_DOWN: usize = 50;
const COEXISTENCE_INTERVAL: u16 = 120;
/// Replay counters after those of the TIDs: of data without QoS, and of
/// robust management frames.
const REPLAY_DATA: usize = 16;
const REPLAY_MANAGEMENT: usize = 17;
const REPLAY_COUNTERS: usize = 18;
/// Awake after a frame is sent or received, for what may follow.
const ACTIVE: Duration = Duration::from_millis(100);
/// Awake after a DTIM beacon that announces group frames.
const GROUP_WAIT: Duration = Duration::from_millis(15);
/// Awake after the AP takes us as dozing, for what it sent before that.
const DOZE_DELAY: Duration = Duration::from_millis(5);
const LISTEN_AFTER_SEND: Duration = Duration::from_millis(300);
const KEEP_ALIVE: Duration = Duration::from_secs(10);
const WAKE_EARLY: Duration = Duration::from_millis(1);
const BEACON_WAIT: Duration = Duration::from_millis(30);
const IDLE_CHECK: Duration = Duration::from_secs(1);
const RETRY: Duration = Duration::from_millis(50);
const MAX_LISTEN_BEACONS: u64 = 3;
const FIRST_DATA_RATE: LegacyRate = LegacyRate::Mbps24;
const STATUS_SAE_TOKEN: u16 = 76;
const REASON_LEAVING: u16 = 3;
const REASON_PREV_AUTH_INVALID: u16 = 2;
const REASON_4WAY_TIMEOUT: u16 = 15;

struct Outgoing {
    frame: Vec<u8>,
    kind: Kind,
    /// For data and EAPOL: the sequence number and protection come as the
    /// frame leaves the queue, so that what is never sent takes neither.
    unsent: Option<Unsent>,
}

#[derive(Clone, Copy)]
struct Unsent {
    header_len: usize,
    protect: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Data,
    Eapol,
    Management,
    /// Agreeing to a Block Ack agreement of this TID, which ends if it is not
    /// acknowledged.
    AddbaResponse(u8),
}

#[derive(Clone, Copy)]
struct HtLink {
    width: Width,
    secondary: Secondary,
    /// We offered 40 MHz, and take part in 20/40 BSS coexistence.
    wide: bool,
    /// Both sides have it, at 20 and at 40 MHz.
    short_gi: [bool; 2],
    /// Of the AP.
    mcs: u8,
    spacing: u8,
    max_ampdu: u32,
}

impl HtLink {
    fn short_gi(&self) -> bool {
        self.short_gi[usize::from(self.width == Width::Mhz40)]
    }
}

struct GroupKey {
    cipher: Cipher,
    key: Vec<u8>,
    /// The lowest PN that is not a replay.
    next_pn: [u8; 6],
}

struct Link {
    bss: Bss,
    connected: bool,
    network: Option<Network>,
    handshake: Option<Handshake>,
    pairwise: Option<(Cipher, Vec<u8>)>,
    /// The MAC has the pairwise key, and of each key ID, the group key.
    hw_pairwise: bool,
    hw_groups: [bool; 4],
    /// Of each TID, then `REPLAY_DATA` and `REPLAY_MANAGEMENT`.
    rx_pn: [Option<[u8; 6]>; REPLAY_COUNTERS],
    tx_pn: u64,
    groups: [Option<GroupKey>; 4],
    igtk: Option<([u8; 16], [u8; 6])>,
    rates: Vec<LegacyRate>,
    basic: LegacyRate,
    ht: Option<HtLink>,
    /// Of the AP, with the highest HE-MCS of both sides.
    he: Option<frame::He>,
    /// Data rates, slowest first.
    ladder: Vec<Rate>,
    rate: usize,
    acked: u32,
    /// Of QoS Data of TID 0.
    tid_seq: u16,
    /// As recipient, by TID.
    rx_block_acks: [Option<Reorder<Plain>>; 8],
    /// As originator, of TID 0.
    tx_block_ack: TxBlockAck,
    token: u8,
    next_coexistence: Instant,
    last_beacon: Instant,
    rssi: i8,
    aid: u16,
    timing: Option<Timing>,
    /// The AP takes us as dozing.
    dozing: bool,
    awake_until: Instant,
    /// Associated with WMM, data goes as QoS Data.
    qos: bool,
    /// Without QoS, every beacon is listened to until then, for what answers
    /// what we sent.
    listen_until: Instant,
    /// A Null frame goes then; without power save, data to the AP that is
    /// acknowledged puts it off.
    keep_alive: Instant,
    /// We offered radio measurements and BSS transition management.
    roaming: bool,
}

/// Of the AP's last beacon: its TSF and when it came, by our clock.
#[derive(Clone, Copy)]
struct Timing {
    tsf: u64,
    at: Instant,
    interval: u64,
    dtim_count: u8,
    dtim_period: u8,
}

impl Timing {
    /// The first target beacon transmission time after `after` of a beacon
    /// that we wake for: any with `every`.
    fn next(&self, mode: PowerSave, after: Instant, every: bool) -> Option<Instant> {
        let interval = Duration::from_micros(self.interval);
        let tbtt = self.at.checked_sub(Duration::from_micros(self.tsf % self.interval))?;
        let period = u64::from(self.dtim_period.max(1));
        let step = match mode {
            _ if every => 1,
            PowerSave::Max => period * MAX_LISTEN_BEACONS.div_ceil(period),
            _ => period,
        };
        let first = if every { tbtt } else { tbtt + interval * u32::from(self.dtim_count) };
        if first > after {
            return Some(first);
        }
        let span = interval * (step as u32);
        let n = (after - first).as_micros() / span.as_micros() + 1;
        Some(first + span * (n as u32))
    }
}

impl Link {
    fn pmf(&self) -> bool {
        self.network.is_some_and(|n| n.mgmt_group.is_some())
    }

    fn next_pn(&mut self) -> [u8; 6] {
        self.tx_pn += 1;
        let b = self.tx_pn.to_be_bytes();
        [b[2], b[3], b[4], b[5], b[6], b[7]]
    }

    fn protect(&mut self, frame: Vec<u8>, header_len: usize) -> Vec<u8> {
        let Some((cipher, key)) = self.pairwise.clone() else { return frame };
        let pn = self.next_pn();
        if self.hw_pairwise {
            return hw_protect(hw_cipher(cipher), frame, header_len, pn);
        }
        match cipher {
            Cipher::Ccmp => ccmp::encrypt(key[..16].try_into().unwrap_or(&[0; 16]), &frame, header_len, pn, 0),
            Cipher::Tkip => tkip::encrypt(&key, &frame, header_len, pn),
        }
    }

    fn unprotect(&mut self, frame: &[u8], header_len: usize, decrypted: bool) -> Option<Vec<u8>> {
        let key_id = frame.get(header_len + 3)? >> 6;
        let group = frame::is_group(&frame::addr(frame, 0)?);
        if group {
            let key = self.groups.get_mut(usize::from(key_id))?.as_mut()?;
            let (plain, pn) = if decrypted {
                hw_unprotect(hw_cipher(key.cipher), frame, header_len)?
            } else {
                decrypt(key.cipher, &key.key, frame, header_len, false)?
            };
            if pn < key.next_pn {
                return None;
            }
            key.next_pn = increment(pn);
            return Some(plain);
        }
        let plain = self.decrypt(frame, header_len, decrypted)?;
        self.accept(&plain).then_some(plain.frame)
    }

    /// A unicast frame, whose PN `accept` checks once it is in order.
    fn decrypt(&self, frame: &[u8], header_len: usize, decrypted: bool) -> Option<Plain> {
        let (cipher, key) = self.pairwise.as_ref()?;
        let (plain, pn) = if decrypted {
            hw_unprotect(hw_cipher(*cipher), frame, header_len)?
        } else {
            decrypt(*cipher, key, frame, header_len, true)?
        };
        let counter = match frame::kind(frame) {
            kind if frame::is_qos_data(kind) => usize::from(frame[header_len - 2] & frame::QOS_TID),
            frame::DATA => REPLAY_DATA,
            _ => REPLAY_MANAGEMENT,
        };
        Some(Plain { frame: plain, header_len, pn: Some((pn, counter)), protected: true })
    }

    fn accept(&mut self, plain: &Plain) -> bool {
        let Some((pn, counter)) = plain.pn else { return true };
        if self.rx_pn[counter].is_some_and(|last| pn <= last) {
            return false;
        }
        self.rx_pn[counter] = Some(pn);
        true
    }

    fn robust_rate(&self) -> LegacyRate {
        self.rates.iter().find(|r| r.is_ofdm()).copied().unwrap_or(self.basic)
    }

    fn data_rate(&self) -> Rate {
        self.ladder.get(self.rate).copied().unwrap_or(Rate::Legacy(self.basic))
    }

    fn attempts(&self) -> [(Rate, u8); 3] {
        let lower = self.ladder.get(self.rate.saturating_sub(1)).copied().unwrap_or(self.data_rate());
        [(self.data_rate(), TRIES_AT_RATE), (lower, TRIES_LOWER), (Rate::Legacy(self.robust_rate()), TRIES_ROBUST)]
    }

    fn rate_up(&mut self, acked: u32) {
        self.acked += acked;
        if self.acked >= RATE_UP_AFTER && self.rate + 1 < self.ladder.len() {
            self.rate += 1;
            self.acked = 0;
        }
    }

    fn rate_down(&mut self) {
        self.acked = 0;
        self.rate = self.rate.saturating_sub(1);
    }

    fn set_ladder(&mut self) {
        let current = self.data_rate();
        self.ladder = ladder(&self.rates, self.ht, self.he);
        let first = match self.ht {
            Some(_) => self.ladder.iter().rposition(|r| match r {
                Rate::Ht { mcs, .. } | Rate::He { mcs, .. } => *mcs <= FIRST_MCS,
                Rate::Legacy(_) => false,
            }),
            None => self.rates.iter().rposition(|r| r.units() <= FIRST_DATA_RATE.units()),
        };
        self.rate = self.ladder.iter().position(|&r| same_step(r, current)).or(first).unwrap_or(0);
    }

    fn next_tid_seq(&mut self) -> u16 {
        let seq = self.tid_seq;
        self.tid_seq = (seq + 1) & 0xfff;
        seq
    }

    fn next_token(&mut self) -> u8 {
        self.token = self.token.wrapping_add(1).max(1);
        self.token
    }
}

/// Data from the AP as plaintext, before its PN is checked.
struct Plain {
    frame: Vec<u8>,
    header_len: usize,
    pn: Option<([u8; 6], usize)>,
    protected: bool,
}

fn he_link(aid: u16, he: &frame::He) -> HeLink {
    HeLink {
        aid,
        color: he.operation.color,
        partial_color: he.operation.partial_color,
        default_pe: he.operation.default_pe,
        padding_us: he.padding_us,
        er_su: !he.operation.er_su_disabled,
    }
}

fn once(rate: LegacyRate) -> [(Rate, u8); 1] {
    [(Rate::Legacy(rate), TRANSMISSIONS)]
}

fn seq_of(frame: &[u8]) -> u16 {
    frame.get(22..24).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) >> 4)
}

fn same_step(a: Rate, b: Rate) -> bool {
    match (a, b) {
        (Rate::Ht { mcs: x, .. }, Rate::Ht { mcs: y, .. }) | (Rate::He { mcs: x, .. }, Rate::He { mcs: y, .. }) => x == y,
        _ => a == b,
    }
}

/// `he` has the highest HE-MCS of both sides.
fn ladder(rates: &[LegacyRate], ht: Option<HtLink>, he: Option<frame::He>) -> Vec<Rate> {
    if let Some(he) = he {
        return (0..=he.max_mcs).map(|mcs| Rate::He { mcs, gi: HeGi::Gi08Ltf2x, dcm: false, er_su: false }).collect();
    }
    let ladder: Vec<Rate> = match ht {
        Some(ht) => (0..8u8)
            .filter(|mcs| ht.mcs & 1 << mcs != 0)
            .map(|mcs| Rate::Ht { mcs, width: ht.width, short_gi: mcs == 7 && ht.short_gi() })
            .collect(),
        None => Vec::new(),
    };
    if ladder.is_empty() { rates.iter().map(|&r| Rate::Legacy(r)).collect() } else { ladder }
}

fn decrypt(cipher: Cipher, key: &[u8], frame: &[u8], header_len: usize, pairwise: bool) -> Option<(Vec<u8>, [u8; 6])> {
    match cipher {
        Cipher::Ccmp => {
            let pn = ccmp::pn(frame, header_len)?;
            Some((ccmp::decrypt(key.get(..16)?.try_into().ok()?, frame, header_len)?, pn))
        }
        Cipher::Tkip => tkip::decrypt(key, frame, header_len, pairwise),
    }
}

fn hw_cipher(cipher: Cipher) -> wlan::Cipher {
    match cipher {
        Cipher::Ccmp => wlan::Cipher::Ccmp128,
        Cipher::Tkip => wlan::Cipher::Tkip,
    }
}

/// For the MAC to protect: with the cipher's header, of the PN or TSC `pn`,
/// most significant first, and space for its MIC.
pub(crate) fn hw_protect(cipher: wlan::Cipher, mut frame: Vec<u8>, header_len: usize, pn: [u8; 6]) -> Vec<u8> {
    let iv = match cipher {
        wlan::Cipher::Tkip => [pn[4], (pn[4] | 0x20) & 0x7f, pn[5], 0x20, pn[3], pn[2], pn[1], pn[0]],
        _ => [pn[5], pn[4], 0, 0x20, pn[3], pn[2], pn[1], pn[0]],
    };
    frame[1] |= frame::PROTECTED;
    frame.splice(header_len..header_len, iv);
    frame.resize(frame.len() + cipher.overhead().1, 0);
    frame
}

/// Of a frame that the MAC decrypted: the plaintext, without the cipher's
/// header and with the Protected bit cleared, and its PN or TSC, most
/// significant first.
pub(crate) fn hw_unprotect(cipher: wlan::Cipher, frame: &[u8], header_len: usize) -> Option<(Vec<u8>, [u8; 6])> {
    let head = cipher.overhead().0;
    let iv = frame.get(header_len..header_len + 8)?;
    if iv[3] & 0x20 == 0 {
        return None;
    }
    let pn = match cipher {
        wlan::Cipher::Tkip => [iv[7], iv[6], iv[5], iv[4], iv[0], iv[2]],
        _ => [iv[7], iv[6], iv[5], iv[4], iv[1], iv[0]],
    };
    let mut plain = Vec::with_capacity(frame.len() - head);
    plain.extend_from_slice(&frame[..header_len]);
    plain[1] &= !frame::PROTECTED;
    plain.extend_from_slice(frame.get(header_len + head..)?);
    Some((plain, pn))
}

fn increment(pn: [u8; 6]) -> [u8; 6] {
    let mut v = [0u8; 8];
    v[2..].copy_from_slice(&pn);
    let b = (u64::from_be_bytes(v) + 1).to_be_bytes();
    [b[2], b[3], b[4], b[5], b[6], b[7]]
}

pub(crate) struct Inner<M> {
    pub mac: M,
    random: fn(&mut [u8]),
    pub events: OnceLock<Events>,
    pub frames: OnceLock<Frames>,
    radio: Mutex<()>,
    seq: AtomicU16,
    link: Mutex<Option<Link>>,
    scan: Mutex<Option<Vec<Bss>>>,
    inbox: Mutex<Option<Sender<Vec<u8>>>>,
    outcome: Signal<Option<DisconnectReason>>,
    eapol_queued: AtomicU32,
    eapol_sent: AtomicU32,
    eapol_progress: Signal<()>,
    queue: Sender<Outgoing>,
    queue_rx: Mutex<Option<Receiver<Outgoing>>>,
    worker: Mutex<Option<Spawner>>,
    power_save: Mutex<PowerSave>,
    country: Mutex<Country>,
    bandwidth: Mutex<Bandwidth>,
    roaming: Mutex<Option<Roaming>>,
    credentials: Mutex<Option<Credentials>>,
    neighbors: Mutex<Vec<frame::Neighbor>>,
    neighbor_reply: Signal<()>,
    requests: Sender<Request>,
    requests_rx: Mutex<Option<Receiver<Request>>>,
    /// Of the last scan, while we offer beacon reports from it.
    last_scan: Mutex<Vec<Bss>>,
    /// Held by each operation and by roaming, which run one at a time.
    operation: Mutex<()>,
    scanning: Mutex<()>,
    started: AtomicBool,
    blocked: AtomicBool,
    asleep: AtomicBool,
    /// Operations under way, during which the radio stays awake.
    busy: AtomicU32,
    power: Signal<()>,
    tim: Signal<frame::Tim>,
    joined: Signal<()>,
}

impl<M: Mac> Inner<M> {
    pub fn new(mac: M, random: fn(&mut [u8])) -> Arc<Self> {
        let (queue, queue_rx) = channel(QUEUE);
        let (requests, requests_rx) = channel(REQUESTS);
        Arc::new(Self {
            mac,
            random,
            events: OnceLock::new(),
            frames: OnceLock::new(),
            radio: Mutex::new(()),
            seq: AtomicU16::new(0),
            link: Mutex::new(None),
            scan: Mutex::new(None),
            inbox: Mutex::new(None),
            outcome: Signal::new(),
            eapol_queued: AtomicU32::new(0),
            eapol_sent: AtomicU32::new(0),
            eapol_progress: Signal::new(),
            queue,
            queue_rx: Mutex::new(Some(queue_rx)),
            worker: Mutex::new(None),
            power_save: Mutex::new(PowerSave::default()),
            country: Mutex::new(Country::AUTO),
            bandwidth: Mutex::new(Bandwidth::Mhz20),
            roaming: Mutex::new(None),
            credentials: Mutex::new(None),
            neighbors: Mutex::new(Vec::new()),
            neighbor_reply: Signal::new(),
            requests,
            requests_rx: Mutex::new(Some(requests_rx)),
            last_scan: Mutex::new(Vec::new()),
            operation: Mutex::new(()),
            scanning: Mutex::new(()),
            started: AtomicBool::new(false),
            blocked: AtomicBool::new(false),
            asleep: AtomicBool::new(false),
            busy: AtomicU32::new(0),
            power: Signal::new(),
            tim: Signal::new(),
            joined: Signal::new(),
        })
    }

    fn own(&self) -> [u8; 6] {
        self.mac.address()
    }

    fn next_seq(&self) -> u16 {
        self.seq.fetch_add(1, Ordering::Relaxed) & 0xfff
    }

    fn rng(&self) -> impl FnMut(&mut [u8]) + '_ {
        |buffer: &mut [u8]| (self.random)(buffer)
    }

    fn report(&self, reason: DisconnectReason) {
        if let Some(events) = self.events.get() {
            events.disconnected(reason);
        }
    }

    fn set_up(&self, up: bool) {
        if let Some(frames) = self.frames.get() {
            frames.set_up(up);
        }
    }

    fn reconnected(&self) {
        if let Some(frames) = self.frames.get() {
            frames.reconnected();
        }
    }

    /// Runs `work` on the radio's own thread, which takes the stack that the
    /// PHY's calibration and SAE need, rather than the caller's.
    pub async fn work<T, F>(self: &Arc<Self>, work: impl FnOnce(Arc<Self>) -> F + Send + 'static) -> wifi::Result<T>
    where
        F: Future<Output = wifi::Result<T>> + Send + 'static,
        T: Send + 'static,
    {
        let worker = self.worker.lock().clone();
        let worker = match worker {
            Some(worker) => worker,
            None => {
                let (Some(queue_rx), Some(requests_rx)) = (self.queue_rx.lock().take(), self.requests_rx.lock().take()) else {
                    return Err(wifi::Error::Hardware(devkit::hal::Error::Unsupported));
                };
                let spawned = thread::Builder::new().name("wifi").stack_size(THREAD_STACK).spawn_local_executor(|_| {});
                let Ok(worker) = spawned else {
                    devkit::error!("wifi: no memory for the thread");
                    return Err(wifi::Error::Hardware(devkit::hal::Error::Unsupported));
                };
                worker.spawn(self.clone().receive_task());
                worker.spawn(self.clone().transmit_task(queue_rx));
                worker.spawn(self.clone().power_task());
                worker.spawn(self.clone().coexistence_task());
                worker.spawn(self.clone().roaming_task(requests_rx));
                *self.worker.lock() = Some(worker.clone());
                worker
            }
        };
        let inner = self.clone();
        self.busy.fetch_add(1, Ordering::AcqRel);
        // Made there, not here: the future of a scan or a join is large, and
        // it would be moved through the caller's stack.
        let result = worker
            .spawn(async move {
                let _operation = inner.operation.lock_async().await;
                Box::pin(work(inner.clone())).await
            })
            .await;
        self.busy.fetch_sub(1, Ordering::AcqRel);
        self.power.signal(());
        result
    }

    pub async fn start(self: &Arc<Self>) -> wifi::Result<()> {
        if self.started.load(Ordering::Acquire) {
            return Ok(());
        }
        self.mac.start().await?;
        self.mac.set_filter(Filter::Off);
        self.asleep.store(false, Ordering::Release);
        self.started.store(true, Ordering::Release);
        Ok(())
    }

    pub async fn stop(&self) -> wifi::Result<()> {
        if !self.started.load(Ordering::Acquire) {
            return Ok(());
        }
        self.leave(None).await;
        self.started.store(false, Ordering::Release);
        self.mac.set_filter(Filter::Off);
        self.mac.stop().await;
        self.asleep.store(false, Ordering::Release);
        Ok(())
    }

    pub fn set_power_save(&self, mode: PowerSave) {
        *self.power_save.lock() = mode;
        self.power.signal(());
    }

    /// With the lock of the radio.
    async fn wake(&self, awake: bool) {
        if self.asleep.load(Ordering::Acquire) == awake && self.mac.set_awake(awake).await.is_ok() {
            self.asleep.store(!awake, Ordering::Release);
        }
    }

    fn active(&self, l: &mut Link, sent: bool) {
        if sent {
            l.dozing = false;
        }
        l.awake_until = l.awake_until.max(Instant::now() + ACTIVE);
        self.power.signal(());
    }

    async fn send_null(&self, doze: bool) -> bool {
        let null = self.link.lock().as_ref().map(|l| (frame::null(self.own(), l.bss.bssid, self.next_seq(), doze, l.qos), l.basic));
        let Some((null, rate)) = null else { return false };
        matches!(self.send(&null, &once(rate)).await, Ok(Delivery::Acked { .. }))
    }

    async fn power_task(self: Arc<Self>) {
        loop {
            let wait = self.power_step().await;
            let _ = timeout(wait, self.power.wait_async()).await;
        }
    }

    /// With the lock of the radio: what was sent while the lock was awaited
    /// may have told the AP that we are awake.
    fn may_sleep(&self) -> bool {
        if !self.started.load(Ordering::Acquire) || self.busy.load(Ordering::Acquire) > 0 {
            return false;
        }
        let mode = *self.power_save.lock();
        match self.link.lock().as_ref().filter(|l| l.connected) {
            Some(l) => mode != PowerSave::None && l.dozing && Instant::now() >= l.awake_until,
            None => true,
        }
    }

    /// Returns how long to wait before the next step, unless something
    /// happens.
    async fn power_step(&self) -> Duration {
        if !self.started.load(Ordering::Acquire) || self.busy.load(Ordering::Acquire) > 0 {
            return IDLE_CHECK;
        }
        let mode = *self.power_save.lock();
        let link = self.link.lock().as_mut().filter(|l| l.connected).map(|l| {
            let keep_alive = Instant::now() >= l.keep_alive && (mode == PowerSave::None || l.dozing);
            if keep_alive {
                l.keep_alive = Instant::now() + KEEP_ALIVE;
            }
            (l.dozing, l.awake_until, l.timing, l.listen_until, keep_alive)
        });
        let Some((dozing, awake_until, timing, listen_until, keep_alive)) = link else {
            let _radio = self.radio.lock_async().await;
            if self.may_sleep() {
                self.wake(false).await;
            }
            return IDLE_CHECK;
        };
        if keep_alive {
            return if self.send_null(dozing).await && dozing { DOZE_DELAY } else { Duration::ZERO };
        }
        if mode == PowerSave::None {
            if dozing {
                self.send_null(false).await;
            }
            return IDLE_CHECK;
        }
        let now = Instant::now();
        if now < awake_until {
            return awake_until - now;
        }
        if !dozing {
            if !self.send_null(true).await {
                return RETRY;
            }
            match self.link.lock().as_mut() {
                Some(l) => l.dozing = true,
                None => return Duration::ZERO,
            }
            return DOZE_DELAY;
        }
        let Some(timing) = timing else { return RETRY };
        let every = now < listen_until;
        // A beacon that began before we doze may still be coming, with the
        // group frames that the AP held for us after our Null frame.
        let on_air = now
            .checked_sub(BEACON_WAIT)
            .and_then(|since| timing.next(mode, since, every))
            .filter(|&tbtt| tbtt <= now + WAKE_EARLY && timing.at < tbtt);
        let tbtt = match on_air {
            Some(tbtt) => tbtt,
            None => {
                let Some(tbtt) = timing.next(mode, now + WAKE_EARLY, every) else { return RETRY };
                {
                    let _radio = self.radio.lock_async().await;
                    if !self.may_sleep() {
                        return Duration::ZERO;
                    }
                    self.wake(false).await;
                }
                if timeout((tbtt - WAKE_EARLY).duration_since(Instant::now()), self.power.wait_async()).await.is_ok() {
                    return Duration::ZERO;
                }
                tbtt
            }
        };
        {
            let _radio = self.radio.lock_async().await;
            self.wake(true).await;
        }
        let beacon = timeout(BEACON_WAIT, async {
            loop {
                let tim = self.tim.wait_async().await;
                if self.link.lock().as_ref().and_then(|l| l.timing).is_some_and(|t| t.at + WAKE_EARLY >= tbtt) {
                    return tim;
                }
            }
        });
        if let Ok(tim) = beacon.await {
            if tim.ours {
                self.send_null(false).await;
            } else if tim.group
                && tim.dtim_count == 0
                && let Some(l) = self.link.lock().as_mut()
            {
                l.awake_until = Instant::now() + GROUP_WAIT;
            }
        }
        Duration::ZERO
    }

    async fn coexistence_task(self: Arc<Self>) {
        loop {
            let due = self.link.lock().as_ref().filter(|l| l.connected && l.ht.is_some_and(|ht| ht.wide)).map(|l| l.next_coexistence);
            let Some(due) = due else {
                self.joined.wait_async().await;
                continue;
            };
            let now = Instant::now();
            if now < due {
                let _ = timeout(due - now, self.joined.wait_async()).await;
                continue;
            }
            if let Some(l) = self.link.lock().as_mut() {
                let interval = l.bss.obss_scan_interval.unwrap_or(COEXISTENCE_INTERVAL).max(1);
                l.next_coexistence = now + Duration::from_secs(interval.into());
            }
            let Ok(found) = self.scan_away(&[], &[], true).await else { continue };
            let mut channels: Vec<u8> = found.iter().filter(|b| b.ht.is_none()).map(|b| b.channel).collect();
            channels.sort_unstable();
            channels.dedup();
            let intolerant = found.iter().any(|b| b.forbids_40);
            if channels.is_empty() && !intolerant {
                continue;
            }
            let report = {
                let mut link = self.link.lock();
                let Some(l) = link.as_mut().filter(|l| l.connected) else { continue };
                self.management(l, &frame::coexistence(intolerant, &channels))
            };
            let _ = self.queue.try_send(Outgoing { frame: report, kind: Kind::Management, unsent: None });
        }
    }

    pub fn set_country(&self, country: Country) -> wifi::Result<()> {
        if country != Country::AUTO && regulatory::of(country.0).is_none() {
            return Err(wifi::Error::InvalidArgument);
        }
        *self.country.lock() = country;
        Ok(())
    }

    fn rules(&self, bss: Option<&Bss>) -> Rules {
        regulatory::select(*self.country.lock(), bss.and_then(|bss| bss.country))
    }

    pub fn set_bandwidth(&self, bandwidth: Bandwidth) {
        *self.bandwidth.lock() = bandwidth;
    }

    pub fn set_roaming(&self, roaming: Option<Roaming>) {
        *self.roaming.lock() = roaming;
    }

    pub fn rssi(&self) -> wifi::Result<i8> {
        self.link.lock().as_ref().filter(|l| l.connected).map(|l| l.rssi).ok_or(wifi::Error::NotConnected)
    }

    /// Wakes the radio for it. A frame without the Power Management bit tells
    /// the AP that we are awake. Without QoS, a station that dozes sends with
    /// the bit and keeps dozing.
    async fn send(&self, frame: &[u8], attempts: &[(Rate, u8)]) -> wifi::Result<Delivery> {
        let (delivery, dozing) = {
            let _radio = self.radio.lock_async().await;
            self.wake(true).await;
            if self.keeps_dozing(frame) {
                let mut f = frame.to_vec();
                f[1] |= frame::POWER_MANAGEMENT;
                (self.mac.transmit(&f, attempts).await?, true)
            } else {
                (self.mac.transmit(frame, attempts).await?, false)
            }
        };
        let data = matches!(frame::kind(frame), frame::DATA | frame::QOS_DATA);
        self.sent(matches!(delivery, Delivery::Acked { .. }) && data, dozing, frame::flags(frame) & frame::POWER_MANAGEMENT != 0);
        Ok(delivery)
    }

    fn sent(&self, data_acked: bool, dozing: bool, doze_bit: bool) {
        if let Some(l) = self.link.lock().as_mut().filter(|l| l.connected) {
            // Some APs check on a station in power save only right after a
            // frame that leaves it there, so data does not put that off.
            if data_acked && *self.power_save.lock() == PowerSave::None {
                l.keep_alive = Instant::now() + KEEP_ALIVE;
            }
            if dozing {
                l.listen_until = Instant::now() + LISTEN_AFTER_SEND;
                self.power.signal(());
            } else if !doze_bit {
                self.active(l, true);
            }
        }
    }

    async fn send_aggregate(&self, frames: &[&[u8]], rate: Rate, spacing: u8) -> wifi::Result<devkit::hal::wlan::Aggregated> {
        let aggregated = {
            let _radio = self.radio.lock_async().await;
            self.wake(true).await;
            self.mac.transmit_aggregate(frames, rate, spacing).await?
        };
        self.sent(aggregated.block_ack.is_some_and(|ba| ba.bitmap != 0), false, false);
        Ok(aggregated)
    }

    fn keeps_dozing(&self, frame: &[u8]) -> bool {
        !matches!(frame::kind(frame), frame::NULL | frame::QOS_NULL)
            && *self.power_save.lock() != PowerSave::None
            && self.link.lock().as_ref().is_some_and(|l| l.connected && !l.qos && l.dozing)
    }

    async fn settle(&self) {
        let bss = self.link.lock().as_ref().map(|l| (l.bss.channel, l.ht.map_or(Secondary::None, |ht| ht.secondary), l.bss.bssid));
        match bss {
            Some((channel, secondary, bssid)) => {
                let _ = self.mac.set_channel(channel, secondary).await;
                self.mac.set_filter(Filter::Bss(bssid));
            }
            None => self.mac.set_filter(Filter::Off),
        }
    }

    /// While joined: tells the AP that we doze first, and keeps the radio
    /// awake.
    async fn scan_away(&self, ssid: &[u8], channels: &[u8], probe: bool) -> wifi::Result<Vec<Bss>> {
        self.busy.fetch_add(1, Ordering::AcqRel);
        if self.send_null(true).await
            && let Some(l) = self.link.lock().as_mut()
        {
            l.dozing = true;
        }
        let found = self.scan_bss(ssid, channels, probe).await;
        self.busy.fetch_sub(1, Ordering::AcqRel);
        self.power.signal(());
        found
    }

    /// Of `channels`, or of all with none.
    async fn scan_bss(&self, ssid: &[u8], channels: &[u8], probe: bool) -> wifi::Result<Vec<Bss>> {
        let _scanning = self.scanning.lock_async().await;
        {
            let _radio = self.radio.lock_async().await;
            self.wake(true).await;
        }
        *self.scan.lock() = Some(Vec::new());
        let own = self.own();
        let joined = self.link.lock().as_ref().map(|l| l.bss.clone());
        let rules = self.rules(joined.as_ref());
        let fixed = *self.country.lock() != Country::AUTO;
        self.mac.set_max_power(rules.max_dbm);
        let result: wifi::Result<()> = async {
            for channel in CHANNELS.filter(|c| channels.is_empty() || channels.contains(c)) {
                let active = channel <= rules.last;
                if !active && fixed {
                    continue;
                }
                self.mac.set_channel(channel, Secondary::None).await?;
                self.mac.set_filter(Filter::Scan);
                if active && probe {
                    let probe = frame::probe_request(own, ssid, self.next_seq());
                    let _ = self.send(&probe, &once(LegacyRate::Mbps1)).await;
                }
                sleep(DWELL).await;
            }
            Ok(())
        }
        .await;
        let found = self.scan.lock().take().unwrap_or_default();
        self.settle().await;
        if self.link.lock().as_ref().is_some_and(|l| l.roaming) {
            *self.last_scan.lock() = found.clone();
        }
        result.map(|()| found)
    }

    pub async fn scan(&self) -> wifi::Result<Vec<ScanRecord>> {
        let found = self.scan_bss(&[], &[], true).await?;
        Ok(found
            .into_iter()
            .filter(|bss| !bss.is_hidden())
            .map(|bss| ScanRecord {
                security: bss.security(),
                ssid: bss.ssid,
                bssid: bss.bssid,
                channel: bss.channel,
                rssi: bss.rssi,
            })
            .collect())
    }

    async fn reply(&self, inbox: &Receiver<Vec<u8>>, kind: u8) -> Option<Vec<u8>> {
        timeout(REPLY_WAIT, async {
            loop {
                let reply = inbox.recv_async().await?;
                // Before we are authenticated, these can only end an earlier
                // session that the AP still holds for us, as can protected
                // ones before we have keys.
                let ends = matches!(frame::kind(&reply), frame::DEAUTH | frame::DISASSOC)
                    && kind != frame::AUTH
                    && frame::flags(&reply) & frame::PROTECTED == 0;
                if ends || frame::kind(&reply) == kind {
                    return Some(reply);
                }
            }
        })
        .await
        .ok()
        .flatten()
    }

    pub async fn connect(&self, config: &StationConfig<'_>) -> wifi::Result<()> {
        self.leave(None).await;
        *self.credentials.lock() = Some(Credentials::new(config));
        let found = self.scan_bss(config.ssid, &[], true).await?;
        let bss = found
            .into_iter()
            .filter(|b| b.ssid == config.ssid)
            .filter(|b| config.bssid.is_none_or(|x| x == b.bssid))
            .filter(|b| config.channel.is_none_or(|c| c == b.channel))
            .filter(|b| b.channel <= self.rules(Some(b)).last)
            .max_by_key(|b| b.rssi);
        let Some(bss) = bss else {
            self.report(DisconnectReason::NotFound);
            return Ok(());
        };
        self.mac.set_max_power(self.rules(Some(&bss)).max_dbm);
        let secured = bss.rsn.is_some() || bss.wpa.is_some();
        let network = if secured {
            let Auth::Password(_) = config.auth else {
                self.report(DisconnectReason::AuthFailed);
                return Ok(());
            };
            match devkit_supplicant::select(bss.rsn.as_deref(), bss.wpa.as_deref(), bss.rsnx.as_deref()) {
                Ok(network) => Some(network),
                Err(_) => return Err(wifi::Error::Unsupported),
            }
        } else {
            None
        };
        match self.join(config, bss, network, None).await {
            Ok(()) => Ok(()),
            Err(Joining::Failed(reason)) => {
                self.abandon().await;
                self.report(reason);
                Ok(())
            }
            Err(Joining::Error(error)) => {
                self.abandon().await;
                Err(error)
            }
        }
    }

    async fn abandon(&self) {
        *self.inbox.lock() = None;
        if let Some(l) = self.link.lock().take() {
            self.forget(&l);
        }
        self.mac.set_filter(Filter::Off);
    }

    /// With `current`, moves there from that AP.
    async fn join(&self, config: &StationConfig<'_>, bss: Bss, network: Option<Network>, current: Option<[u8; 6]>) -> Result<(), Joining> {
        let own = self.own();
        let bssid = bss.bssid;
        let password = match config.auth {
            Auth::Password(password) => password.as_bytes(),
            Auth::Open => &[],
        };
        let mut pmk = None;
        if let Some(network) = network
            && network.akm != Akm::Sae
        {
            pmk = Some(self.psk(password, &bss.ssid).ok_or(Joining::Failed(DisconnectReason::AuthFailed))?);
        }
        let (rates, basic) = bss.common_rates();
        let own_ht = self.mac.capabilities().ht.filter(|_| network.is_none_or(|n| n.pairwise != Cipher::Tkip));
        let ht = own_ht.zip(bss.ht).map(|(own, ap)| {
            let wide = own.width_40 && *self.bandwidth.lock() == Bandwidth::Mhz40;
            let secondary = if wide && regulatory::allows_40(self.rules(Some(&bss)), bss.channel, ap.secondary) {
                ap.secondary
            } else {
                Secondary::None
            };
            let width = if secondary == Secondary::None { Width::Mhz20 } else { Width::Mhz40 };
            let short_gi = [ap.short_gi(false) && own.short_gi_20, wide && ap.short_gi(true) && own.short_gi_40];
            let link = HtLink { width, secondary, wide, short_gi, mcs: ap.mcs, spacing: ap.spacing(), max_ampdu: ap.max_ampdu() };
            (link, frame::ht_capabilities(&own, wide))
        });
        let wide = ht.as_ref().is_some_and(|(link, _)| link.wide);
        let roaming = self.roaming.lock().is_some();
        let secondary = ht.as_ref().map_or(Secondary::None, |(link, _)| link.secondary);
        // HE rates are of 20 MHz: with 40 MHz chosen, HT goes before HE.
        let he = match (self.mac.capabilities().he, bss.he) {
            (Some(own), Some(ap)) if ht.is_some() && secondary == Secondary::None => {
                Some((frame::He { max_mcs: own.max_mcs.min(ap.max_mcs), ..ap }, frame::he_capabilities(&own)))
            }
            _ => None,
        };
        {
            let _radio = self.radio.lock_async().await;
            self.wake(true).await;
        }
        self.mac.set_channel(bss.channel, secondary).await.map_err(|e| Joining::Error(e.into()))?;
        self.mac.set_filter(Filter::Bss(bssid));
        let (sender, inbox) = channel(4);
        *self.inbox.lock() = Some(sender);
        if network.is_some_and(|n| n.akm == Akm::Sae) {
            pmk = Some(self.sae(&inbox, password, &bss, basic, network.is_some_and(|n| n.h2e)).await?);
        } else {
            self.open_auth(&inbox, bssid, basic).await?;
        }
        let own_ie = network.map(|n| n.ie()).unwrap_or_default();
        let mut security = own_ie.clone();
        if let Some(rsnxe) = network.and_then(|n| n.rsnxe()) {
            security.extend_from_slice(&rsnxe);
        }
        let mut capabilities = if roaming { frame::rrm_capabilities() } else { Vec::new() };
        if let Some((_, elements)) = ht.as_ref() {
            capabilities.extend_from_slice(elements);
        }
        if wide || roaming {
            capabilities.extend_from_slice(&frame::extended_capabilities(wide, roaming));
        }
        if let Some((_, elements)) = he.as_ref() {
            capabilities.extend_from_slice(elements);
        }
        let request = frame::assoc_request(own, &bss, self.next_seq(), current, roaming, &security, &capabilities);
        let response = if current.is_some() { frame::REASSOC_RESPONSE } else { frame::ASSOC_RESPONSE };
        let mut associated = false;
        let mut aid = 0;
        for _ in 0..TRIES {
            self.send(&request, &once(basic)).await.map_err(Joining::Error)?;
            let Some(reply) = self.reply(&inbox, response).await else { continue };
            if frame::kind(&reply) != response {
                devkit::warn!("wifi: assoc answered by {:02x} {:?}", frame::kind(&reply), frame::reason(&reply));
                return Err(Joining::Failed(DisconnectReason::Other(frame::reason(&reply).unwrap_or(0))));
            }
            match frame::parse_assoc_response(&reply) {
                Some((0, id)) => {
                    associated = true;
                    aid = id;
                    break;
                }
                Some((frame::STATUS_COMEBACK, _)) => {
                    let tus = frame::comeback(&reply).unwrap_or(0);
                    sleep(Duration::from_micros(u64::from(tus) * 1024).min(COMEBACK_MAX)).await;
                }
                Some((status, _)) => return Err(Joining::Failed(DisconnectReason::Other(status))),
                None => {}
            }
        }
        *self.inbox.lock() = None;
        if !associated {
            return Err(Joining::Failed(DisconnectReason::Lost));
        }
        let he = he.map(|(he, _)| he);
        if let Some(he) = he {
            self.mac.set_he(Some(he_link(aid, &he)));
        }
        let handshake = match (network, pmk) {
            (Some(network), Some(pmk)) => {
                let ap_ie = match network.proto {
                    Proto::Rsn => bss.rsn.clone(),
                    Proto::Wpa => bss.wpa.clone(),
                }
                .unwrap_or_default();
                Some(Handshake::new(network, &pmk, own, bssid, &own_ie, &ap_ie).with_ap_rsnxe(bss.rsnx.as_deref()))
            }
            _ => None,
        };
        self.outcome.try_take();
        let channel = bss.channel;
        let rssi = bss.rssi;
        let qos = bss.wmm;
        self.mac.set_contention(if qos { bss.best_effort } else { None });
        let interval = bss.obss_scan_interval.unwrap_or(COEXISTENCE_INTERVAL).max(1);
        let mut link = Link {
            bss,
            connected: false,
            network,
            handshake,
            pairwise: None,
            hw_pairwise: false,
            hw_groups: [false; 4],
            rx_pn: [None; REPLAY_COUNTERS],
            tx_pn: 0,
            groups: [None, None, None, None],
            igtk: None,
            rates,
            basic,
            ht: ht.map(|(link, _)| link),
            he,
            ladder: Vec::new(),
            rate: 0,
            acked: 0,
            tid_seq: 0,
            rx_block_acks: core::array::from_fn(|_| None),
            tx_block_ack: TxBlockAck::Idle,
            token: 0,
            next_coexistence: Instant::now() + Duration::from_secs(interval.into()),
            last_beacon: Instant::now(),
            rssi,
            aid,
            timing: None,
            dozing: false,
            awake_until: Instant::now() + ACTIVE,
            qos,
            listen_until: Instant::now(),
            keep_alive: Instant::now() + KEEP_ALIVE,
            roaming,
        };
        link.set_ladder();
        *self.link.lock() = Some(link);
        if network.is_some() {
            match timeout(HANDSHAKE_WAIT, self.outcome.wait_async()).await {
                Ok(None) => {}
                Ok(Some(reason)) => return Err(Joining::Failed(reason)),
                Err(_) => return Err(Joining::Failed(DisconnectReason::AuthFailed)),
            }
            let _ = timeout(EAPOL_SENT_WAIT, async {
                while self.eapol_sent.load(Ordering::Acquire) < self.eapol_queued.load(Ordering::Acquire) {
                    self.eapol_progress.wait_async().await;
                }
            })
            .await;
            // The AP installs the keys only once it has processed the last
            // EAPOL frame, which may take tens of milliseconds after it is
            // acknowledged; it drops what we protect before that.
            sleep(KEY_INSTALL_WAIT).await;
        }
        if let Some(link) = self.link.lock().as_mut() {
            link.connected = true;
            link.last_beacon = Instant::now();
        }
        self.joined.signal(());
        self.set_up(true);
        if let Some(events) = self.events.get() {
            events.connected(bssid, channel);
        }
        Ok(())
    }

    async fn open_auth(&self, inbox: &Receiver<Vec<u8>>, bssid: [u8; 6], rate: LegacyRate) -> Result<(), Joining> {
        let request = frame::auth(self.own(), bssid, self.next_seq(), frame::AUTH_OPEN, 1, 0, &[]);
        for _ in 0..TRIES {
            self.send(&request, &once(rate)).await.map_err(Joining::Error)?;
            let Some(reply) = self.reply(inbox, frame::AUTH).await else { continue };
            match frame::parse_auth(&reply) {
                Some((frame::AUTH_OPEN, 2, 0, _)) => return Ok(()),
                Some((_, _, status, _)) => return Err(Joining::Failed(DisconnectReason::Other(status))),
                None => {}
            }
        }
        Err(Joining::Failed(DisconnectReason::Lost))
    }

    async fn sae(&self, inbox: &Receiver<Vec<u8>>, password: &[u8], bss: &Bss, rate: LegacyRate, h2e: bool) -> Result<[u8; 32], Joining> {
        let rate = &once(rate);
        let own = self.own();
        let bssid = bss.bssid;
        let mut rng = self.rng();
        let mut sae = Sae::new(password, &bss.ssid, own, bssid, h2e, &mut rng).map_err(|_| Joining::Failed(DisconnectReason::AuthFailed))?;
        let mut token: Option<Vec<u8>> = None;
        let mut accepted = false;
        for _ in 0..TRIES * 2 {
            let commit = frame::auth(own, bssid, self.next_seq(), frame::AUTH_SAE, 1, sae.status(), &sae.commit(token.as_deref()));
            self.send(&commit, rate).await.map_err(Joining::Error)?;
            let Some(reply) = self.reply(inbox, frame::AUTH).await else { continue };
            let Some((frame::AUTH_SAE, 1, status, body)) = frame::parse_auth(&reply) else {
                return Err(Joining::Failed(DisconnectReason::AuthFailed));
            };
            if status == STATUS_SAE_TOKEN {
                token = Some(body.to_vec());
                continue;
            }
            match sae.receive_commit(status, body) {
                Ok(SaeCommit::Accepted) => {
                    accepted = true;
                    break;
                }
                Ok(SaeCommit::Token(t)) => token = Some(t.to_vec()),
                Ok(SaeCommit::Discard) => {}
                Err(_) => return Err(Joining::Failed(DisconnectReason::AuthFailed)),
            }
        }
        if !accepted {
            return Err(Joining::Failed(DisconnectReason::AuthFailed));
        }
        let confirm = frame::auth(own, bssid, self.next_seq(), frame::AUTH_SAE, 2, 0, &sae.confirm());
        for _ in 0..TRIES {
            self.send(&confirm, rate).await.map_err(Joining::Error)?;
            let Some(reply) = self.reply(inbox, frame::AUTH).await else { continue };
            match frame::parse_auth(&reply) {
                Some((frame::AUTH_SAE, 2, 0, body)) => {
                    return sae.receive_confirm(body).map(|(pmk, _)| pmk).map_err(|_| Joining::Failed(DisconnectReason::AuthFailed));
                }
                Some((frame::AUTH_SAE, 1, _, _)) => continue,
                _ => return Err(Joining::Failed(DisconnectReason::AuthFailed)),
            }
        }
        Err(Joining::Failed(DisconnectReason::AuthFailed))
    }

    async fn leave(&self, reason: Option<DisconnectReason>) {
        let deauth = {
            let mut link = self.link.lock();
            let Some(mut l) = link.take() else { return };
            let mut f = frame::header(frame::DEAUTH, 0, l.bss.bssid, self.own(), l.bss.bssid, self.next_seq());
            f.extend_from_slice(&REASON_LEAVING.to_le_bytes());
            let f = if l.pmf() && l.pairwise.is_some() { l.protect(f, frame::HEADER) } else { f };
            (f, l.basic, l)
        };
        self.set_up(false);
        let _ = self.send(&deauth.0, &once(deauth.1)).await;
        // After the Deauthentication, which the MAC protects with the key.
        self.forget(&deauth.2);
        self.mac.set_filter(Filter::Off);
        if let Some(reason) = reason {
            self.report(reason);
        }
    }

    pub async fn disconnect(&self) -> wifi::Result<()> {
        let connected = self.link.lock().is_some();
        if connected {
            self.leave(Some(DisconnectReason::Requested)).await;
        } else {
            self.report(DisconnectReason::Requested);
        }
        Ok(())
    }

    pub fn transmit(&self, eth: &[u8]) -> Result<(), TransmitError> {
        if eth.len() < 14 {
            return Err(TransmitError::Down);
        }
        let ethertype = u16::from_be_bytes([eth[12], eth[13]]);
        let own = self.own();
        let mut link = self.link.lock();
        let Some(l) = link.as_mut().filter(|l| l.connected) else { return Err(TransmitError::Down) };
        let destination: [u8; 6] = eth[..6].try_into().map_err(|_| TransmitError::Down)?;
        let mut f = frame::data_header(own, l.bss.bssid, destination, 0, l.qos);
        let header_len = f.len();
        frame::llc(&mut f, ethertype);
        f.extend_from_slice(&eth[14..]);
        let unsent = Some(Unsent { header_len, protect: l.pairwise.is_some() });
        drop(link);
        self.queue.try_send(Outgoing { frame: f, kind: Kind::Data, unsent }).map_err(|_| {
            self.blocked.store(true, Ordering::Release);
            TransmitError::Busy
        })
    }

    /// A management frame to the AP, protected if it is robust and the link
    /// protects them.
    fn management(&self, l: &mut Link, body: &[u8]) -> Vec<u8> {
        let mut f = frame::header(frame::ACTION, 0, l.bss.bssid, self.own(), l.bss.bssid, self.next_seq());
        f.extend_from_slice(body);
        let robust = body.first() != Some(&frame::ACTION_PUBLIC);
        if robust && l.pmf() && l.pairwise.is_some() { l.protect(f, frame::HEADER) } else { f }
    }

    /// Whether data goes in A-MPDUs; before that, asks for it when it is time.
    async fn aggregating(&self) -> bool {
        let request = {
            let mut link = self.link.lock();
            let Some(l) = link.as_mut().filter(|l| l.connected && l.qos && l.ht.is_some()) else { return false };
            if let TxBlockAck::Running { .. } = l.tx_block_ack {
                return true;
            }
            if !l.tx_block_ack.due(Instant::now()) {
                return false;
            }
            let tries = match l.tx_block_ack {
                TxBlockAck::Requested { tries, .. } => tries + 1,
                _ => 1,
            };
            let token = l.next_token();
            let parameters = frame::block_ack_parameters(0, block_ack::WINDOW);
            let body = frame::block_ack_action(frame::ADDBA_REQUEST, token, &[parameters, 0, l.tid_seq << 4]);
            l.tx_block_ack = TxBlockAck::Requested { token, at: Instant::now(), tries };
            (self.management(l, &body), l.basic)
        };
        let _ = self.send(&request.0, &once(request.1)).await;
        false
    }

    async fn transmit_task(self: Arc<Self>, queue: Receiver<Outgoing>) {
        let mut waiting: Option<Outgoing> = None;
        let mut unacked: Vec<(Vec<u8>, u8)> = Vec::new();
        loop {
            if !self.link.lock().as_ref().is_some_and(|l| l.connected) {
                unacked.clear();
            }
            let pending = usize::from(block_ack::WINDOW);
            let out = match waiting.take() {
                Some(out) => Some(out),
                None if unacked.is_empty() => match queue.recv_async().await {
                    Some(out) => Some(out),
                    None => return,
                },
                None if unacked.len() < pending => queue.try_recv(),
                None => None,
            };
            // Away from the channel, what we send would not reach the AP.
            let _scanning = self.scanning.lock_async().await;
            match out {
                Some(out) if out.kind == Kind::Data && self.aggregating().await => {
                    let mut fresh: Vec<Vec<u8>> = self.finish(out).map(|out| out.frame).into_iter().collect();
                    while unacked.len() + fresh.len() < pending
                        && let Some(next) = queue.try_recv()
                    {
                        if next.kind != Kind::Data {
                            waiting = Some(next);
                            break;
                        }
                        fresh.extend(self.finish(next).map(|next| next.frame));
                    }
                    self.aggregate(fresh, &mut unacked).await;
                }
                Some(out) => match self.finish(out) {
                    Some(out) => self.transmit_one(out).await,
                    None => {
                        self.eapol_sent.store(self.eapol_queued.load(Ordering::Acquire), Ordering::Release);
                        self.eapol_progress.signal(());
                    }
                },
                None => self.aggregate(Vec::new(), &mut unacked).await,
            }
            if self.blocked.swap(false, Ordering::AcqRel)
                && let Some(frames) = self.frames.get()
            {
                frames.transmit_ready();
            }
        }
    }

    /// `None` once the link is gone.
    fn finish(&self, mut out: Outgoing) -> Option<Outgoing> {
        let Some(unsent) = out.unsent.take() else { return Some(out) };
        let mut link = self.link.lock();
        let l = link.as_mut()?;
        let seq = if frame::is_qos_data(frame::kind(&out.frame)) { l.next_tid_seq() } else { self.next_seq() };
        out.frame[22..24].copy_from_slice(&(seq << 4).to_le_bytes());
        if unsent.protect {
            out.frame = l.protect(core::mem::take(&mut out.frame), unsent.header_len);
        }
        Some(out)
    }

    async fn transmit_one(&self, out: Outgoing) {
        let attempts = self.link.lock().as_ref().map(|l| match out.kind {
            Kind::Data => l.attempts().to_vec(),
            _ => once(l.basic).to_vec(),
        });
        let Some(attempts) = attempts else { return };
        let delivery = self.send(&out.frame, &attempts).await;
        let mut link = self.link.lock();
        match out.kind {
            Kind::Eapol => {
                self.eapol_sent.fetch_add(1, Ordering::AcqRel);
                self.eapol_progress.signal(());
            }
            Kind::Data => match (link.as_mut(), delivery) {
                (Some(l), Ok(Delivery::Acked { .. })) => l.rate_up(1),
                (Some(l), Ok(Delivery::NotAcked)) => l.rate_down(),
                _ => {}
            },
            Kind::AddbaResponse(tid) => {
                if !matches!(delivery, Ok(Delivery::Acked { .. }))
                    && let Some(l) = link.as_mut()
                    && l.rx_block_acks[usize::from(tid)].take().is_some()
                {
                    self.mac.remove_rx_block_ack(l.bss.bssid, tid);
                }
            }
            Kind::Management => {}
        }
    }

    /// Sends what waits for an acknowledgement under our agreement, then
    /// `fresh`, in A-MPDUs; keeps in `unacked` what is to be sent again.
    async fn aggregate(&self, fresh: Vec<Vec<u8>>, unacked: &mut Vec<(Vec<u8>, u8)>) {
        let mut queue: Vec<(Vec<u8>, u8)> = unacked.drain(..).chain(fresh.into_iter().map(|f| (f, 0))).collect();
        if queue.is_empty() {
            return;
        }
        let setting = self.link.lock().as_ref().and_then(|l| match (l.tx_block_ack, l.ht, l.data_rate()) {
            (TxBlockAck::Running { window }, Some(ht), rate @ (Rate::Ht { .. } | Rate::He { .. })) => {
                Some((window, ht, rate, l.bss.bssid, l.robust_rate()))
            }
            _ => None,
        });
        let Some((window, ht, rate, bssid, robust)) = setting else {
            for (frame, _) in queue {
                self.transmit_one(Outgoing { frame, kind: Kind::Data, unsent: None }).await;
            }
            return;
        };
        let first = seq_of(&queue[0].0);
        let mut bytes = 0;
        let count = queue
            .iter()
            .take_while(|(f, _)| {
                bytes += f.len() as u32 + 8;
                block_ack::distance(first, seq_of(f)) < window && bytes <= ht.max_ampdu
            })
            .count()
            .max(1);
        let later = queue.split_off(count);
        let frames: Vec<&[u8]> = queue.iter().map(|(f, _)| f.as_slice()).collect();
        let result = self.send_aggregate(&frames, rate, ht.spacing).await;
        drop(frames);
        let (sent, mut answer) = match result {
            Ok(aggregated) => (aggregated.sent, aggregated.block_ack),
            Err(error) => {
                devkit::warn!("wifi: A-MPDU: {error:?}");
                unacked.extend(queue);
                unacked.extend(later);
                sleep(RETRY).await;
                return;
            }
        };
        if sent > 0 && answer.is_none() {
            let bar = frame::block_ack_request(self.own(), bssid, 0, first);
            if let Ok(Delivery::BlockAcked(ba)) = self.send(&bar, &once(robust)).await {
                answer = Some(ba);
            }
        }
        let acked = queue[..sent].iter().filter(|(f, _)| answer.is_some_and(|ba| block_ack::acknowledges(ba.start, ba.bitmap, seq_of(f)))).count();
        let mut dropped = false;
        for (i, (mut frame, tries)) in queue.into_iter().enumerate() {
            if i >= sent {
                unacked.push((frame, tries));
                continue;
            }
            if answer.is_some_and(|ba: BlockAck| block_ack::acknowledges(ba.start, ba.bitmap, seq_of(&frame))) {
                continue;
            }
            if tries + 1 >= AGGREGATE_TRIES {
                dropped = true;
                continue;
            }
            frame[1] |= 0x08;
            unacked.push((frame, tries + 1));
        }
        unacked.extend(later);
        if dropped {
            let start = match unacked.first() {
                Some((f, _)) => seq_of(f),
                None => self.link.lock().as_ref().map_or(0, |l| l.tid_seq),
            };
            let bar = frame::block_ack_request(self.own(), bssid, 0, start);
            let _ = self.send(&bar, &once(robust)).await;
        }
        if let Some(l) = self.link.lock().as_mut()
            && sent > 0
        {
            if acked * 100 < sent * AGGREGATE_RATE_DOWN {
                l.rate_down();
            } else {
                l.rate_up(acked as u32);
            }
        }
    }

    async fn receive_task(self: Arc<Self>) {
        loop {
            let deadline = self.link.lock().as_ref().and_then(|l| {
                l.rx_block_acks.iter().flatten().filter_map(|r| r.deadline(block_ack::RX_AGE)).min()
            });
            let wait = deadline.map_or(WATCH, |d| d.duration_since(Instant::now()).min(WATCH));
            if let Ok(received) = timeout(wait, self.mac.receive()).await
                && self.handle(received)
            {
                self.settle().await;
            }
            self.expire();
            let lost = self.link.lock().as_ref().is_some_and(|l| l.connected && l.last_beacon.elapsed() > BEACON_LOSS);
            if lost {
                if let Some(l) = self.link.lock().take() {
                    self.forget(&l);
                }
                self.set_up(false);
                self.mac.set_filter(Filter::Off);
                self.report(DisconnectReason::Lost);
            }
        }
    }

    fn forget(&self, l: &Link) {
        self.last_scan.lock().clear();
        self.neighbors.lock().clear();
        if l.he.is_some() {
            self.mac.set_he(None);
        }
        for (tid, agreement) in l.rx_block_acks.iter().enumerate() {
            if agreement.is_some() {
                self.mac.remove_rx_block_ack(l.bss.bssid, tid as u8);
            }
        }
        if l.hw_pairwise {
            self.mac.remove_key(l.bss.bssid, 0, false);
        }
        for (key_id, &installed) in l.hw_groups.iter().enumerate() {
            if installed {
                self.mac.remove_key(l.bss.bssid, key_id as u8, true);
            }
        }
    }

    fn hw_key(&self, peer: [u8; 6], key_id: u8, group: bool, cipher: Cipher, key: &[u8]) -> bool {
        let cipher = hw_cipher(cipher);
        self.mac.capabilities().ciphers.contains(&cipher) && self.mac.add_key(peer, key_id, group, cipher, key).is_ok()
    }

    /// Returns whether the channel is to be tuned again.
    fn handle(&self, received: Received) -> bool {
        let f = &received.frame;
        match frame::kind(f) {
            frame::BEACON | frame::PROBE_RESPONSE => return self.on_beacon(&received),
            frame::AUTH | frame::ASSOC_RESPONSE | frame::REASSOC_RESPONSE => self.to_inbox(f),
            frame::DEAUTH | frame::DISASSOC => self.on_leave(f, received.decrypted),
            frame::ACTION => self.on_action(f, received.decrypted),
            frame::DATA | frame::QOS_DATA => self.on_data(&received),
            frame::BLOCK_ACK_REQUEST => self.on_block_ack_request(f),
            _ => {}
        }
        false
    }

    fn expire(&self) {
        let mut out = Vec::new();
        {
            let mut link = self.link.lock();
            let Some(l) = link.as_mut() else { return };
            let now = Instant::now();
            for tid in 0..l.rx_block_acks.len() {
                let released = match l.rx_block_acks[tid].as_mut() {
                    Some(reorder) => reorder.expire(now, block_ack::RX_AGE),
                    None => continue,
                };
                for plain in released {
                    self.pass_on(l, plain, &mut out);
                }
            }
        }
        self.deliver(out);
    }

    fn deliver(&self, frames: Vec<Vec<u8>>) {
        if let Some(netif) = self.frames.get() {
            for eth in frames {
                netif.deliver(Frame::from(eth.into_boxed_slice()));
            }
        }
    }

    fn on_block_ack_request(&self, f: &[u8]) {
        let Some((transmitter, tid, start)) = frame::parse_block_ack_request(f) else { return };
        let mut out = Vec::new();
        {
            let mut link = self.link.lock();
            let Some(l) = link.as_mut().filter(|l| l.bss.bssid == transmitter) else { return };
            let released = match l.rx_block_acks.get_mut(usize::from(tid)).and_then(Option::as_mut) {
                Some(reorder) => reorder.move_to(start),
                None => return,
            };
            for plain in released {
                self.pass_on(l, plain, &mut out);
            }
        }
        self.deliver(out);
    }

    fn to_inbox(&self, f: &[u8]) {
        if frame::addr(f, 0) == Some(self.own())
            && let Some(inbox) = self.inbox.lock().as_ref()
        {
            let _ = inbox.try_send(f.to_vec());
        }
    }

    fn on_beacon(&self, received: &Received) -> bool {
        let f = &received.frame;
        if let Some(scan) = self.scan.lock().as_mut()
            && let Some(bss) = frame::parse_bss(f, received.rssi, received.channel)
        {
            match scan.iter_mut().find(|b| b.bssid == bss.bssid) {
                Some(seen) => {
                    let rssi = seen.rssi.max(bss.rssi);
                    if seen.is_hidden() || frame::kind(f) == frame::PROBE_RESPONSE {
                        *seen = bss;
                    }
                    seen.rssi = rssi;
                }
                None => scan.push(bss),
            }
        }
        if let Some(l) = self.link.lock().as_mut()
            && frame::addr(f, 1) == Some(l.bss.bssid)
        {
            l.last_beacon = Instant::now();
            l.rssi = received.rssi;
            if frame::kind(f) == frame::BEACON
                && let Some((tsf, interval)) = frame::beacon_timing(f)
                && let Some(tim) = frame::tim(f, l.aid)
            {
                l.timing = Some(Timing {
                    tsf,
                    at: received.at,
                    interval,
                    dtim_count: tim.dtim_count,
                    dtim_period: tim.dtim_period,
                });
                if l.connected {
                    self.tim.signal(tim);
                }
            }
            if l.connected
                && let Some(ht) = l.ht.filter(|ht| ht.wide)
                && let Some(offered) = frame::ht_secondary(f)
            {
                let secondary =
                    if regulatory::allows_40(self.rules(Some(&l.bss)), l.bss.channel, offered) { offered } else { Secondary::None };
                if secondary != ht.secondary {
                    let width = if secondary == Secondary::None { Width::Mhz20 } else { Width::Mhz40 };
                    l.ht = Some(HtLink { secondary, width, ..ht });
                    l.set_ladder();
                    return true;
                }
            }
            if l.connected
                && let Some(he) = l.he.as_mut()
                && let Some(operation) = frame::he_operation(f)
                && operation != he.operation
            {
                he.operation = operation;
                self.mac.set_he(Some(he_link(l.aid, he)));
            }
        }
        false
    }

    /// A robust management frame from the AP as sent, or after its protection
    /// is checked, or `None` if it is to be ignored.
    fn robust(&self, l: &mut Link, f: &[u8], decrypted: bool) -> Option<Vec<u8>> {
        if frame::addr(f, 1) != Some(l.bss.bssid) {
            return None;
        }
        let a1 = frame::addr(f, 0)?;
        if !frame::is_group(&a1) && a1 != self.own() {
            return None;
        }
        if !l.pmf() || l.pairwise.is_none() {
            return Some(f.to_vec());
        }
        if frame::is_group(&a1) {
            let (igtk, ipn) = l.igtk.as_mut()?;
            let received = frame::bip_verify(igtk, f)?;
            let le = |v: &[u8; 6]| [v[5], v[4], v[3], v[2], v[1], v[0]];
            if le(&received) <= le(ipn) {
                return None;
            }
            *ipn = received;
            return Some(f.to_vec());
        }
        if frame::flags(f) & frame::PROTECTED == 0 {
            return None;
        }
        l.unprotect(f, frame::HEADER, decrypted)
    }

    fn on_leave(&self, f: &[u8], decrypted: bool) {
        let mut link = self.link.lock();
        let Some(l) = link.as_mut() else {
            drop(link);
            self.to_inbox(f);
            return;
        };
        let Some(plain) = self.robust(l, f, decrypted) else { return };
        let reason = frame::reason(&plain).unwrap_or(0);
        if !l.connected {
            let failed = l.handshake.is_some() || matches!(reason, REASON_4WAY_TIMEOUT | REASON_PREV_AUTH_INVALID);
            drop(link);
            self.outcome.signal(Some(if failed { DisconnectReason::AuthFailed } else { DisconnectReason::Other(reason) }));
            return;
        }
        if let Some(l) = link.take() {
            self.forget(&l);
        }
        drop(link);
        self.set_up(false);
        self.mac.set_filter(Filter::Off);
        self.report(DisconnectReason::Other(reason));
    }

    fn on_action(&self, f: &[u8], decrypted: bool) {
        let mut link = self.link.lock();
        let Some(l) = link.as_mut() else { return };
        let Some(plain) = self.robust(l, f, decrypted) else { return };
        let body = &plain[frame::HEADER..];
        let field = |i: usize| body.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
        match (body.first().copied(), body.get(1).copied()) {
            (Some(frame::ACTION_SA_QUERY), Some(0)) if body.len() >= 4 => {
                let mut reply = frame::header(frame::ACTION, 0, l.bss.bssid, self.own(), l.bss.bssid, self.next_seq());
                reply.extend_from_slice(&[frame::ACTION_SA_QUERY, 1, body[2], body[3]]);
                let reply = if l.pmf() { l.protect(reply, frame::HEADER) } else { reply };
                let _ = self.queue.try_send(Outgoing { frame: reply, kind: Kind::Management, unsent: None });
            }
            (Some(frame::ACTION_BLOCK_ACK), Some(frame::ADDBA_REQUEST)) => {
                let (Some(parameters), Some(start)) = (field(3), field(7)) else { return };
                self.on_addba_request(l, body[2], parameters, start >> 4);
            }
            (Some(frame::ACTION_BLOCK_ACK), Some(frame::ADDBA_RESPONSE)) => {
                let (Some(status), Some(parameters)) = (field(3), field(5)) else { return };
                let (tid, buffer) = frame::parse_block_ack_parameters(parameters);
                if tid == 0
                    && matches!(l.tx_block_ack, TxBlockAck::Requested { token, .. } if token == body[2])
                {
                    l.tx_block_ack = if status == frame::STATUS_SUCCESS {
                        TxBlockAck::Running { window: if buffer == 0 { block_ack::WINDOW } else { buffer.min(block_ack::WINDOW) } }
                    } else {
                        TxBlockAck::Refused
                    };
                }
            }
            (Some(frame::ACTION_BLOCK_ACK), Some(frame::DELBA)) => {
                let Some(parameters) = field(2) else { return };
                let tid = (parameters >> 12) as u8;
                let initiator = parameters & 1 << 11 != 0;
                if !initiator && tid == 0 {
                    l.tx_block_ack = TxBlockAck::Idle;
                } else if initiator && l.rx_block_acks.get_mut(usize::from(tid)).and_then(Option::take).is_some() {
                    self.mac.remove_rx_block_ack(l.bss.bssid, tid);
                }
            }
            (Some(frame::ACTION_RADIO_MEASUREMENT), Some(frame::MEASUREMENT_REQUEST)) if l.connected => {
                let (Some(&dialog), Some(requests)) = (body.get(2), body.get(5..)) else { return };
                let _ = self.requests.try_send(Request::Measurement { dialog, requests: requests.to_vec() });
            }
            (Some(frame::ACTION_RADIO_MEASUREMENT), Some(frame::NEIGHBOR_RESPONSE)) => {
                *self.neighbors.lock() = frame::neighbors(body.get(3..).unwrap_or_default());
                self.neighbor_reply.signal(());
            }
            (Some(frame::ACTION_WNM), Some(frame::BTM_REQUEST)) if l.connected => {
                if let Some(request) = frame::parse_btm_request(body) {
                    let _ = self.requests.try_send(Request::Btm(request));
                }
            }
            _ => {}
        }
    }

    fn on_addba_request(&self, l: &mut Link, token: u8, parameters: u16, start: u16) {
        let (tid, buffer) = frame::parse_block_ack_parameters(parameters);
        let slot = usize::from(tid);
        let buffer = if buffer == 0 { block_ack::RX_WINDOW } else { buffer.min(block_ack::RX_WINDOW) };
        let agreed = slot < l.rx_block_acks.len()
            && l.connected
            && l.ht.is_some()
            && self.mac.add_rx_block_ack(l.bss.bssid, tid, start).is_ok();
        let status = if agreed { frame::STATUS_SUCCESS } else { frame::STATUS_DECLINED };
        if agreed {
            l.rx_block_acks[slot] = Some(Reorder::new(start, buffer));
        }
        let body = frame::block_ack_action(frame::ADDBA_RESPONSE, token, &[status, frame::block_ack_parameters(tid, buffer), 0]);
        let response = self.management(l, &body);
        let kind = if agreed { Kind::AddbaResponse(tid) } else { Kind::Management };
        if self.queue.try_send(Outgoing { frame: response, kind, unsent: None }).is_err() && agreed {
            l.rx_block_acks[slot] = None;
            self.mac.remove_rx_block_ack(l.bss.bssid, tid);
        }
    }

    fn on_data(&self, received: &Received) {
        let mut out = Vec::new();
        self.take_data(received, &mut out);
        self.deliver(out);
    }

    fn take_data(&self, received: &Received, out: &mut Vec<Vec<u8>>) {
        let f = &received.frame;
        let own = self.own();
        let mut link = self.link.lock();
        let Some(l) = link.as_mut() else { return };
        if frame::flags(f) & (frame::TO_DS | frame::FROM_DS) != frame::FROM_DS || frame::addr(f, 1) != Some(l.bss.bssid) {
            return;
        }
        let Some(a1) = frame::addr(f, 0) else { return };
        if l.connected && frame::is_group(&a1) {
            if frame::flags(f) & frame::MORE_DATA != 0 {
                l.awake_until = l.awake_until.max(Instant::now() + GROUP_WAIT);
            } else if l.dozing {
                l.awake_until = l.awake_until.min(Instant::now() + DOZE_DELAY);
                self.power.signal(());
            }
        }
        if frame::is_group(&a1) && frame::addr(f, 2) == Some(own) || !frame::is_group(&a1) && a1 != own {
            return;
        }
        if l.connected && !frame::is_group(&a1) {
            self.active(l, false);
        }
        let header_len = frame::data_header_len(f);
        let qos = frame::kind(f) & 0x80 != 0;
        let group = frame::is_group(&a1);
        let plain = match frame::flags(f) & frame::PROTECTED != 0 {
            true if group => match l.unprotect(f, header_len, received.decrypted) {
                Some(plain) => Plain { frame: plain, header_len, pn: None, protected: true },
                None => return,
            },
            true => match l.decrypt(f, header_len, received.decrypted) {
                Some(plain) => plain,
                None => return,
            },
            false => Plain { frame: f.to_vec(), header_len, pn: None, protected: false },
        };
        let tid = if qos { usize::from(f[header_len - 2] & frame::QOS_TID) } else { 0 };
        match l.rx_block_acks.get_mut(tid).and_then(Option::as_mut) {
            Some(reorder) if qos && !group => {
                for plain in reorder.receive(seq_of(f), Instant::now(), plain, received.aggregated) {
                    self.pass_on(l, plain, out);
                }
            }
            _ => self.pass_on(l, plain, out),
        }
    }

    /// Data in order: what goes to the network interface goes to `out`.
    fn pass_on(&self, l: &mut Link, plain: Plain, out: &mut Vec<Vec<u8>>) {
        if !l.accept(&plain) {
            return;
        }
        let f = &plain.frame;
        let header_len = plain.header_len;
        let passes = l.connected && (plain.protected || l.network.is_none());
        if frame::kind(f) & 0x80 != 0 && f.get(header_len - 2).is_some_and(|qos| qos & frame::QOS_AMSDU != 0) {
            if passes {
                for (destination, source, msdu) in frame::msdus(&f[header_len..]) {
                    if let Some((ethertype, payload)) = frame::payload(msdu, 0)
                        && ethertype != frame::ETHERTYPE_EAPOL
                    {
                        out.push(frame::ethernet(destination, source, ethertype, payload));
                    }
                }
            }
            return;
        }
        let Some((ethertype, payload)) = frame::payload(f, header_len) else { return };
        if ethertype == frame::ETHERTYPE_EAPOL {
            self.on_eapol(l, payload);
            return;
        }
        if passes && let Some(eth) = frame::to_ethernet(f, ethertype, payload) {
            out.push(eth);
        }
    }

    fn on_eapol(&self, l: &mut Link, pdu: &[u8]) {
        let mut rng = self.rng();
        let Some(handshake) = l.handshake.as_mut() else { return };
        let actions = match handshake.receive(pdu, &mut rng) {
            Ok(actions) => actions,
            Err(error) => {
                devkit::debug!("EAPOL: {error:?}");
                return;
            }
        };
        for action in actions {
            match action {
                Action::Send(pdu) => {
                    let mut f = frame::data_header(self.own(), l.bss.bssid, l.bss.bssid, 0, l.qos);
                    let header_len = f.len();
                    frame::llc(&mut f, frame::ETHERTYPE_EAPOL);
                    f.extend_from_slice(&pdu);
                    let unsent = Some(Unsent { header_len, protect: l.pairwise.is_some() });
                    self.eapol_queued.fetch_add(1, Ordering::AcqRel);
                    if self.queue.try_send(Outgoing { frame: f, kind: Kind::Eapol, unsent }).is_err() {
                        self.eapol_queued.fetch_sub(1, Ordering::AcqRel);
                        devkit::warn!("EAPOL: queue full");
                    }
                }
                Action::InstallPairwise { cipher, key } => {
                    l.hw_pairwise = self.hw_key(l.bss.bssid, 0, false, cipher, &key);
                    l.pairwise = Some((cipher, key));
                    l.rx_pn = [None; REPLAY_COUNTERS];
                    l.tx_pn = 0;
                }
                Action::InstallGroup { cipher, index, key, rsc, .. } => {
                    if let Some(slot) = l.groups.get_mut(usize::from(index)) {
                        l.hw_groups[usize::from(index)] = self.hw_key(l.bss.bssid, index, true, cipher, &key);
                        *slot = Some(GroupKey { cipher, key, next_pn: [rsc[5], rsc[4], rsc[3], rsc[2], rsc[1], rsc[0]] });
                    }
                }
                Action::InstallIgtk { key, ipn, .. } => l.igtk = Some((key, ipn)),
                Action::Complete => self.outcome.signal(None),
            }
        }
    }
}

enum Joining {
    Failed(DisconnectReason),
    Error(wifi::Error),
}

impl From<wifi::Error> for Joining {
    fn from(error: wifi::Error) -> Self {
        Self::Error(error)
    }
}

pub(crate) fn boxed<'a, T>(future: impl core::future::Future<Output = T> + Send + 'a) -> wifi::BoxFuture<'a, T> {
    Box::pin(future)
}
