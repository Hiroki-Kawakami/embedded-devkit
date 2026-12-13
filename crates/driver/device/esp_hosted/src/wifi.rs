/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Wi-Fi of the coprocessor through its RPCs, and its station's frames.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use devkit::device::netif::{Frame, Frames};
use devkit::device::wireless::wifi::{
    self, Auth, DisconnectReason, Events, PowerSave, ScanRecord, Security, StationConfig,
};
use devkit::executor::timeout;
use devkit::hal::gpio::OutputPin;
use devkit::hal::sdmmc::Host;
use devkit::hal::{Error, Result};
use devkit::sync::{OnceLock, Signal, Spinlock};
use devkit::time::Duration;
use devkit::{info, warn};

use crate::proto::pb::Lazy;
use crate::proto::{self as p, Rpc, RpcId, RpcPayload};
use crate::rpc::{self, Client};
use crate::transport::{Receivers, Transport};

const INIT_TIMEOUT: Duration = Duration::from_secs(10);
const SCAN_TIMEOUT: Duration = Duration::from_secs(30);
const START_TIMEOUT: Duration = Duration::from_secs(5);
const SCAN_MAX: i32 = 32;

const MODE_STATION: i32 = 1;
const INTERFACE_STATION: i32 = 0;
const SCAN_ALL_CHANNELS: i32 = 1;
const AUTH_WPA2_PSK: i32 = 3;
const SAE_PWE_BOTH: i32 = 3;
const EVENT_STA_START: i32 = 2;
const EVENT_STA_STOP: i32 = 3;
const INIT_CONFIG_MAGIC: i32 = 0x1f2f_3f4f;

struct Radio {
    initialized: bool,
    started: bool,
    power_save: PowerSave,
}

pub struct Inner<H, P> {
    pub transport: Arc<Transport<H, P>>,
    pub rpc: Client,
    radio: devkit::sync::Mutex<Radio>,
    mac: Spinlock<Option<[u8; 6]>>,
    started: AtomicBool,
    started_changed: Signal<bool>,
    connected: AtomicBool,
    events: OnceLock<Events>,
    frames: OnceLock<Frames>,
}

impl<H: Host, P: OutputPin> Inner<H, P> {
    pub fn new(transport: Arc<Transport<H, P>>) -> Self {
        Self {
            transport,
            rpc: Client::new(),
            radio: devkit::sync::Mutex::new(Radio { initialized: false, started: false, power_save: PowerSave::Min }),
            mac: Spinlock::new(None),
            started: AtomicBool::new(false),
            started_changed: Signal::new(),
            connected: AtomicBool::new(false),
            events: OnceLock::new(),
            frames: OnceLock::new(),
        }
    }

    pub fn attach_events(&self, events: Events) {
        let _ = self.events.set(events);
    }

    pub fn attach_frames(&self, frames: Frames) {
        let _ = self.frames.set(frames);
    }

