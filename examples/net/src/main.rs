/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Joins WIFI_SSID with WIFI_PASSWORD, both from the environment at build time,
 * and checks the network stack against the gateway: an echo server on port 7
 * (UDP and TCP), a sink on TCP port 5001, and a name server for "*.test". Then
 * it serves a sink on TCP port 5002 and logs the address as it changes.
 */

#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec;
use core::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

use devkit::device::wireless::wifi::{StationConfig, Wifi};
use devkit::executor::{block_on, sleep, timeout};
use devkit::time::{Duration, Instant};
use devkit::{error, info};
use devkit_net::{Config, Interface, TcpListener, TcpStream, UdpSocket, dns};

devkit::entry!(main);

const SSID: Option<&str> = option_env!("WIFI_SSID");
const PASSWORD: Option<&str> = option_env!("WIFI_PASSWORD");

fn main() -> ! {
    block_on(run());
    loop {
        devkit::thread::sleep(Duration::from_secs(1));
    }
}

fn v4(ip: Ipv4Addr, port: u16) -> SocketAddr {
    SocketAddr::V4(SocketAddrV4::new(ip, port))
}

async fn run() {
    let Some(ssid) = SSID else {
        error!("built without WIFI_SSID");
        return;
    };
    if let Err(e) = devkit_net::start(Config::default()) {
        error!("start: {e}");
        return;
    }
    let Some(wifi) = Wifi::first() else {
        error!("no Wi-Fi");
        return;
    };
    let Some(iface) = wifi.station().as_ref().and_then(Interface::of) else {
        error!("the station is not an interface of the stack");
        return;
    };
    for each in devkit_net::interfaces() {
        info!("interface {}: device {:?}, {:?}", each.id(), each.device_id(), each.link_info());
    }
    if let Err(e) = wifi.start().await {
        error!("wifi start: {e:?}");
        return;
    }
    if let Err(e) = iface.enable() {
        error!("enable: {e}");
        return;
    }
    let config = StationConfig::new(ssid, PASSWORD.unwrap_or(""));
    let Some(gateway) = join(&wifi, &iface, &config).await else { return };

    udp_echo(gateway).await;
    tcp_echo(gateway).await;
    names().await;
    upload(gateway).await;

    info!("reconnecting");
    if let Err(e) = wifi.disconnect().await {
        error!("disconnect: {e:?}");
    }
    sleep(Duration::from_millis(200)).await;
    info!("after disconnecting: {:?}", iface.ipv4());
    join(&wifi, &iface, &config).await;

    info!("disabling");
    let started = Instant::now();
    match iface.disable_async().await {
        Ok(()) => info!("disabled in {} ms, {:?}", started.elapsed().as_millis(), iface.ipv4()),
        Err(e) => error!("disable: {e}"),
    }
    if let Err(e) = iface.enable() {
        error!("enable: {e}");
    }
    let started = Instant::now();
    match timeout(Duration::from_secs(10), iface.wait_ipv4_async()).await {
        Ok(Ok(c)) => info!("enabled again: {} in {} ms", c.address, started.elapsed().as_millis()),
        other => error!("no address after enabling: {other:?}"),
    }
    udp_echo(gateway).await;

    devkit::thread::spawn(sink);
    let mut last = iface.ipv4();
    let mut seconds = 0u32;
    loop {
        sleep(Duration::from_secs(1)).await;
        seconds += 1;
        let now = iface.ipv4();
        if now != last {
            info!("address now {now:?}");
            last = now;
        }
        if seconds % 30 == 0 {
            info!("{} s: {:?}, {:?}", seconds, iface.ipv4().map(|c| c.address), iface.stats());
            udp_echo(gateway).await;
        }
    }
}

/// Joins and waits for an address; returns the gateway.
async fn join(wifi: &Wifi, iface: &Interface, config: &StationConfig<'_>) -> Option<Ipv4Addr> {
    let started = Instant::now();
    if let Err(e) = wifi.connect(config).await {
        error!("connect: {e:?}");
        return None;
    }
    let joined = started.elapsed().as_millis();
    match timeout(Duration::from_secs(15), iface.wait_ipv4_async()).await {
        Ok(Ok(c)) => {
            info!(
                "joined in {} ms, address {}/{} via {:?} in {} ms, DNS {:?}",
                joined,
                c.address,
                c.prefix_len,
                c.gateway,
                started.elapsed().as_millis(),
                iface.dns_servers()
            );
            c.gateway
        }
        other => {
            error!("no address: {other:?}");
            None
        }
    }
}

