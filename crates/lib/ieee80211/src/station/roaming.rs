/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Moving to another AP of the network, and the radio measurements and BSS
 * transitions that the AP asks for: see README.md.
 */

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cmp::Reverse;
use core::sync::atomic::Ordering;

use devkit::device::wireless::wifi::{Auth, DisconnectReason, Roaming, StationConfig};
use devkit::executor::timeout;
use devkit::hal::wlan::{Delivery, Mac};
use devkit::sync::Receiver;
use devkit::time::{Duration, Instant};
use devkit_supplicant::{Akm, Network};

use super::{Inner, Link, REPLY_WAIT, Timing, once};
use crate::frame::{self, Bss, BtmRequest};

const CHECK: Duration = Duration::from_secs(1);
const LOWEST_RSSI: i16 = -100;
const QUERY_CANDIDATES: usize = 5;
/// Of the Measurement Report elements in one frame.
const REPORTS_MAX: usize = 1024;

pub(super) enum Request {
    Btm(BtmRequest),
    Measurement { dialog: u8, requests: Vec<u8> },
}

/// Of the network joined, to join its other APs.
pub(super) struct Credentials {
    ssid: Vec<u8>,
    password: Option<String>,
    /// Of WPA-PSK, derived once.
    pmk: Option<[u8; 32]>,
}

impl Credentials {
    pub fn new(config: &StationConfig<'_>) -> Self {
        let password = match config.auth {
            Auth::Open => None,
            Auth::Password(password) => Some(String::from(password)),
        };
        Self { ssid: config.ssid.to_vec(), password, pmk: None }
    }

    fn matches(&self, password: &[u8], ssid: &[u8]) -> bool {
        self.ssid == ssid && self.password.as_deref().map(str::as_bytes) == Some(password)
    }
}

/// Of the AP joined.
struct Watch {
    roaming: Roaming,
    bssid: [u8; 6],
    /// Smoothed.
    rssi: i16,
    /// Below this, the RSSI is low.
    threshold: Option<i16>,
    next_scan: Instant,
    next_neighbors: Instant,
    last_try: Instant,
    /// BSS Transition Management Queries sent since we last went by ourselves.
    queries: u8,
}

impl Watch {
    fn new(roaming: Roaming, bssid: [u8; 6], rssi: i8, now: Instant) -> Self {
        Self {
            roaming,
            bssid,
            rssi: rssi.into(),
            threshold: roaming.low_rssi.map(i16::from),
            next_scan: now + roaming.scan_interval,
            next_neighbors: now,
            last_try: now,
            queries: 0,
        }
    }

    fn may_query(&self) -> bool {
        self.queries <= self.roaming.assisted_retries
    }
}

/// The TSF of the AP now, as its last beacon tells.
fn tsf(timing: Option<Timing>) -> u64 {
    timing.map_or(0, |t| t.tsf + Instant::now().duration_since(t.at).as_micros() as u64)
}

impl<M: Mac> Inner<M> {
    pub(super) async fn roaming_task(self: Arc<Self>, requests: Receiver<Request>) {
        let mut watch = None;
        loop {
            let request = match timeout(CHECK, requests.recv_async()).await {
                Ok(Some(request)) => Some(request),
                Ok(None) => return,
                Err(_) => None,
            };
            let _operation = self.operation.lock_async().await;
            match request {
                Some(Request::Btm(request)) => self.on_btm_request(request, &mut watch).await,
                Some(Request::Measurement { dialog, requests }) => self.measure(dialog, &requests).await,
                None => self.check(&mut watch).await,
            }
        }
    }

    pub(super) fn psk(&self, password: &[u8], ssid: &[u8]) -> Option<[u8; 32]> {
        let cached = self.credentials.lock().as_ref().filter(|c| c.matches(password, ssid)).and_then(|c| c.pmk);
        if cached.is_some() {
            return cached;
        }
        let pmk = devkit_supplicant::psk(password, ssid).ok()?;
        if let Some(c) = self.credentials.lock().as_mut().filter(|c| c.matches(password, ssid)) {
            c.pmk = Some(pmk);
        }
        Some(pmk)
    }