    pub fn mac(&self) -> Option<[u8; 6]> {
        self.mac.with(|mac| *mac)
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Acquire)
    }

    async fn call<T>(
        &self,
        id: RpcId,
        payload: Option<RpcPayload<'_>>,
        wait: Duration,
        pick: impl FnOnce(&RpcPayload<'_>) -> Option<Result<T>>,
    ) -> Result<T> {
        self.rpc.call(&self.transport, id, payload, wait, pick).await
    }

    pub async fn start(self: &Arc<Self>) -> Result<()> {
        let mut radio = self.radio.lock_async().await;
        if radio.started {
            return Ok(());
        }
        self.transport.start().await?;
        if !radio.initialized {
            let config = p::WifiInitConfig {
                static_rx_buf_num: 10,
                dynamic_rx_buf_num: 32,
                tx_buf_type: 1,
                dynamic_tx_buf_num: 32,
                ampdu_rx_enable: 1,
                ampdu_tx_enable: 1,
                nvs_enable: 1,
                rx_ba_win: 6,
                beacon_max_len: 752,
                mgmt_sbuf_num: 32,
                sta_disconnected_pm: true,
                espnow_max_encrypt_num: 7,
                rx_mgmt_buf_num: 5,
                tx_hetb_queue_num: 3,
                magic: INIT_CONFIG_MAGIC,
                ..Default::default()
            };
            let request = p::RpcReqWifiInit { cfg: Some(Box::new(config)) };
            let payload = RpcPayload::ReqWifiInit(Lazy::new(&request));
            self.call(RpcId::Req_WifiInit, Some(payload), INIT_TIMEOUT, |p| match p {
                RpcPayload::RespWifiInit(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| rpc::status(r.resp))),
                _ => None,
            })
            .await?;
            let request = p::RpcReqSetMode { mode: MODE_STATION };
            let payload = RpcPayload::ReqSetWifiMode(Lazy::new(&request));
            self.call(RpcId::Req_SetWifiMode, Some(payload), rpc::TIMEOUT, |p| match p {
                RpcPayload::RespSetWifiMode(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| rpc::status(r.resp))),
                _ => None,
            })
            .await?;
            radio.initialized = true;
        }
        self.started_changed.try_take();
        self.call(RpcId::Req_WifiStart, None, rpc::TIMEOUT, |p| match p {
            RpcPayload::RespWifiStart(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| rpc::status(r.resp))),
            _ => None,
        })
        .await?;
        self.wait_started(true).await?;
        let request = p::RpcReqGetMacAddress { mode: INTERFACE_STATION };
        let payload = RpcPayload::ReqGetMacAddress(Lazy::new(&request));
        let mac = self
            .call(RpcId::Req_GetMACAddress, Some(payload), rpc::TIMEOUT, |p| match p {
                RpcPayload::RespGetMacAddress(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| {
                    rpc::status(r.resp)?;
                    <[u8; 6]>::try_from(r.mac).map_err(|_| Error::Bus)
                })),
                _ => None,
            })
            .await?;
        self.mac.with(|slot| *slot = Some(mac));
        self.apply_power_save(radio.power_save).await?;
        radio.started = true;
        info!("the station is up, MAC {mac:02x?}");
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        let mut radio = self.radio.lock_async().await;
        if !radio.started {
            return Ok(());
        }
        self.started_changed.try_take();
        self.call(RpcId::Req_WifiStop, None, rpc::TIMEOUT, |p| match p {
            RpcPayload::RespWifiStop(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| rpc::status(r.resp))),
            _ => None,
        })
        .await?;
        radio.started = false;
        self.set_link(false);
        self.wait_started(false).await
    }

    async fn wait_started(&self, started: bool) -> Result<()> {
        let wait = async {
            while self.started.load(Ordering::Acquire) != started {
                self.started_changed.wait_async().await;
            }
        };
        timeout(START_TIMEOUT, wait).await.map_err(|_| {
            warn!("the station did not {}", if started { "start" } else { "stop" });
            Error::Timeout
        })
    }

    pub async fn scan(&self) -> Result<Vec<ScanRecord>> {
        let request = p::RpcReqWifiScanStart { config: None, block: true, config_set: 0 };
        let payload = RpcPayload::ReqWifiScanStart(Lazy::new(&request));
        self.call(RpcId::Req_WifiScanStart, Some(payload), SCAN_TIMEOUT, |p| match p {
            RpcPayload::RespWifiScanStart(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| rpc::status(r.resp))),
            _ => None,
        })
        .await?;
        let request = p::RpcReqWifiScanGetApRecords { number: SCAN_MAX };
        let payload = RpcPayload::ReqWifiScanGetApRecords(Lazy::new(&request));
        self.call(RpcId::Req_WifiScanGetApRecords, Some(payload), rpc::TIMEOUT, |p| match p {
            RpcPayload::RespWifiScanGetApRecords(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| {
                rpc::status(r.resp)?;
                Ok(r.ap_records.iter().map(record).collect())
            })),
            _ => None,
        })
        .await
    }

    pub async fn connect(&self, config: &StationConfig<'_>) -> Result<()> {
        let password = match config.auth {
            Auth::Open => &[][..],
            Auth::Password(password) => password.as_bytes(),
        };
        let station = p::WifiStaConfig {
            ssid: config.ssid,
            password,
            scan_method: SCAN_ALL_CHANNELS,
            bssid_set: config.bssid.is_some(),
            bssid: config.bssid.as_ref().map_or(&[][..], |bssid| &bssid[..]),
            channel: u32::from(config.channel.unwrap_or(0)),
            threshold: Some(Box::new(p::WifiScanThreshold {
                authmode: if password.is_empty() { 0 } else { AUTH_WPA2_PSK },
                ..Default::default()
            })),
            pmf_cfg: Some(Box::new(p::WifiPmfConfig { capable: true, required: false })),
            sae_pwe_h2e: SAE_PWE_BOTH,
            ..Default::default()
        };
        let wifi_config = p::WifiConfig { u: Some(p::WifiConfigU::Sta(Lazy::new(&station))) };
        let request = p::RpcReqWifiSetConfig { iface: INTERFACE_STATION, cfg: Some(Box::new(wifi_config)) };
        let payload = RpcPayload::ReqWifiSetConfig(Lazy::new(&request));
        self.call(RpcId::Req_WifiSetConfig, Some(payload), rpc::TIMEOUT, |p| match p {
            RpcPayload::RespWifiSetConfig(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| rpc::status(r.resp))),
            _ => None,
        })
        .await?;
        self.call(RpcId::Req_WifiConnect, None, rpc::TIMEOUT, |p| match p {
            RpcPayload::RespWifiConnect(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| rpc::status(r.resp))),
            _ => None,
        })
        .await
    }

    pub async fn disconnect(&self) -> Result<()> {
        self.call(RpcId::Req_WifiDisconnect, None, rpc::TIMEOUT, |p| match p {
            RpcPayload::RespWifiDisconnect(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| rpc::status(r.resp))),
            _ => None,
        })
        .await
    }

    pub async fn rssi(&self) -> Result<i8> {
        self.call(RpcId::Req_WifiStaGetRssi, None, rpc::TIMEOUT, |p| match p {
            RpcPayload::RespWifiStaGetRssi(l) => {
                Some(l.get().map_err(|_| Error::Bus).and_then(|r| rpc::status(r.resp).map(|()| r.rssi as i8)))
            }
            _ => None,
        })
        .await
    }

    pub async fn set_power_save(&self, mode: PowerSave) -> Result<()> {
        let mut radio = self.radio.lock_async().await;
        radio.power_save = mode;
        if !radio.started {
            return Ok(());
        }
        self.apply_power_save(mode).await
    }

    async fn apply_power_save(&self, mode: PowerSave) -> Result<()> {
        let kind = match mode {
            PowerSave::None => 0,
            PowerSave::Min => 1,
            PowerSave::Max => 2,
        };
        let request = p::RpcReqSetPs { r#type: kind };
        let payload = RpcPayload::ReqWifiSetPs(Lazy::new(&request));
        self.call(RpcId::Req_WifiSetPs, Some(payload), rpc::TIMEOUT, |p| match p {
            RpcPayload::RespWifiSetPs(l) => Some(l.get().map_err(|_| Error::Bus).and_then(|r| rpc::status(r.resp))),
            _ => None,
        })
        .await
    }

    /// major, minor and patch.
    pub async fn firmware_version(&self) -> Result<(u32, u32, u32)> {
        self.transport.start().await?;
        let request = p::RpcReqGetCoprocessorFwVersion::default();
        let payload = RpcPayload::ReqGetCoprocessorFwversion(Lazy::new(&request));
        self.call(RpcId::Req_GetCoprocessorFwVersion, Some(payload), rpc::TIMEOUT, |p| match p {
            RpcPayload::RespGetCoprocessorFwversion(l) => Some(
                l.get()
                    .map_err(|_| Error::Bus)
                    .and_then(|r| rpc::status(r.resp).map(|()| (r.major1, r.minor1, r.patch1))),
            ),
            _ => None,
        })
        .await
    }

    fn set_link(&self, up: bool) {
        self.connected.store(up, Ordering::Release);
        if let Some(frames) = self.frames.get() {
            frames.set_up(up);
        }
    }

    /// On the receiving thread.
    fn on_event(&self, event: &Rpc<'_>) {
        let Some(payload) = &event.payload else { return };
        match payload {
            RpcPayload::EventWifiEventNoArgs(l) => {
                let Ok(e) = l.get() else { return };
                match e.event_id {
                    EVENT_STA_START => self.started.store(true, Ordering::Release),
                    EVENT_STA_STOP => {
                        self.started.store(false, Ordering::Release);
                        self.set_link(false);
                    }
                    _ => return,
                }
                self.started_changed.signal(e.event_id == EVENT_STA_START);
            }
            RpcPayload::EventStaConnected(l) => {
                let Ok(e) = l.get() else { return };
                let Some(connected) = e.sta_connected else { return };
                let bssid = <[u8; 6]>::try_from(connected.bssid).unwrap_or_default();
                self.set_link(true);
                if let Some(events) = self.events.get() {
                    events.connected(bssid, connected.channel as u8);
                }
            }
            RpcPayload::EventStaDisconnected(l) => {
                let Ok(e) = l.get() else { return };
                let Some(disconnected) = e.sta_disconnected else { return };
                self.set_link(false);
                if let Some(events) = self.events.get() {
                    events.disconnected(reason(disconnected.reason as u16));
                }
            }
            RpcPayload::EventEspInit(_) => info!("the coprocessor is up"),
            _ => {}
        }
    }
}

