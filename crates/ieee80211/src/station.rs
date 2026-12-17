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
use devkit::device::wireless::wifi::{self, Auth, Country, DisconnectReason, Events, PowerSave, ScanRecord, StationConfig};
use devkit::executor::{Spawner, sleep, timeout};
use devkit::thread;
use devkit::hal::wlan::{Delivery, Filter, Mac, Rate, Received};
use devkit::sync::{Mutex, OnceLock, Receiver, Sender, Signal, channel};
use devkit::time::{Duration, Instant};
use devkit_supplicant::{Action, Akm, Cipher, Handshake, Network, Proto, Sae, SaeCommit, ccmp};

use crate::frame::{self, Bss};
use crate::regulatory::{self, Rules};
use crate::tkip;

const CHANNELS: core::ops::RangeInclusive<u8> = 1..=13;
const DWELL: Duration = Duration::from_millis(120);
const REPLY_WAIT: Duration = Duration::from_millis(500);
const TRIES: usize = 3;
const HANDSHAKE_WAIT: Duration = Duration::from_secs(10);
const EAPOL_SENT_WAIT: Duration = Duration::from_secs(1);
const KEY_INSTALL_WAIT: Duration = Duration::from_millis(100);
const BEACON_LOSS: Duration = Duration::from_secs(10);
const WATCH: Duration = Duration::from_secs(1);
const QUEUE: usize = 16;
const THREAD_STACK: usize = devkit_config::ieee80211::STACK_SIZE as usize;
const RETRIES: u8 = 7;
const RATE_UP_AFTER: u32 = 20;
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
const FIRST_DATA_RATE: Rate = Rate::Mbps24;
const STATUS_SAE_TOKEN: u16 = 76;
const REASON_LEAVING: u16 = 3;
const REASON_PREV_AUTH_INVALID: u16 = 2;
const REASON_4WAY_TIMEOUT: u16 = 15;

struct Outgoing {
    frame: Vec<u8>,
    data: bool,
    eapol: bool,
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
    /// Of each TID, then of frames without QoS.
    rx_pn: [Option<[u8; 6]>; 17],
    tx_pn: u64,
    groups: [Option<GroupKey>; 4],
    igtk: Option<([u8; 16], [u8; 6])>,
    rates: Vec<Rate>,
    rate: usize,
    basic: Rate,
    acked: u32,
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
        match cipher {
            Cipher::Ccmp => ccmp::encrypt(key[..16].try_into().unwrap_or(&[0; 16]), &frame, header_len, pn, 0),
            Cipher::Tkip => tkip::encrypt(&key, &frame, header_len, pn),
        }
    }

    fn unprotect(&mut self, frame: &[u8], header_len: usize) -> Option<Vec<u8>> {
        let key_id = frame.get(header_len + 3)? >> 6;
        let group = frame::is_group(&frame::addr(frame, 0)?);
        if group {
            let key = self.groups.get_mut(usize::from(key_id))?.as_mut()?;
            let (plain, pn) = decrypt(key.cipher, &key.key, frame, header_len, false)?;
            if pn < key.next_pn {
                return None;
            }
            key.next_pn = increment(pn);
            return Some(plain);
        }
        let (cipher, key) = self.pairwise.as_ref()?;
        let (plain, pn) = decrypt(*cipher, key, frame, header_len, true)?;
        let counter = if frame::kind(frame) & 0x80 != 0 { usize::from(frame[header_len - 2] & 0x0f) } else { 16 };
        if self.rx_pn[counter].is_some_and(|last| pn <= last) {
            return None;
        }
        self.rx_pn[counter] = Some(pn);
        Some(plain)
    }

    fn data_rate(&self) -> Rate {
        self.rates.get(self.rate).copied().unwrap_or(self.basic)
    }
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
    started: AtomicBool,
    blocked: AtomicBool,
    asleep: AtomicBool,
    /// Operations under way, during which the radio stays awake.
    busy: AtomicU32,
    power: Signal<()>,
    tim: Signal<frame::Tim>,
}

impl<M: Mac> Inner<M> {
    pub fn new(mac: M, random: fn(&mut [u8])) -> Arc<Self> {
        let (queue, queue_rx) = channel(QUEUE);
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
            started: AtomicBool::new(false),
            blocked: AtomicBool::new(false),
            asleep: AtomicBool::new(false),
            busy: AtomicU32::new(0),
            power: Signal::new(),
            tim: Signal::new(),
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
                let Some(queue_rx) = self.queue_rx.lock().take() else {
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
                *self.worker.lock() = Some(worker.clone());
                worker
            }
        };
        let inner = self.clone();
        self.busy.fetch_add(1, Ordering::AcqRel);
        // Made there, not here: the future of a scan or a join is large, and
        // it would be moved through the caller's stack.
        let result = worker.spawn(async move { Box::pin(work(inner)).await }).await;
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
        matches!(self.send(&null, rate).await, Ok(Delivery::Acked { .. }))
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