    async fn check(&self, watch: &mut Option<Watch>) {
        let roaming = *self.roaming.lock();
        let link = self.link.lock().as_ref().filter(|l| l.connected).map(|l| (l.bss.bssid, l.rssi, l.roaming && l.bss.neighbor_reports));
        let (Some(roaming), Some((bssid, rssi, neighbor_reports))) = (roaming, link) else {
            *watch = None;
            return;
        };
        let now = Instant::now();
        if !watch.as_ref().is_some_and(|w| w.bssid == bssid && w.roaming == roaming) {
            *watch = Some(Watch::new(roaming, bssid, rssi, now));
        }
        let Some(w) = watch.as_mut() else { return };
        w.rssi = (w.rssi * 3 + i16::from(rssi)) / 4;
        if let Some(interval) = roaming.neighbor_reports
            && neighbor_reports
            && now >= w.next_neighbors
        {
            w.next_neighbors = now + interval;
            self.request_neighbors(false).await;
        }
        if now < w.last_try + roaming.backoff {
            return;
        }
        let mut trigger = None;
        if let Some(low) = roaming.low_rssi.map(i16::from) {
            if w.rssi > low {
                w.threshold = Some(low);
            } else if let Some(threshold) = w.threshold
                && w.rssi < threshold
            {
                trigger = Some((1, frame::BTM_REASON_LOW_RSSI));
                w.threshold = Some((threshold - i16::from(roaming.rssi_offset)).max(LOWEST_RSSI));
            }
        }
        if let Some(below) = roaming.scan_below
            && w.rssi < i16::from(below)
            && now >= w.next_scan
        {
            w.next_scan = now + roaming.scan_interval;
            trigger.get_or_insert((i16::from(roaming.better_by), frame::BTM_REASON_BETTER_AP));
        }
        if let Some((gain, reason)) = trigger {
            self.attempt(w, gain, reason).await;
        }
    }

    /// Looks for an AP stronger by `gain` dB, and asks the AP to send us there
    /// or goes by itself.
    async fn attempt(&self, w: &mut Watch, gain: i16, reason: u8) {
        let bss_transition = self.link.lock().as_ref().is_some_and(|l| l.roaming && l.bss.bss_transition);
        let query = bss_transition && w.may_query();
        if !query && !w.roaming.legacy {
            if bss_transition {
                w.queries = 0;
            }
            return;
        }
        self.busy.fetch_add(1, Ordering::AcqRel);
        let candidates = self.candidates(w.rssi, gain).await;
        if !candidates.is_empty() {
            w.last_try = Instant::now();
            if query {
                w.queries += 1;
                let listed: Vec<&Bss> = candidates.iter().take(QUERY_CANDIDATES).collect();
                if !self.send_action(|l| frame::btm_query(l.next_token(), reason, &listed)).await {
                    devkit::warn!("wifi: BTM query not acknowledged");
                }
            } else {
                w.queries = 0;
                self.roam_to(candidates[0].clone()).await;
            }
        }
        self.busy.fetch_sub(1, Ordering::AcqRel);
        self.power.signal(());
    }

    /// Of the network joined, the APs that we may join, at least `gain` dB
    /// stronger than `rssi`, strongest first.
    async fn candidates(&self, rssi: i16, gain: i16) -> Vec<Bss> {
        let link = self
            .link
            .lock()
            .as_ref()
            .map(|l| (l.bss.ssid.clone(), l.bss.bssid, l.bss.channel, l.network, l.roaming && l.bss.neighbor_reports));
        let Some((ssid, current, channel, network, neighbor_reports)) = link else { return Vec::new() };
        let mut channels = Vec::new();
        if neighbor_reports && self.request_neighbors(true).await {
            channels = self.neighbors.lock().iter().map(|n| n.channel).collect();
            if !channels.is_empty() {
                channels.push(channel);
            }
        }
        let Ok(found) = self.scan_away(&ssid, &channels, true).await else { return Vec::new() };
        let baseline = found.iter().find(|b| b.bssid == current).map_or(rssi, |b| rssi.max(b.rssi.into()));
        let mut candidates: Vec<Bss> = found
            .into_iter()
            .filter(|b| b.bssid != current && i16::from(b.rssi) - baseline >= gain && self.joinable(b, &ssid, network))
            .collect();
        candidates.sort_by_key(|b| Reverse(b.rssi));
        candidates
    }

