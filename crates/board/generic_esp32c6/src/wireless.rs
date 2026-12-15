/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The radio as the wireless device.
 */

use devkit::device::netif::Netif;
use devkit::device::wireless::Wireless;
use devkit_ieee80211::Radio;
use soc_esp32c6::wifi::Wifi;

pub fn init() {
    match Wifi::new() {
        Ok(mac) => {
            let radio = Radio::new(mac, random);
            let station = Netif::register(radio.station());
            Wireless::register(radio.with_station(station.id()));
        }
        Err(error) => devkit::error!("radio: {error:?}"),
    }
}

fn random(buffer: &mut [u8]) {
    for chunk in buffer.chunks_mut(4) {
        let word = soc_esp32c6::modem::random().to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
}