    pub fn rssi(&self) -> wifi::Result<i8> {
        self.link.lock().as_ref().filter(|l| l.connected).map(|l| l.rssi).ok_or(wifi::Error::NotConnected)
    }

    /// Wakes the radio for it. A frame without the Power Management bit tells
    /// the AP that we are awake. Without QoS, a station that dozes sends with
    /// the bit and keeps dozing.
    async fn send(&self, frame: &[u8], rate: Rate) -> wifi::Result<Delivery> {
        let (delivery, dozing) = {
            let _radio = self.radio.lock_async().await;
            self.wake(true).await;
            if self.keeps_dozing(frame) {
                let mut f = frame.to_vec();
                f[1] |= frame::POWER_MANAGEMENT;
                (self.mac.transmit(&f, rate, RETRIES).await?, true)
            } else {
                (self.mac.transmit(frame, rate, RETRIES).await?, false)
            }
        };
        if let Some(l) = self.link.lock().as_mut().filter(|l| l.connected) {
            // Some APs check on a station in power save only right after a
            // frame that leaves it there, so data does not put that off.
            if matches!(delivery, Delivery::Acked { .. })
                && matches!(frame::kind(frame), frame::DATA | frame::QOS_DATA)
                && *self.power_save.lock() == PowerSave::None
            {
                l.keep_alive = Instant::now() + KEEP_ALIVE;
            }
            if dozing {
                l.listen_until = Instant::now() + LISTEN_AFTER_SEND;
                self.power.signal(());
            } else if frame::flags(frame) & frame::POWER_MANAGEMENT == 0 {
                self.active(l, true);
            }
        }
        Ok(delivery)
    }

    fn keeps_dozing(&self, frame: &[u8]) -> bool {
        !matches!(frame::kind(frame), frame::NULL | frame::QOS_NULL)
            && *self.power_save.lock() != PowerSave::None
            && self.link.lock().as_ref().is_some_and(|l| l.connected && !l.qos && l.dozing)
    }

    async fn settle(&self) {
        let bss = self.link.lock().as_ref().map(|l| (l.bss.channel, l.bss.bssid));
        match bss {
            Some((channel, bssid)) => {
                let _ = self.mac.set_channel(channel).await;
                self.mac.set_filter(Filter::Bss(bssid));
            }
            None => self.mac.set_filter(Filter::Off),
        }
    }

