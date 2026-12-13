/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Wi-Fi of the station through the firmware's ioctls.
 */

use alloc::vec::Vec;

use devkit::device::wireless::wifi::{
    self, Auth, DisconnectReason, PowerSave, ScanRecord, Security, StationConfig,
};
use devkit::executor::{sleep, timeout};
use devkit::hal::Error;
use devkit::sync::Mutex;
use devkit::time::Duration;

use crate::runner::{Phase, Shared};
use crate::wire::{self, Bss};

const SCAN_TIMEOUT: Duration = Duration::from_secs(15);
const UP_SETTLE: Duration = Duration::from_millis(100);
const PASSPHRASE_SETTLE: Duration = Duration::from_millis(3);
const SUPPLICANT_SETTLE: Duration = Duration::from_millis(100);

const SCAN_ACTIVE: u8 = 0;
const BSS_ANY: u8 = 2;
const CHANSPEC_20MHZ: u16 = 0x1000;

const WSEC_TKIP: u32 = 0x02;
const WSEC_AES: u32 = 0x04;
const AUTH_OPEN: u32 = 0;
const AUTH_SAE: u32 = 3;
const MFP_NONE: u32 = 0;
const MFP_CAPABLE: u32 = 1;
const MFP_REQUIRED: u32 = 2;
const WPA_AUTH_DISABLED: u32 = 0;
const WPA_AUTH_WPA_PSK: u32 = 0x0004;
const WPA_AUTH_WPA2_PSK: u32 = 0x0080;
const WPA_AUTH_WPA3_SAE_PSK: u32 = 0x4_0000;
const PASSPHRASE: u16 = 1;

const PM_OFF: u32 = 0;
const PM_MAX: u32 = 1;
const PM_FAST: u32 = 2;
const PM2_SLEEP_RET_MS: u32 = 200;

pub struct Radio {
    started: bool,
    power_save: PowerSave,
}

pub struct Wifi {
    radio: Mutex<Radio>,
}

fn hardware(error: Error) -> wifi::Error {
    wifi::Error::Hardware(error)
}

impl Wifi {
    pub fn new() -> Self {
        Self { radio: Mutex::new(Radio { started: false, power_save: PowerSave::Min }) }
    }

    pub async fn start(&self, shared: &Shared) -> wifi::Result<()> {
        let mut radio = self.radio.lock_async().await;
        if radio.started {
            return Ok(());
        }
        shared.ioctl(true, wire::IOCTL_UP, &[]).await.map_err(hardware)?;
        sleep(UP_SETTLE).await;
        shared.set_u32(wire::IOCTL_SET_GMODE, 1).await.map_err(hardware)?;
        shared.set_u32(wire::IOCTL_SET_BAND, 0).await.map_err(hardware)?;
        apply_power_save(shared, radio.power_save).await.map_err(hardware)?;
        radio.started = true;
        Ok(())
    }

    pub async fn stop(&self, shared: &Shared) -> wifi::Result<()> {
        let mut radio = self.radio.lock_async().await;
        if !radio.started {
            return Ok(());
        }
        shared.link.with(|link| link.phase = Phase::Idle);
        shared.set_up(false);
        shared.ioctl(true, wire::IOCTL_DISASSOC, &[]).await.map_err(hardware)?;
        shared.ioctl(true, wire::IOCTL_DOWN, &[]).await.map_err(hardware)?;
        radio.started = false;
        Ok(())
    }

    pub async fn set_power_save(&self, shared: &Shared, mode: PowerSave) -> wifi::Result<()> {
        let mut radio = self.radio.lock_async().await;
        radio.power_save = mode;
        if radio.started {
            apply_power_save(shared, mode).await.map_err(hardware)?;
        }
        Ok(())
    }
}

async fn apply_power_save(shared: &Shared, mode: PowerSave) -> devkit::hal::Result<()> {
    match mode {
        PowerSave::None => shared.set_u32(wire::IOCTL_SET_PM, PM_OFF).await,
        PowerSave::Min => {
            shared.set_var("pm2_sleep_ret", &PM2_SLEEP_RET_MS.to_le_bytes()).await?;
            shared.set_u32(wire::IOCTL_SET_PM, PM_FAST).await
        }
        PowerSave::Max => shared.set_u32(wire::IOCTL_SET_PM, PM_MAX).await,
    }
}