    /// With the security of the network joined, or stronger.
    fn joinable(&self, bss: &Bss, ssid: &[u8], current: Option<Network>) -> bool {
        bss.ssid == ssid && bss.channel <= self.rules(Some(bss)).last && network_of(bss, current).is_some()
    }

    /// With `wait`, until the AP answers.
    async fn request_neighbors(&self, wait: bool) -> bool {
        self.neighbor_reply.try_take();
        if !self.send_action(|l| frame::neighbor_request(l.next_token())).await {
            return false;
        }
        !wait || timeout(REPLY_WAIT, self.neighbor_reply.wait_async()).await.is_ok()
    }

    /// An Action frame to the AP; whether it was acknowledged.
    async fn send_action(&self, body: impl FnOnce(&mut Link) -> Vec<u8>) -> bool {
        let f = {
            let mut link = self.link.lock();
            let Some(l) = link.as_mut() else { return false };
            let body = body(l);
            (self.management(l, &body), l.basic)
        };
        matches!(self.send(&f.0, &once(f.1)).await, Ok(Delivery::Acked { .. }))
    }

    async fn on_btm_request(&self, request: BtmRequest, watch: &mut Option<Watch>) {
        let link = self
            .link
            .lock()
            .as_ref()
            .filter(|l| l.connected)
            .map(|l| (l.roaming, l.bss.bssid, l.bss.ssid.clone(), l.network));
        let Some((offered, current, ssid, network)) = link else { return };
        let token = request.token;
        if !offered || self.roaming.lock().is_none() {
            self.send_action(|_| frame::btm_response(token, frame::BTM_REJECT, None)).await;
            return;
        }
        self.busy.fetch_add(1, Ordering::AcqRel);
        let mut listed: Vec<frame::Neighbor> =
            request.candidates.iter().filter(|n| n.preference != Some(0) && n.bssid != current).copied().collect();
        listed.sort_by_key(|n| Reverse(n.preference.unwrap_or(0)));
        let imminent = request.mode & frame::BTM_DISASSOC_IMMINENT != 0;
        let target = if listed.is_empty() && !imminent {
            None
        } else {
            let channels: Vec<u8> = listed.iter().map(|n| n.channel).collect();
            let found = self.scan_away(&ssid, &channels, true).await.unwrap_or_default();
            let usable = |b: &&Bss| b.bssid != current && self.joinable(b, &ssid, network);
            if listed.is_empty() {
                found.iter().filter(usable).max_by_key(|b| b.rssi).cloned()
            } else {
                listed.iter().find_map(|n| found.iter().filter(usable).find(|b| b.bssid == n.bssid).cloned())
            }
        };
        match target {
            Some(target) => {
                self.send_action(|_| frame::btm_response(token, frame::BTM_ACCEPT, Some(target.bssid))).await;
                if let Some(w) = watch.as_mut() {
                    w.last_try = Instant::now();
                }
                self.roam_to(target).await;
            }
            None => {
                self.send_action(|_| frame::btm_response(token, frame::BTM_NO_CANDIDATES, None)).await;
            }
        }
        self.busy.fetch_sub(1, Ordering::AcqRel);
        self.power.signal(());
    }

