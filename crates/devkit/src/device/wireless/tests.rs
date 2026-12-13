/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::time::Duration;
use std::sync::Mutex as StdMutex;
use std::sync::mpsc;
use std::vec::Vec;

use super::wifi::{
    self, BoxFuture, DisconnectReason, Error, Event, Events, Modes, PowerSave, ScanRecord, Security, State,
    StationConfig,
};
use super::*;
use crate::device::DeviceId;
use crate::executor::block_on;
use crate::sync::OnceLock;

/// What the fake radio reports when asked to join.
#[derive(Clone, Copy)]
enum Outcome {
    Join,
    Refuse(DisconnectReason),
    Nothing,
}

struct Fake {
    info: Info,
    events: OnceLock<Events>,
    outcome: StdMutex<Outcome>,
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &self.info
    }

    fn wifi(&self) -> Option<&dyn wifi::Driver> {
        Some(self)
    }
}

impl wifi::Driver for Fake {
    fn attach(&self, events: Events) {
        assert!(self.events.set(events).is_ok(), "attached twice");
    }

    fn start(&self) -> BoxFuture<'_, wifi::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn stop(&self) -> BoxFuture<'_, wifi::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn connect<'a>(&'a self, _config: &'a StationConfig<'a>) -> BoxFuture<'a, wifi::Result<()>> {
        let outcome = *self.outcome.lock().unwrap();
        Box::pin(async move {
            let events = self.events.get().unwrap();
            match outcome {
                Outcome::Join => events.connected([1, 2, 3, 4, 5, 6], 11),
                Outcome::Refuse(reason) => events.disconnected(reason),
                Outcome::Nothing => {}
            }
            Ok(())
        })
    }

    fn disconnect(&self) -> BoxFuture<'_, wifi::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn scan(&self) -> BoxFuture<'_, wifi::Result<Vec<ScanRecord>>> {
        let record = ScanRecord { ssid: b"net".to_vec(), bssid: [0; 6], channel: 1, rssi: -40, security: Security::Open };
        Box::pin(async move { Ok(vec![record]) })
    }

    fn rssi(&self) -> BoxFuture<'_, wifi::Result<i8>> {
        Box::pin(async { Ok(-50) })
    }

    fn set_power_save(&self, _mode: PowerSave) -> BoxFuture<'_, wifi::Result<()>> {
        Box::pin(async { Ok(()) })
    }
}

/// The tests share the devices, so each tells its own apart by the station's
/// ID, which no netif has.
fn fake(station: u16, outcome: Outcome) -> Wireless {
    crate::device::started();
    let wifi = wifi::Info {
        station: DeviceId::for_test(station),
        modes: Modes::STATION,
        bands: wifi::Bands::GHZ_2_4,
        securities: wifi::Securities::OPEN,
    };
    Wireless::register(Fake { info: Info { wifi: Some(wifi) }, events: OnceLock::new(), outcome: StdMutex::new(outcome) })
}

fn events(wireless: &Wireless) -> &Events {
    wireless.downcast_ref::<Fake>().unwrap().events.get().unwrap()
}

#[test]
fn connecting_waits_for_what_the_radio_reports() {
    let wifi = fake(1000, Outcome::Join).wifi().unwrap();
    block_on(async {
        assert_eq!(wifi.connect(&StationConfig::new("net", "")).await, Err(Error::Stopped));
        wifi.start().await.unwrap();
        assert_eq!(wifi.state(), State::Disconnected(None));
        wifi.connect(&StationConfig::new("net", "password")).await.unwrap();
        assert_eq!(wifi.state(), State::Connected { bssid: [1, 2, 3, 4, 5, 6], channel: 11 });
        assert_eq!(wifi.rssi().await, Ok(-50));
        wifi.disconnect().await.unwrap();
        assert_eq!(wifi.state(), State::Disconnected(Some(DisconnectReason::Requested)));
    });
}

#[test]
fn a_refusal_is_the_error_of_connect() {
    let wireless = fake(1001, Outcome::Refuse(DisconnectReason::AuthFailed));
    let wifi = wireless.wifi().unwrap();
    block_on(async {
        wifi.start().await.unwrap();
        assert_eq!(wifi.connect(&StationConfig::new("net", "password")).await, Err(Error::AuthFailed));
        *wireless.downcast_ref::<Fake>().unwrap().outcome.lock().unwrap() = Outcome::Refuse(DisconnectReason::Other(7));
        assert_eq!(
            wifi.connect(&StationConfig::new("net", "password")).await,
            Err(Error::Rejected(DisconnectReason::Other(7)))
        );
        assert_eq!(wifi.rssi().await, Err(Error::NotConnected));
    });
}

#[test]
fn passwords_out_of_range_are_refused() {
    let wifi = fake(1002, Outcome::Nothing).wifi().unwrap();
    block_on(async {
        wifi.start().await.unwrap();
        assert_eq!(wifi.connect(&StationConfig::new("net", "short")).await, Err(Error::InvalidArgument));
        let ssid = [b'a'; 33];
        let config = StationConfig { ssid: &ssid, ..StationConfig::new("", "") };
        assert_eq!(wifi.connect(&config).await, Err(Error::InvalidArgument));
    });
}

#[test]
fn reports_are_ignored_while_stopped() {
    let wireless = fake(1003, Outcome::Nothing);
    let wifi = wireless.wifi().unwrap();
    events(&wireless).connected([0; 6], 1);
    assert_eq!(wifi.state(), State::Stopped);
    block_on(async {
        assert_eq!(wifi.scan().await, Err(Error::Stopped));
        wifi.start().await.unwrap();
        assert_eq!(wifi.scan().await.unwrap().len(), 1);
    });
    events(&wireless).disconnected(DisconnectReason::Lost);
    assert_eq!(wifi.state(), State::Disconnected(Some(DisconnectReason::Lost)));
}

#[test]
fn subscriptions_hear_changes_of_devices_before_and_after_them() {
    let early = fake(1004, Outcome::Join);
    let (tx, rx) = mpsc::channel::<Event>();
    let tx = StdMutex::new(tx);
    let subscription = wifi::Wifi::subscribe(
        |info| info.wifi.is_some_and(|wifi| [DeviceId::for_test(1004), DeviceId::for_test(1005)].contains(&wifi.station)),
        move |event| tx.lock().unwrap().send(*event).unwrap(),
    );
    let late = fake(1005, Outcome::Join);
    block_on(async {
        early.wifi().unwrap().start().await.unwrap();
        late.wifi().unwrap().start().await.unwrap();
    });
    let got: Vec<Event> = (0..2).map(|_| rx.recv_timeout(Duration::from_secs(2)).expect("too few")).collect();
    assert!(got.contains(&Event { state: State::Disconnected(None), device: early.id() }), "{got:?}");
    assert!(got.contains(&Event { state: State::Disconnected(None), device: late.id() }), "{got:?}");
    drop(subscription);
    block_on(early.wifi().unwrap().stop()).unwrap();
    assert!(rx.recv_timeout(Duration::from_millis(50)).is_err());
}