/// All access points in range, or those of `ssid`, the strongest of each
/// BSSID.
pub async fn scan(shared: &Shared, ssid: Option<&[u8]>) -> wifi::Result<Vec<Bss>> {
    let mut params = [0u8; 76];
    params[0..4].copy_from_slice(&1u32.to_le_bytes());
    params[4..6].copy_from_slice(&1u16.to_le_bytes());
    params[6..8].copy_from_slice(&1u16.to_le_bytes());
    if let Some(ssid) = ssid {
        params[8..12].copy_from_slice(&(ssid.len() as u32).to_le_bytes());
        params[12..12 + ssid.len()].copy_from_slice(ssid);
    }
    params[44..50].fill(0xff);
    params[50] = BSS_ANY;
    params[51] = SCAN_ACTIVE;
    params[52..68].fill(0xff);
    shared.scan.with(|scan| *scan = Some(Vec::new()));
    shared.scan_done.try_take();
    let result = async {
        shared.set_var("escan", &params).await.map_err(hardware)?;
        timeout(SCAN_TIMEOUT, shared.scan_done.wait_async()).await.map_err(|_| wifi::Error::Timeout)
    }
    .await;
    let found = shared.scan.with(|scan| scan.take()).unwrap_or_default();
    result.map(|()| found)
}

pub fn record(bss: &Bss) -> ScanRecord {
    ScanRecord {
        ssid: bss.ssid().to_vec(),
        bssid: bss.bssid,
        channel: bss.channel,
        rssi: bss.rssi.clamp(i8::MIN.into(), i8::MAX.into()) as i8,
        security: bss.security,
    }
}

/// Finds the network, sets up what it takes to join it, and asks to: the
/// outcome is an event.
pub async fn connect(shared: &Shared, config: &StationConfig<'_>) -> wifi::Result<()> {
    let found = scan(shared, Some(config.ssid)).await?;
    let target = found
        .iter()
        .filter(|bss| bss.ssid() == config.ssid)
        .filter(|bss| config.bssid.is_none_or(|bssid| bss.bssid == bssid))
        .filter(|bss| config.channel.is_none_or(|channel| bss.channel == channel))
        .max_by_key(|bss| bss.rssi);
    let Some(target) = target else {
        shared.link.with(|link| link.phase = Phase::Idle);
        if let Some(events) = shared.events.get() {
            events.disconnected(DisconnectReason::NotFound);
        }
        return Ok(());
    };
    let secure = match (config.auth, target.security) {
        (_, Security::Open) => {
            set_open(shared).await.map_err(hardware)?;
            false
        }
        (Auth::Password(password), Security::WpaPersonal | Security::Wpa2Personal | Security::Wpa3Personal) => {
            set_personal(shared, target, password.as_bytes()).await.map_err(hardware)?;
            true
        }
        (Auth::Open, _) => return Err(wifi::Error::AuthFailed),
        _ => return Err(wifi::Error::Unsupported),
    };

    let mut join = Vec::with_capacity(52);
    join.extend_from_slice(&(config.ssid.len() as u32).to_le_bytes());
    let mut ssid = [0; 32];
    ssid[..config.ssid.len()].copy_from_slice(config.ssid);
    join.extend_from_slice(&ssid);
    if config.bssid.is_some() || config.channel.is_some() {
        join.extend_from_slice(&config.bssid.unwrap_or([0xff; 6]));
        join.extend_from_slice(&0u16.to_le_bytes());
        join.extend_from_slice(&1u32.to_le_bytes());
        join.extend_from_slice(&(CHANSPEC_20MHZ | u16::from(target.channel)).to_le_bytes());
        join.extend_from_slice(&[0, 0]);
    }
    shared.link.with(|link| link.connecting(secure, target.channel));
    let asked = shared.ioctl(true, wire::IOCTL_SET_SSID, &join).await;
    if let Err(error) = asked {
        shared.link.with(|link| link.phase = Phase::Idle);
        return Err(hardware(error));
    }
    Ok(())
}