    /// Reassociates with `target`, or back with the AP that we leave; reports
    /// the link lost if neither takes us.
    async fn roam_to(&self, target: Bss) -> bool {
        let credentials = self.credentials.lock().as_ref().map(|c| (c.ssid.clone(), c.password.clone()));
        let Some((ssid, password)) = credentials else { return false };
        let Some(old) = self.link.lock().take() else { return false };
        self.forget(&old);
        let auth = password.as_deref().map_or(Auth::Open, Auth::Password);
        let config = StationConfig { ssid: &ssid, auth, bssid: None, channel: None };
        let network = network_of(&target, old.network).flatten();
        let channel = target.channel;
        self.mac.set_max_power(self.rules(Some(&target)).max_dbm);
        if self.join(&config, target, network, Some(old.bss.bssid)).await.is_ok() {
            self.reconnected();
            return true;
        }
        devkit::warn!("wifi: roaming to channel {channel} failed");
        self.abandon().await;
        self.mac.set_max_power(self.rules(Some(&old.bss)).max_dbm);
        if self.join(&config, old.bss.clone(), old.network, Some(old.bss.bssid)).await.is_ok() {
            self.reconnected();
        } else {
            self.abandon().await;
            self.set_up(false);
            self.report(DisconnectReason::Lost);
        }
        false
    }

    async fn measure(&self, dialog: u8, requests: &[u8]) {
        let link = self.link.lock().as_ref().filter(|l| l.connected).map(|l| (l.roaming, l.timing));
        let Some((rrm, timing)) = link else { return };
        let mut reports: Vec<Vec<u8>> = Vec::new();
        for (token, mode, kind, data) in frame::measurement_requests(requests) {
            if mode & frame::REQUEST_ENABLE != 0 {
                continue;
            }
            let request = frame::parse_beacon_request(data).filter(|r| rrm && kind == frame::MEASUREMENT_BEACON && r.ours);
            let Some(request) = request else {
                reports.push(frame::empty_report(token, frame::REPORT_INCAPABLE, kind));
                continue;
            };
            let channels = match request.channel {
                0 => Vec::new(),
                255 => request.channels.clone(),
                channel => alloc::vec![channel],
            };
            let start = tsf(timing);
            let found = if request.mode == frame::BEACON_TABLE {
                self.last_scan.lock().clone()
            } else {
                let ssid = request.ssid.clone().unwrap_or_default();
                match self.scan_away(&ssid, &channels, request.mode != frame::BEACON_PASSIVE).await {
                    Ok(found) => found,
                    Err(_) => {
                        reports.push(frame::empty_report(token, frame::REPORT_REFUSED, kind));
                        continue;
                    }
                }
            };
            let before = reports.len();
            for bss in found.iter().filter(|b| {
                (channels.is_empty() || channels.contains(&b.channel))
                    && (request.bssid == frame::BROADCAST || b.bssid == request.bssid)
                    && request.ssid.as_ref().is_none_or(|s| s.is_empty() || *s == b.ssid)
            }) {
                reports.push(frame::beacon_report(token, &request, bss, start));
            }
            if reports.len() == before {
                reports.push(frame::empty_report(token, 0, kind));
            }
        }
        let mut elements = Vec::new();
        for report in reports {
            if !elements.is_empty() && elements.len() + report.len() > REPORTS_MAX {
                let body = frame::measurement_report(dialog, &elements);
                self.send_action(|_| body).await;
                elements.clear();
            }
            elements.extend_from_slice(&report);
        }
        if !elements.is_empty() {
            let body = frame::measurement_report(dialog, &elements);
            self.send_action(|_| body).await;
        }
    }
}

/// The network to join `bss` with, if it has the security of `current`, the
/// network joined, or stronger.
fn network_of(bss: &Bss, current: Option<Network>) -> Option<Option<Network>> {
    let Some(current) = current else {
        return (bss.rsn.is_none() && bss.wpa.is_none()).then_some(None);
    };
    let network = devkit_supplicant::select(bss.rsn.as_deref(), bss.wpa.as_deref(), bss.rsnx.as_deref()).ok()?;
    (current.akm != Akm::Sae || network.akm == Akm::Sae).then_some(Some(network))
}
