/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::string::String;
use std::format;
use std::sync::{Once, mpsc};

use devkit::device::input::{Change, Subscription};
use devkit::executor::block_on;

use super::*;
use crate::Setup;
use crate::host::tests::{Fake, arrived};
use crate::request::REQ_GET_DESCRIPTOR;

/// A boot keyboard that is also a mouse and has media keys, with an endpoint of
/// 8 bytes, and an interface that only its application knows.
#[rustfmt::skip]
const CONFIG: &[u8] = &[
    9, 2, 59, 0, 2, 1, 0, 0x80, 50,
    9, 4, 0, 0, 1, 3, 1, 1, 0,
    9, 0x21, 0x11, 1, 0, 1, 0x22, REPORTS.len() as u8, 0,
    7, 5, 0x81, 3, 8, 0, 1,
    9, 4, 1, 0, 1, 3, 0, 0, 0,
    9, 0x21, 0x11, 1, 0, 1, 0x22, VENDOR.len() as u8, 0,
    7, 5, 0x82, 3, 64, 0, 1,
];

#[rustfmt::skip]
const REPORTS: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xa1, 0x01, 0x85, 0x01,
    0x05, 0x07, 0x19, 0xe0, 0x29, 0xe7, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x08, 0x81, 0x02,
    0x95, 0x03, 0x75, 0x08, 0x25, 0x65, 0x19, 0x00, 0x29, 0x65, 0x81, 0x00, 0xc0,
    0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x85, 0x02,
    0x05, 0x09, 0x19, 0x01, 0x29, 0x03, 0x25, 0x01, 0x75, 0x01, 0x95, 0x03, 0x81, 0x02, 0x95, 0x05, 0x81, 0x01,
    0x05, 0x01, 0x09, 0x30, 0x09, 0x31, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7f, 0x75, 0x08, 0x95, 0x03, 0x81, 0x06, 0xc0,
    0x05, 0x0c, 0x09, 0x01, 0xa1, 0x01, 0x85, 0x03,
    0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x02, 0x09, 0xe9, 0x09, 0xea, 0x81, 0x02, 0x95, 0x06, 0x81, 0x01, 0xc0,
];

#[rustfmt::skip]
const VENDOR: &[u8] = &[
    0x06, 0x00, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x15, 0x00, 0x26, 0xff, 0x00,
    0x75, 0x08, 0x95, 0x40, 0x09, 0x01, 0x81, 0x02, 0xc0,
];

fn answer(setup: &Setup) -> Option<&'static [u8]> {
    match (setup.request_type, setup.request, setup.index) {
        (0x81, REQ_GET_DESCRIPTOR, 0) if setup.value == 0x2200 => Some(REPORTS),
        (0x81, REQ_GET_DESCRIPTOR, 1) if setup.value == 0x2200 => Some(VENDOR),
        // It has its reason not to take SET_IDLE.
        (0x21, 0x0b, 0) => Some(&[]),
        _ => None,
    }
}

fn started() {
    static START: Once = Once::new();
    START.call_once(|| devkit::device::start().unwrap());
}

fn log(inputs: &[Input]) -> (Subscription, mpsc::Receiver<String>) {
    let (tx, rx) = mpsc::channel();
    let ids: Vec<_> = inputs.iter().map(|input| (input.id(), input.info().kind)).collect();
    let subscription = Input::subscribe(
        |_| true,
        move |report| {
            let Some((_, kind)) = ids.iter().find(|(id, _)| *id == report.device) else { return };
            let text = match report.change {
                Change::Key { key, pressed } => format!("{:#x} {}", key.usage.unwrap().id, if pressed { "on" } else { "off" }),
                Change::Axes(values) => format!("{:?}", values.iter().map(|(usage, by)| (usage.id, *by)).collect::<Vec<_>>()),
                Change::Contacts(_) => unreachable!(),
            };
            tx.send(format!("{kind:?} {text}")).unwrap();
        },
    );
    (subscription, rx)
}

