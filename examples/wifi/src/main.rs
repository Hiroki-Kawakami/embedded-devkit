/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Starts the board's Wi-Fi and logs the networks in range. Built with
 * WIFI_SSID and WIFI_PASSWORD in the environment, it joins that network and
 * asks it for an address by DHCP, through the station's network interface.
 */

#![no_std]
#![no_main]

extern crate alloc;

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering};

use devkit::device::netif::{Frame, Receiver};
use devkit::device::wireless::wifi::{StationConfig, Wifi};
use devkit::executor::{block_on, sleep};
use devkit::sync::Signal;
use devkit::time::Duration;
use devkit::{error, info};

devkit::entry!(main);

const SSID: Option<&str> = option_env!("WIFI_SSID");
const PASSWORD: Option<&str> = option_env!("WIFI_PASSWORD");
const TRANSACTION_ID: [u8; 4] = [0x64, 0x65, 0x76, 0x6b];

fn main() -> ! {
    block_on(run());
    loop {
        devkit::thread::sleep(Duration::from_secs(1));
    }
}

async fn run() {
    let Some(wifi) = Wifi::first() else {
        error!("no Wi-Fi");
        return;
    };
    info!("Wi-Fi: {:?}", wifi.info());
    if let Err(error) = wifi.start().await {
        error!("start: {error:?}");
        return;
    }
    match wifi.scan().await {
        Ok(networks) => {
            info!("{} networks", networks.len());
            for network in networks {
                let ssid = core::str::from_utf8(&network.ssid).unwrap_or("?");
                info!("  {ssid:32} ch {:2} {:4} dBm {:?}", network.channel, network.rssi, network.security);
            }
        }
        Err(error) => error!("scan: {error:?}"),
    }
    let Some(ssid) = SSID else { return };
    let Some(station) = wifi.station() else {
        error!("no station interface");
        return;
    };
    let log = Arc::new(Log::default());
    let session = match station.open(log.clone()) {
        Ok(session) => session,
        Err(error) => {
            error!("open: {error:?}");
            return;
        }
    };
    if let Err(error) = wifi.connect(&StationConfig::new(ssid, PASSWORD.unwrap_or(""))).await {
        error!("connect: {error:?}");
        return;
    }
    info!("joined, {:?}, RSSI {:?}", wifi.state(), wifi.rssi().await);
    let Some(mac) = station.mac() else {
        error!("no MAC address");
        return;
    };
    for _ in 0..3 {
        if let Err(error) = session.transmit(&discover(mac)) {
            error!("transmit: {error:?}");
        }
        if let Ok(offer) = devkit::executor::timeout(Duration::from_secs(3), log.offer.wait_async()).await {
            info!("offered {}.{}.{}.{} by {}.{}.{}.{}", offer[0], offer[1], offer[2], offer[3], offer[4], offer[5], offer[6], offer[7]);
            break;
        }
    }
    sleep(Duration::from_secs(5)).await;
    info!("{} frames received", log.frames.load(Ordering::Relaxed));
    if let Err(error) = wifi.disconnect().await {
        error!("disconnect: {error:?}");
    }
    info!("left, {:?}", wifi.state());
}

#[derive(Default)]
struct Log {
    frames: AtomicU32,
    /// The address offered and the server's.
    offer: Signal<[u8; 8]>,
}

impl Receiver for Log {
    fn receive(&self, frame: Frame) -> bool {
        self.frames.fetch_add(1, Ordering::Relaxed);
        if let Some(offer) = offer(&frame) {
            self.offer.signal(offer);
        }
        true
    }

    fn link_changed(&self, up: bool) {
        info!("link {}", if up { "up" } else { "down" });
    }

    fn reconnected(&self) {
        info!("link reconnected");
    }

    fn transmit_ready(&self) {}

    fn removed(&self) {}
}

/// A DHCPDISCOVER, broadcast.
fn discover(mac: [u8; 6]) -> Vec<u8> {
    let mut bootp = [0u8; 240];
    bootp[..4].copy_from_slice(&[1, 1, 6, 0]);
    bootp[4..8].copy_from_slice(&TRANSACTION_ID);
    bootp[10] = 0x80;
    bootp[28..34].copy_from_slice(&mac);
    bootp[236..240].copy_from_slice(&[99, 130, 83, 99]);
    let options = [53, 1, 1, 55, 2, 1, 3, 255];
    let udp_len = 8 + bootp.len() + options.len();
    let ip_len = 20 + udp_len;

    let mut frame = Vec::with_capacity(14 + ip_len);
    frame.extend_from_slice(&[0xff; 6]);
    frame.extend_from_slice(&mac);
    frame.extend_from_slice(&[0x08, 0x00]);
    let ip_start = frame.len();
    frame.extend_from_slice(&[0x45, 0, (ip_len >> 8) as u8, ip_len as u8, 0, 0, 0, 0, 64, 17, 0, 0]);
    frame.extend_from_slice(&[0, 0, 0, 0, 255, 255, 255, 255]);
    let checksum = checksum(&frame[ip_start..]);
    frame[ip_start + 10..ip_start + 12].copy_from_slice(&checksum.to_be_bytes());
    frame.extend_from_slice(&[0, 68, 0, 67, (udp_len >> 8) as u8, udp_len as u8, 0, 0]);
    frame.extend_from_slice(&bootp);
    frame.extend_from_slice(&options);
    frame
}

fn checksum(header: &[u8]) -> u16 {
    let mut sum = header.chunks(2).map(|pair| u32::from(u16::from_be_bytes([pair[0], pair[1]]))).sum::<u32>();
    while sum > 0xffff {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

/// The address and the server of a DHCPOFFER of `discover`.
fn offer(frame: &[u8]) -> Option<[u8; 8]> {
    let ip = frame.get(14..)?;
    if frame.get(12..14)? != [0x08, 0x00] || *ip.first()? != 0x45 || *ip.get(9)? != 17 {
        return None;
    }
    let udp = ip.get(20..)?;
    if udp.get(0..4)? != [0, 67, 0, 68] {
        return None;
    }
    let bootp = udp.get(8..)?;
    if *bootp.first()? != 2 || bootp.get(4..8)? != TRANSACTION_ID {
        return None;
    }
    let mut offer = [0; 8];
    offer[..4].copy_from_slice(bootp.get(16..20)?);
    offer[4..].copy_from_slice(ip.get(12..16)?);
    Some(offer)
}