async fn set_open(shared: &Shared) -> devkit::hal::Result<()> {
    shared.set_u32(wire::IOCTL_SET_WSEC, 0).await?;
    shared.set_var("bsscfg:sup_wpa", &u32x2(0, 0)).await?;
    shared.set_u32(wire::IOCTL_SET_INFRA, 1).await?;
    shared.set_u32(wire::IOCTL_SET_AUTH, AUTH_OPEN).await?;
    shared.set_u32(wire::IOCTL_SET_WPA_AUTH, WPA_AUTH_DISABLED).await
}

/// WPA3 where the network has it, alone or with WPA2.
async fn set_personal(shared: &Shared, target: &Bss, password: &[u8]) -> devkit::hal::Result<()> {
    let wpa1 = target.security == Security::WpaPersonal;
    shared.set_u32(wire::IOCTL_SET_WSEC, if wpa1 { WSEC_TKIP | WSEC_AES } else { WSEC_AES }).await?;
    shared.set_var("bsscfg:sup_wpa", &u32x2(0, 1)).await?;
    shared.set_var("bsscfg:sup_wpa2_eapver", &u32x2(0, u32::MAX)).await?;
    shared.set_var("bsscfg:sup_wpa_tmo", &u32x2(0, 2500)).await?;
    sleep(SUPPLICANT_SETTLE).await;
    let (auth, mfp, wpa_auth) = match (target.psk, target.sae) {
        (_, false) if wpa1 => (AUTH_OPEN, MFP_NONE, WPA_AUTH_WPA_PSK),
        (_, false) => (AUTH_OPEN, MFP_CAPABLE, WPA_AUTH_WPA2_PSK),
        (true, true) => (AUTH_SAE, MFP_CAPABLE, WPA_AUTH_WPA3_SAE_PSK),
        (false, true) => (AUTH_SAE, MFP_REQUIRED, WPA_AUTH_WPA3_SAE_PSK),
    };
    if target.psk || !target.sae {
        let mut info = [0u8; 68];
        info[0..2].copy_from_slice(&(password.len() as u16).to_le_bytes());
        info[2..4].copy_from_slice(&PASSPHRASE.to_le_bytes());
        info[4..4 + password.len()].copy_from_slice(password);
        sleep(PASSPHRASE_SETTLE).await;
        shared.ioctl(true, wire::IOCTL_SET_WSEC_PMK, &info).await?;
    }
    if target.sae {
        let mut info = [0u8; 130];
        info[0..2].copy_from_slice(&(password.len() as u16).to_le_bytes());
        info[2..2 + password.len()].copy_from_slice(password);
        sleep(PASSPHRASE_SETTLE).await;
        shared.set_var("sae_password", &info).await?;
    }
    shared.set_u32(wire::IOCTL_SET_INFRA, 1).await?;
    shared.set_u32(wire::IOCTL_SET_AUTH, auth).await?;
    shared.set_var("mfp", &mfp.to_le_bytes()).await?;
    shared.set_u32(wire::IOCTL_SET_WPA_AUTH, wpa_auth).await
}

fn u32x2(a: u32, b: u32) -> [u8; 8] {
    let mut out = [0; 8];
    out[..4].copy_from_slice(&a.to_le_bytes());
    out[4..].copy_from_slice(&b.to_le_bytes());
    out
}

pub async fn disconnect(shared: &Shared) -> wifi::Result<()> {
    let was = shared.link.with(|link| core::mem::replace(&mut link.phase, Phase::Idle));
    shared.set_up(false);
    shared.ioctl(true, wire::IOCTL_DISASSOC, &[]).await.map_err(hardware)?;
    if was != Phase::Idle
        && let Some(events) = shared.events.get()
    {
        events.disconnected(DisconnectReason::Requested);
    }
    Ok(())
}

pub async fn rssi(shared: &Shared) -> wifi::Result<i8> {
    let answer = shared.ioctl(false, wire::IOCTL_GET_RSSI, &[0; 4]).await.map_err(hardware)?;
    let rssi = answer.get(..4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]])).ok_or(hardware(Error::Bus))?;
    Ok(rssi.clamp(i8::MIN.into(), i8::MAX.into()) as i8)
}