async fn udp_echo(gateway: Ipv4Addr) {
    let socket = match UdpSocket::bind(v4(Ipv4Addr::UNSPECIFIED, 0)) {
        Ok(s) => s,
        Err(e) => return error!("udp bind: {e}"),
    };
    let (mut answered, mut total_us, mut worst_us) = (0u32, 0u64, 0u64);
    let mut buf = [0u8; 64];
    for n in 0..20u8 {
        let sent = Instant::now();
        if let Err(e) = socket.send_to_async(&[n; 32], v4(gateway, 7)).await {
            error!("udp send: {e}");
            continue;
        }
        if let Ok(Ok((len, _))) = timeout(Duration::from_millis(500), socket.recv_from_async(&mut buf)).await
            && len == 32
            && buf[0] == n
        {
            let us = sent.elapsed().as_micros() as u64;
            answered += 1;
            total_us += us;
            worst_us = worst_us.max(us);
        }
    }
    info!("udp echo: {answered}/20, mean {} us, worst {} us", total_us / u64::from(answered.max(1)), worst_us);
}

async fn tcp_echo(gateway: Ipv4Addr) {
    let stream = match TcpStream::connect_async(v4(gateway, 7)).await {
        Ok(s) => s,
        Err(e) => return error!("tcp connect: {e}"),
    };
    let started = Instant::now();
    let (mut out, mut back) = (vec![0u8; 1024], vec![0u8; 1024]);
    let mut matched = 0usize;
    for round in 0..64u32 {
        for (i, b) in out.iter_mut().enumerate() {
            *b = (round as usize * 7 + i) as u8;
        }
        if let Err(e) = stream.write_all_async(&out).await {
            return error!("tcp write: {e}");
        }
        let mut got = 0;
        while got < back.len() {
            match timeout(Duration::from_secs(2), stream.read_async(&mut back[got..])).await {
                Ok(Ok(0)) | Err(_) => return error!("tcp echo stopped at {} bytes", matched + got),
                Ok(Ok(n)) => got += n,
                Ok(Err(e)) => return error!("tcp read: {e}"),
            }
        }
        if back == out {
            matched += back.len();
        }
    }
    info!("tcp echo: {matched} of 65536 bytes back intact in {} ms", started.elapsed().as_millis());
}

async fn names() {
    match dns::lookup_async("devkit.test").await {
        Ok(addrs) => info!("dns devkit.test: {addrs:?}"),
        Err(e) => error!("dns devkit.test: {e}"),
    }
    match dns::lookup_async("missing.example").await {
        Err(devkit_net::Error::NotFound) => info!("dns missing.example: not found, as expected"),
        other => error!("dns missing.example: {other:?}"),
    }
}

async fn upload(gateway: Ipv4Addr) {
    let stream = match TcpStream::connect_async(v4(gateway, 5001)).await {
        Ok(s) => s,
        Err(e) => return error!("upload connect: {e}"),
    };
    let chunk = vec![0x5au8; 1460];
    let started = Instant::now();
    let mut sent = 0u64;
    while started.elapsed() < Duration::from_secs(5) {
        if let Err(e) = stream.write_all_async(&chunk).await {
            return error!("upload: {e}");
        }
        sent += chunk.len() as u64;
    }
    drop(stream);
    let ms = started.elapsed().as_millis() as u64;
    info!("upload: {sent} bytes in {ms} ms, {} kbit/s", sent * 8 / ms.max(1));
}

/// Counts what each connection to port 5002 sends, with the blocking calls.
fn sink() {
    let listener = match TcpListener::bind(v4(Ipv4Addr::UNSPECIFIED, 5002)) {
        Ok(l) => l,
        Err(e) => return error!("sink: {e}"),
    };
    let mut buf = vec![0u8; 4096];
    loop {
        let Ok((stream, from)) = listener.accept() else { continue };
        let started = Instant::now();
        let mut total = 0u64;
        while let Ok(n) = stream.read(&mut buf) {
            if n == 0 {
                break;
            }
            total += n as u64;
        }
        let ms = started.elapsed().as_millis() as u64;
        info!("sink: {total} bytes from {from} in {ms} ms, {} kbit/s", total * 8 / ms.max(1));
    }
}