impl<H: Host, P: OutputPin> Receivers for Inner<H, P> {
    fn serial(&self, payload: &[u8], flags: u8) {
        self.rpc.on_serial(payload, flags, |event| self.on_event(event));
    }

    fn station(&self, frame: Frame) {
        if let Some(frames) = self.frames.get() {
            frames.deliver(frame);
        }
    }

    fn transmit_ready(&self) {
        if let Some(frames) = self.frames.get() {
            frames.transmit_ready();
        }
    }
}

fn record(record: &p::WifiApRecord<'_>) -> ScanRecord {
    ScanRecord {
        ssid: record.ssid.split(|&b| b == 0).next().unwrap_or_default().to_vec(),
        bssid: <[u8; 6]>::try_from(record.bssid).unwrap_or_default(),
        channel: record.primary as u8,
        rssi: record.rssi as i8,
        security: security(record.authmode),
    }
}

/// From a `wifi_auth_mode_t` of ESP-IDF.
fn security(mode: i32) -> Security {
    match mode {
        0 => Security::Open,
        1 => Security::Wep,
        2 => Security::WpaPersonal,
        3 | 4 => Security::Wpa2Personal,
        6 | 7 => Security::Wpa3Personal,
        5 | 10 | 14 | 15 | 16 => Security::Enterprise,
        _ => Security::Other,
    }
}

/// From an 802.11 reason code, or a `wifi_err_reason_t` of ESP-IDF.
fn reason(code: u16) -> DisconnectReason {
    match code {
        201 | 210 | 211 | 212 => DisconnectReason::NotFound,
        15 | 202 | 204 => DisconnectReason::AuthFailed,
        4 | 200 => DisconnectReason::Lost,
        8 => DisconnectReason::Requested,
        other => DisconnectReason::Other(other),
    }
}

pub fn error(error: Error) -> wifi::Error {
    wifi::Error::Hardware(error)
}