#[test]
fn an_interface_that_is_several_devices_is_several_inputs() {
    started();
    let fake = Fake::default();
    fake.change(|state| {
        state.config = Some(CONFIG);
        state.answer = Some(answer);
    });
    let host = fake.host();
    let mut watch = host.watch();
    fake.plug(true);
    let device = arrived(&mut watch);
    let inputs = block_on(register(&device));
    let kinds: Vec<_> = inputs.iter().map(|input| input.info().kind).collect();
    assert_eq!(kinds, [Kind::Keyboard, Kind::Mouse, Kind::Other]);
    assert_eq!(fake.change(|state| state.log.iter().flatten().filter(|(request, _)| *request == 0x0b).count()), 1);
    // The other interface is left to those that know it.
    assert_eq!(device.claim(0).err(), Some(Error::InUse));
    let vendor = block_on(Hid::claim(&device, 1)).unwrap();
    assert_eq!(vendor.reports().max_length(ReportKind::Input), 64);
    assert_eq!(block_on(Hid::claim(&device, 2)).err(), Some(Error::NotFound));

    let mut elements = Vec::new();
    inputs.iter().for_each(|input| input.info().elements(|element| elements.push(element)));
    let axis = |usage| Element::Axis(Axis { usage, range: Range::Relative });
    let volume = |id| Usage::new(page::CONSUMER, id);
    let expected = [
        Element::Keys { page: page::KEYBOARD, first: 0xe0, last: 0xe7 },
        Element::Keys { page: page::KEYBOARD, first: 1, last: 0x65 },
        Element::Keys { page: page::BUTTON, first: 1, last: 3 },
        axis(Usage::X),
        axis(Usage::Y),
        axis(Usage::WHEEL),
        Element::Keys { page: page::CONSUMER, first: 0xe9, last: 0xea },
    ];
    assert_eq!(elements, expected);
    assert!(inputs[2].info().has_key(volume(0xea)));

    let (_subscription, log) = log(&inputs);
    let send = |report: &[u8], expected: &[&str]| {
        fake.change(|state| state.data.extend(report));
        for expected in expected {
            assert_eq!(log.recv_timeout(Duration::from_secs(5)).as_deref(), Ok(*expected), "{report:?}");
        }
        fake.until(|state| state.data.is_empty());
        std::thread::sleep(Duration::from_millis(5));
        assert_eq!(log.try_recv(), Err(mpsc::TryRecvError::Empty), "{report:?}");
    };
    send(&[1, 0x02, 4, 0, 0], &["Keyboard 0xe1 on", "Keyboard 0x4 on"]);
    send(&[1, 0x02, 4, 0, 0], &[]);
    send(&[2, 0x01, 0xff, 0, 2], &["Mouse [(48, -1), (56, 2)]", "Mouse 0x1 on"]);
    send(&[3, 0x02], &["Other 0xea on"]);
    // Neither the reports of others nor too many keys release what is held.
    send(&[1, 0x00, 1, 1, 1], &["Keyboard 0xe1 off"]);
    send(&[1, 0x00, 5, 6, 0], &["Keyboard 0x4 off", "Keyboard 0x5 on", "Keyboard 0x6 on"]);
    send(&[9, 1, 2, 3], &[]);
    send(&[3, 0x00], &["Other 0xea off"]);
    assert_eq!(inputs[0].is_pressed(Usage::new(page::KEYBOARD, 5)), Ok(true));
    assert_eq!(inputs[1].is_pressed(Usage::button(1)), Ok(true));

    drop(vendor);
    fake.plug(false);
    let mut released: Vec<_> = (0..3).map(|_| log.recv_timeout(Duration::from_secs(5)).unwrap()).collect();
    released.sort();
    assert_eq!(released, ["Keyboard 0x5 off", "Keyboard 0x6 off", "Mouse 0x1 off"]);
    // A watch has the device that left until it is asked.
    drop((device, watch));
    // All that the inputs had of it is let go.
    fake.until(|state| state.open_pipes().is_empty());
    assert!(inputs.iter().all(Input::is_removed));
}

#[test]
fn an_interface_is_free_once_its_inputs_are_removed() {
    started();
    let fake = Fake::default();
    fake.change(|state| {
        state.config = Some(CONFIG);
        state.answer = Some(answer);
    });
    let host = fake.host();
    fake.plug(true);
    let device = arrived(&mut host.watch());
    let inputs = block_on(register(&device));
    // Each has begun to run once a report of it was told.
    let (_subscription, log) = log(&inputs);
    for report in [&[1, 1, 0, 0, 0][..], &[2, 1, 0, 0, 0], &[3, 1]] {
        fake.change(|state| state.data.extend(report));
        log.recv_timeout(Duration::from_secs(5)).unwrap();
    }
    inputs.iter().for_each(Input::remove);
    let end = Instant::now() + Duration::from_secs(5);
    drop(inputs);
    while device.claim(0).is_err() {
        assert!(Instant::now() < end, "the interface is still claimed");
        std::thread::sleep(Duration::from_millis(1));
    }
}