    async fn scan_bss(&self, ssid: &[u8]) -> wifi::Result<Vec<Bss>> {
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
            for channel in CHANNELS {
                let active = channel <= rules.last;
                if !active && fixed {
                    continue;
                }
                self.mac.set_channel(channel).await?;
                self.mac.set_filter(Filter::Scan);
                if active {
                    let probe = frame::probe_request(own, ssid, self.next_seq());
                    let _ = self.send(&probe, Rate::Mbps1).await;
                }
                sleep(DWELL).await;
            }
            Ok(())
        }
        .await;
        let found = self.scan.lock().take().unwrap_or_default();
        self.settle().await;
        result.map(|()| found)
    }

    pub async fn scan(&self) -> wifi::Result<Vec<ScanRecord>> {
        let found = self.scan_bss(&[]).await?;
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
                // session that the AP still holds for us.
                let ends = matches!(frame::kind(&reply), frame::DEAUTH | frame::DISASSOC) && kind != frame::AUTH;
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
        let found = self.scan_bss(config.ssid).await?;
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
        match self.join(config, bss, network).await {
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
        *self.link.lock() = None;
        self.mac.set_filter(Filter::Off);
    }

    async fn join(&self, config: &StationConfig<'_>, bss: Bss, network: Option<Network>) -> Result<(), Joining> {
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
            pmk = Some(devkit_supplicant::psk(password, &bss.ssid).map_err(|_| Joining::Failed(DisconnectReason::AuthFailed))?);
        }
        let (rates, basic) = bss.common_rates();
        {
            let _radio = self.radio.lock_async().await;
            self.wake(true).await;
        }
        self.mac.set_channel(bss.channel).await.map_err(|e| Joining::Error(e.into()))?;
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
        let request = frame::assoc_request(own, &bss, self.next_seq(), &security);
        let mut associated = false;
        let mut aid = 0;
        for _ in 0..TRIES {
            self.send(&request, basic).await.map_err(Joining::Error)?;
            let Some(reply) = self.reply(&inbox, frame::ASSOC_RESPONSE).await else { continue };
            if frame::kind(&reply) != frame::ASSOC_RESPONSE {
                devkit::warn!("wifi: assoc answered by {:02x} {:?}", frame::kind(&reply), frame::reason(&reply));
                return Err(Joining::Failed(DisconnectReason::Other(frame::reason(&reply).unwrap_or(0))));
            }
            match frame::parse_assoc_response(&reply) {
                Some((0, id)) => {
                    associated = true;
                    aid = id;
                    break;
                }
                Some((status, _)) => return Err(Joining::Failed(DisconnectReason::Other(status))),
                None => {}
            }
        }
        *self.inbox.lock() = None;
        if !associated {
            return Err(Joining::Failed(DisconnectReason::Lost));
        }
        let first = rates.iter().rposition(|r| r.units() <= FIRST_DATA_RATE.units()).unwrap_or(0);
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
        *self.link.lock() = Some(Link {
            bss,
            connected: false,
            network,
            handshake,
            pairwise: None,
            rx_pn: [None; 17],
            tx_pn: 0,
            groups: [None, None, None, None],
            igtk: None,
            rates,
            rate: first,
            basic,
            acked: 0,
            last_beacon: Instant::now(),
            rssi,
            aid,
            timing: None,
            dozing: false,
            awake_until: Instant::now() + ACTIVE,
            qos,
            listen_until: Instant::now(),
            keep_alive: Instant::now() + KEEP_ALIVE,
        });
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
        self.set_up(true);
        if let Some(events) = self.events.get() {
            events.connected(bssid, channel);
        }
        Ok(())
    }

    async fn open_auth(&self, inbox: &Receiver<Vec<u8>>, bssid: [u8; 6], rate: Rate) -> Result<(), Joining> {
        let request = frame::auth(self.own(), bssid, self.next_seq(), frame::AUTH_OPEN, 1, 0, &[]);
        for _ in 0..TRIES {
            self.send(&request, rate).await.map_err(Joining::Error)?;
            let Some(reply) = self.reply(inbox, frame::AUTH).await else { continue };
            match frame::parse_auth(&reply) {
                Some((frame::AUTH_OPEN, 2, 0, _)) => return Ok(()),
                Some((_, _, status, _)) => return Err(Joining::Failed(DisconnectReason::Other(status))),
                None => {}
            }
        }
        Err(Joining::Failed(DisconnectReason::Lost))
    }

    async fn sae(&self, inbox: &Receiver<Vec<u8>>, password: &[u8], bss: &Bss, rate: Rate, h2e: bool) -> Result<[u8; 32], Joining> {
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
            (f, l.basic)
        };
        self.set_up(false);
        let _ = self.send(&deauth.0, deauth.1).await;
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
        let mut f = frame::data_header(own, l.bss.bssid, destination, self.next_seq(), l.qos);
        let header_len = f.len();
        frame::llc(&mut f, ethertype);
        f.extend_from_slice(&eth[14..]);
        let f = l.protect(f, header_len);
        drop(link);
        self.queue.try_send(Outgoing { frame: f, data: true, eapol: false }).map_err(|_| {
            self.blocked.store(true, Ordering::Release);
            TransmitError::Busy
        })
    }

    async fn transmit_task(self: Arc<Self>, queue: Receiver<Outgoing>) {
        while let Some(out) = queue.recv_async().await {
            let rate = self.link.lock().as_ref().map(|l| if out.data { l.data_rate() } else { l.basic });
            let Some(rate) = rate else { continue };
            let delivery = self.send(&out.frame, rate).await;
            if out.eapol {
                self.eapol_sent.fetch_add(1, Ordering::AcqRel);
                self.eapol_progress.signal(());
            }
            if out.data
                && let Some(l) = self.link.lock().as_mut()
            {
                match delivery {
                    Ok(Delivery::Acked { .. }) => {
                        l.acked += 1;
                        if l.acked >= RATE_UP_AFTER && l.rate + 1 < l.rates.len() {
                            l.rate += 1;
                            l.acked = 0;
                        }
                    }
                    Ok(Delivery::NotAcked) => {
                        l.acked = 0;
                        l.rate = l.rate.saturating_sub(1);
                    }
                    _ => {}
                }
            }
            if self.blocked.swap(false, Ordering::AcqRel)
                && let Some(frames) = self.frames.get()
            {
                frames.transmit_ready();
            }
        }
    }

    async fn receive_task(self: Arc<Self>) {
        loop {
            if let Ok(received) = timeout(WATCH, self.mac.receive()).await {
                self.handle(received);
            }
            let lost = self.link.lock().as_ref().is_some_and(|l| l.connected && l.last_beacon.elapsed() > BEACON_LOSS);
            if lost {
                *self.link.lock() = None;
                self.set_up(false);
                self.mac.set_filter(Filter::Off);
                self.report(DisconnectReason::Lost);
            }
        }
    }

    fn handle(&self, received: Received) {
        let f = &received.frame;
        match frame::kind(f) {
            frame::BEACON | frame::PROBE_RESPONSE => self.on_beacon(&received),
            frame::AUTH | frame::ASSOC_RESPONSE => self.to_inbox(f),
            frame::DEAUTH | frame::DISASSOC => self.on_leave(f),
            frame::ACTION => self.on_action(f),
            frame::DATA | frame::QOS_DATA => self.on_data(f),
            _ => {}
        }
    }

    fn to_inbox(&self, f: &[u8]) {
        if frame::addr(f, 0) == Some(self.own())
            && let Some(inbox) = self.inbox.lock().as_ref()
        {
            let _ = inbox.try_send(f.to_vec());
        }
    }

    fn on_beacon(&self, received: &Received) {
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
        }
    }

    /// A robust management frame from the AP as sent, or after its protection
    /// is checked, or `None` if it is to be ignored.
    fn robust(&self, l: &mut Link, f: &[u8]) -> Option<Vec<u8>> {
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
        l.unprotect(f, frame::HEADER)
    }

    fn on_leave(&self, f: &[u8]) {
        let mut link = self.link.lock();
        let Some(l) = link.as_mut() else {
            drop(link);
            self.to_inbox(f);
            return;
        };
        let Some(plain) = self.robust(l, f) else { return };
        let reason = frame::reason(&plain).unwrap_or(0);
        if !l.connected {
            let failed = l.handshake.is_some() || matches!(reason, REASON_4WAY_TIMEOUT | REASON_PREV_AUTH_INVALID);
            drop(link);
            self.outcome.signal(Some(if failed { DisconnectReason::AuthFailed } else { DisconnectReason::Other(reason) }));
            return;
        }
        *link = None;
        drop(link);
        self.set_up(false);
        self.mac.set_filter(Filter::Off);
        self.report(DisconnectReason::Other(reason));
    }

    fn on_action(&self, f: &[u8]) {
        let mut link = self.link.lock();
        let Some(l) = link.as_mut() else { return };
        let Some(plain) = self.robust(l, f) else { return };
        let body = &plain[frame::HEADER..];
        if body.len() >= 4 && body[0] == frame::ACTION_SA_QUERY && body[1] == 0 {
            let mut reply = frame::header(frame::ACTION, 0, l.bss.bssid, self.own(), l.bss.bssid, self.next_seq());
            reply.extend_from_slice(&[frame::ACTION_SA_QUERY, 1, body[2], body[3]]);
            let reply = if l.pmf() { l.protect(reply, frame::HEADER) } else { reply };
            let _ = self.queue.try_send(Outgoing { frame: reply, data: false, eapol: false });
        }
    }

    fn on_data(&self, f: &[u8]) {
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
        if frame::kind(f) & 0x80 != 0 && f.get(header_len - 2).is_none_or(|qos| qos & frame::QOS_AMSDU != 0) {
            return;
        }
        let protected = frame::flags(f) & frame::PROTECTED != 0;
        let plain = if protected {
            match l.unprotect(f, header_len) {
                Some(plain) => plain,
                None => return,
            }
        } else {
            f.to_vec()
        };
        let Some((ethertype, payload)) = frame::payload(&plain, header_len) else { return };
        if ethertype == frame::ETHERTYPE_EAPOL {
            self.on_eapol(l, payload);
            return;
        }
        if !l.connected || !protected && l.network.is_some() {
            return;
        }
        let Some(eth) = frame::to_ethernet(&plain, ethertype, payload) else { return };
        drop(link);
        if let Some(frames) = self.frames.get() {
            frames.deliver(Frame::from(eth.into_boxed_slice()));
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
                    let mut f = frame::data_header(self.own(), l.bss.bssid, l.bss.bssid, self.next_seq(), l.qos);
                    let header_len = f.len();
                    frame::llc(&mut f, frame::ETHERTYPE_EAPOL);
                    f.extend_from_slice(&pdu);
                    let f = l.protect(f, header_len);
                    self.eapol_queued.fetch_add(1, Ordering::AcqRel);
                    if self.queue.try_send(Outgoing { frame: f, data: false, eapol: true }).is_err() {
                        self.eapol_queued.fetch_sub(1, Ordering::AcqRel);
                        devkit::warn!("EAPOL: queue full");
                    }
                }
                Action::InstallPairwise { cipher, key } => {
                    l.pairwise = Some((cipher, key));
                    l.rx_pn = [None; 17];
                    l.tx_pn = 0;
                }
                Action::InstallGroup { cipher, index, key, rsc, .. } => {
                    if let Some(slot) = l.groups.get_mut(usize::from(index)) {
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
