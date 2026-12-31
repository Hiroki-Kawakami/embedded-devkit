/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::future::pending;
use std::string::String;
use std::sync::Mutex as StdMutex;

use devkit::device::input::{Usage, page};
use devkit::device::usb::{Controller, DeviceInfo, DevicePort};
use devkit::executor::block_on;
use devkit::hal::usb::{DeviceController, Event};

use super::*;
use crate::device::Device;
use crate::tests::use_heap;

type Written = Arc<StdMutex<Vec<(Vec<u8>, bool)>>>;

/// Takes what is written, until told that the host is gone.
#[derive(Clone, Default)]
struct Fake {
    written: Written,
    is_closed: Arc<StdMutex<bool>>,
}

impl DeviceController for Fake {
    const SPEED: Speed = Speed::Full;

    fn connect(&self) {}
    fn disconnect(&self) {}
    async fn event(&self) -> Event {
        pending().await
    }
    async fn control_in(&self, _data: &[u8], _zlp: bool) -> Result<()> {
        pending().await
    }
    async fn control_out(&self, _buffer: &mut [u8]) -> Result<usize> {
        pending().await
    }
    fn control_ack(&self) {}
    fn control_stall(&self) {}
    fn set_address(&self, _address: u8) {}
    fn open(&self, _address: u8, _kind: EndpointType, _max_packet: u16, _interval: u8) -> Result<()> {
        Ok(())
    }
    fn close(&self, _address: u8) {}
    fn set_stall(&self, _address: u8, _stall: bool) {}
    fn is_stalled(&self, _address: u8) -> bool {
        false
    }
    async fn write(&self, _address: u8, data: &[u8], zlp: bool) -> Result<()> {
        if *self.is_closed.lock().unwrap() {
            return Err(Error::Closed);
        }
        self.written.lock().unwrap().push((data.into(), zlp));
        Ok(())
    }
    async fn read(&self, _address: u8, _buffer: &mut [u8]) -> Result<usize> {
        pending().await
    }
}

impl Fake {
    fn take(&self) -> Vec<Vec<u8>> {
        self.written.lock().unwrap().drain(..).map(|(report, _)| report).collect()
    }
}

fn added<T: Function>(function: T) -> (Arc<T>, Fake) {
    use_heap();
    let fake = Fake::default();
    let info = DeviceInfo { product: String::from("Thing"), ..DeviceInfo::default() };
    let mut device = Device::new(DevicePort { controller: Controller::new(fake.clone()), info });
    (device.add(function).unwrap(), fake)
}

fn request(function: &impl Function, request_type: u8, request: u8, value: u16, data: &mut [u8]) -> Option<usize> {
    let length = data.len() as u16;
    function.control(&Setup { request_type, request, value, index: 0, length }, data)
}

fn key(id: u16) -> Usage {
    Usage::new(page::KEYBOARD, id)
}

#[test]
fn a_keyboard_sends_the_keys_that_are_held() {
    let (keyboard, fake) = added(Keyboard::new());
    block_on(async {
        keyboard.press(key(0xe1)).await.unwrap();
        keyboard.press(key(4)).await.unwrap();
        keyboard.press(key(5)).await.unwrap();
        keyboard.release(key(4)).await.unwrap();
        assert_eq!(keyboard.press(Usage::button(1)).await, Err(Error::InvalidArgument));
        assert_eq!(keyboard.press(key(1)).await, Err(Error::InvalidArgument));
    });
    let expected = [[2, 0, 0, 0, 0, 0, 0, 0], [2, 0, 4, 0, 0, 0, 0, 0], [2, 0, 4, 5, 0, 0, 0, 0], [2, 0, 5, 0, 0, 0, 0, 0]];
    assert_eq!(fake.take(), expected);

    // A host that asks gets the last one.
    let mut data = [0; 8];
    assert_eq!(request(&*keyboard, 0xa1, GET_REPORT, 0x0100, &mut data), Some(8));
    assert_eq!(data, [2, 0, 5, 0, 0, 0, 0, 0]);

    block_on(async {
        for id in 6..=11 {
            keyboard.press(key(id)).await.unwrap();
        }
        keyboard.release(key(5)).await.unwrap();
    });
    let sent = fake.take();
    assert_eq!(sent[4], [2, 0, 5, 6, 7, 8, 9, 10]);
    assert_eq!(sent[5], [2, 0, 1, 1, 1, 1, 1, 1]);
    assert_eq!(sent[6], [2, 0, 6, 7, 8, 9, 10, 11]);

    // Neither host nor keyboard know what was held before.
    *fake.is_closed.lock().unwrap() = true;
    assert_eq!(block_on(keyboard.press(key(12))), Err(Error::Closed));
    *fake.is_closed.lock().unwrap() = false;
    block_on(keyboard.press(key(13))).unwrap();
    keyboard.unconfigured();
    block_on(keyboard.press(key(14))).unwrap();
    assert_eq!(fake.take(), [[0, 0, 13, 0, 0, 0, 0, 0], [0, 0, 14, 0, 0, 0, 0, 0]]);
}

#[test]
fn a_mouse_moves_with_its_buttons_held() {
    let (mouse, fake) = added(Mouse::new());
    block_on(async {
        mouse.press(1).await.unwrap();
        mouse.move_by(-2, i16::MIN).await.unwrap();
        mouse.scroll(-1, 3).await.unwrap();
        mouse.release(1).await.unwrap();
        assert_eq!(mouse.press(6).await, Err(Error::InvalidArgument));
    });
    let expected = [
        [1, 0, 0, 0, 0, 0, 0],
        [1, 0xfe, 0xff, 1, 0x80, 0, 0],
        [1, 0, 0, 0xff, 0xff, 0, 0],
        [1, 0, 0, 0, 0, 0xff, 3],
        [0; 7],
    ];
    assert_eq!(fake.take(), expected);
}

#[test]
fn the_descriptors_are_those_of_a_boot_keyboard() {
    let (keyboard, _) = added(Keyboard::new());
    let mut data = [0; 64];
    let len = request(&*keyboard, 0x81, REQ_GET_DESCRIPTOR, 0x2200, &mut data).unwrap();
    let reports = Reports::parse(&data[..len]).unwrap();
    assert_eq!(reports.applications(), [Usage::new(1, 6)]);
    assert_eq!(reports.length(ReportKind::Input, 0), Some(8));
    let mut hid = [0; 9];
    assert_eq!(request(&*keyboard, 0x81, REQ_GET_DESCRIPTOR, 0x2100, &mut hid), Some(9));
    assert_eq!(hid, [9, 0x21, 0x11, 1, 0, 1, 0x22, len as u8, 0]);

    let mut protocol = [9];
    assert_eq!(request(&*keyboard, 0xa1, GET_PROTOCOL, 0, &mut protocol), Some(1));
    assert_eq!(protocol, [1]);
    assert_eq!(request(&*keyboard, 0x21, SET_PROTOCOL, 0, &mut []), Some(0));
    request(&*keyboard, 0xa1, GET_PROTOCOL, 0, &mut protocol);
    assert_eq!(protocol, [0]);
    assert_eq!(request(&*keyboard, 0x21, SET_IDLE, 0, &mut []), Some(0));
    assert_eq!(request(&*keyboard, 0x21, SET_IDLE, 0x0100, &mut []), None);
    let (mouse, _) = added(Mouse::new());
    assert_eq!(request(&*mouse, 0x21, SET_PROTOCOL, 0, &mut []), None);
}

/// Input report 1 of 2 bytes and 2 of 1 byte, output report 1 and feature
/// report 3.
#[rustfmt::skip]
const VENDOR: &[u8] = &[
    0x06, 0x00, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x15, 0x00, 0x26, 0xff, 0x00, 0x75, 0x08,
    0x85, 0x01, 0x95, 0x02, 0x09, 0x01, 0x81, 0x02, 0x09, 0x02, 0x91, 0x02,
    0x85, 0x02, 0x95, 0x01, 0x09, 0x03, 0x81, 0x02,
    0x85, 0x03, 0x95, 0x01, 0x09, 0x04, 0xb1, 0x02,
    0xc0,
];

#[test]
fn any_reports_go_both_ways() {
    assert!(Hid::new(&[0xc0][..]).is_none());
    let received = Arc::new(StdMutex::new(Vec::new()));
    let sink = received.clone();
    let hid = Hid::new(VENDOR)
        .unwrap()
        .on_receive(move |kind, report| sink.lock().unwrap().push((kind, Vec::from(report))))
        .on_feature(|id, data| {
            data.get_mut(..2)?.copy_from_slice(&[id, 7]);
            (id == 3).then_some(2)
        });
    let (hid, fake) = added(hid);
    block_on(async {
        hid.send(&[1, 5, 6]).await.unwrap();
        hid.send(&[2, 5]).await.unwrap();
        assert_eq!(hid.send(&[2, 5, 6]).await, Err(Error::InvalidArgument));
        assert_eq!(hid.send(&[3, 5]).await, Err(Error::InvalidArgument));
        assert_eq!(hid.send(&[]).await, Err(Error::InvalidArgument));
    });
    // The host only waits for more after a report that is not the longest.
    assert_eq!(*fake.written.lock().unwrap(), [([1, 5, 6].into(), false), ([2, 5].into(), true)]);

    let mut data = [0; 8];
    assert_eq!(request(&*hid, 0xa1, GET_REPORT, 0x0303, &mut data), Some(2));
    assert_eq!(data[..2], [3, 7]);
    assert_eq!(request(&*hid, 0xa1, GET_REPORT, 0x0304, &mut data), None);
    assert_eq!(request(&*hid, 0xa1, GET_REPORT, 0x0201, &mut data), None);
    hid.unconfigured();
    assert_eq!(request(&*hid, 0xa1, GET_REPORT, 0x0101, &mut data), Some(3));
    assert_eq!(data[..3], [1, 0, 0]);
    assert_eq!(request(&*hid, 0x21, SET_REPORT, 0x0201, &mut [1, 8, 9]), Some(0));
    assert_eq!(request(&*hid, 0x21, SET_REPORT, 0x0303, &mut [3, 4]), Some(0));
    assert_eq!(request(&*hid, 0x21, SET_REPORT, 0x0101, &mut [1, 4, 4]), None);
    assert_eq!(*received.lock().unwrap(), [(ReportKind::Output, [1, 8, 9].into()), (ReportKind::Feature, [3, 4].into())]);
}

#[test]
fn only_what_takes_output_reports_has_an_endpoint_for_them() {
    let (hid, _) = added(Hid::new(VENDOR).unwrap());
    let addresses = [&hid.input, &hid.output].map(|endpoint| endpoint.as_ref().map(Endpoint::address));
    assert_eq!(addresses, [Some(0x81), Some(0x01)]);
    assert!(hid.run().is_some());
    let (mouse, _) = added(Mouse::new());
    assert!(mouse.run().is_none());
}

/// Report 1 has the modifiers and 32 keys as bits, 2 has two media keys at a
/// time, and 3 a power key whose array starts at 0.
#[rustfmt::skip]
const LARGE: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xa1, 0x01, 0x85, 0x01, 0x05, 0x07, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01,
    0x95, 0x08, 0x19, 0xe0, 0x29, 0xe7, 0x81, 0x02, 0x95, 0x20, 0x19, 0x04, 0x29, 0x23, 0x81, 0x02, 0xc0,
    0x05, 0x0c, 0x09, 0x01, 0xa1, 0x01, 0x85, 0x02, 0x15, 0x01, 0x26, 0xff, 0x02, 0x19, 0x01, 0x2a, 0xff, 0x02,
    0x75, 0x10, 0x95, 0x02, 0x81, 0x00, 0xc0,
    0x05, 0x01, 0x09, 0x80, 0xa1, 0x01, 0x85, 0x03, 0x15, 0x00, 0x25, 0x01, 0x09, 0x81, 0x09, 0x83,
    0x75, 0x08, 0x95, 0x01, 0x81, 0x00, 0xc0,
];

#[test]
fn a_keyboard_has_the_keys_of_its_descriptor() {
    let media = |id| Usage::new(page::CONSUMER, id);
    let (keyboard, fake) = added(Keyboard::with_descriptor(LARGE).unwrap().boot_protocol(true));
    block_on(async {
        for id in 4..12 {
            keyboard.press(key(id)).await.unwrap();
        }
        keyboard.press(key(0xe2)).await.unwrap();
        keyboard.press(media(0xe9)).await.unwrap();
        keyboard.press(Usage::new(page::GENERIC_DESKTOP, 0x83)).await.unwrap();
        assert_eq!(keyboard.press(key(0x24)).await, Err(Error::InvalidArgument));
        assert_eq!(keyboard.press(media(0x300)).await, Err(Error::InvalidArgument));
    });
    let sent = fake.take();
    assert_eq!(sent[7..], [&[1, 0, 0xff, 0, 0, 0][..], &[1, 4, 0xff, 0, 0, 0], &[2, 0xe9, 0, 0, 0], &[3, 1]]);
    block_on(keyboard.release_all()).unwrap();
    assert_eq!(fake.take(), [&[1, 0, 0, 0, 0, 0][..], &[2, 0, 0, 0, 0], &[3, 2]], "0 is a key of report 3");

    // The other keys are not for a host that wants the boot protocol.
    assert_eq!(request(&*keyboard, 0x21, SET_PROTOCOL, 0, &mut []), Some(0));
    let mut data = [9; 8];
    assert_eq!(request(&*keyboard, 0xa1, GET_REPORT, 0x0100, &mut data), Some(8));
    assert_eq!(data, [0; 8]);
    block_on(async {
        keyboard.press(key(0xe1)).await.unwrap();
        keyboard.press(key(4)).await.unwrap();
        keyboard.press(media(0xe9)).await.unwrap();
    });
    assert_eq!(fake.take()[1..], [[2, 0, 4, 0, 0, 0, 0, 0]; 2]);
    keyboard.unconfigured();
    block_on(keyboard.press(key(4))).unwrap();
    assert_eq!(fake.take(), [[1, 0, 1, 0, 0, 0]]);

    // One key as an array that has no value left for none.
    let full = [0x05, 0x01, 0x09, 0x80, 0xa1, 0x01, 0x15, 0, 0x25, 1, 0x09, 0x81, 0x09, 0x83, 0x75, 1, 0x95, 1, 0x81, 0, 0xc0];
    assert!(Keyboard::with_descriptor(full.to_vec()).is_none());
}

/// 16 buttons, and X, Y and a wheel of 8 bits.
#[rustfmt::skip]
const SMALL_STEPS: &[u8] = &[
    0x05, 0x01, 0x09, 0x02, 0xa1, 0x01,
    0x05, 0x09, 0x19, 0x01, 0x29, 0x10, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x10, 0x81, 0x02,
    0x05, 0x01, 0x15, 0x81, 0x25, 0x7f, 0x75, 0x08, 0x95, 0x03, 0x09, 0x30, 0x09, 0x31, 0x09, 0x38, 0x81, 0x06,
    0xc0,
];

#[test]
fn a_mouse_has_the_buttons_and_axes_of_its_descriptor() {
    let (mouse, fake) = added(Mouse::with_descriptor(SMALL_STEPS).unwrap().boot_protocol(true));
    block_on(async {
        mouse.press(16).await.unwrap();
        mouse.move_by(300, -5).await.unwrap();
        assert_eq!(mouse.press(17).await, Err(Error::InvalidArgument));
        assert_eq!(mouse.scroll(1, 1).await, Err(Error::InvalidArgument));
    });
    let expected = [[0, 0x80, 0, 0, 0], [0, 0x80, 127, 0xfb, 0], [0, 0x80, 127, 0, 0], [0, 0x80, 46, 0, 0]];
    assert_eq!(fake.take(), expected);
    assert_eq!(request(&*mouse, 0x21, SET_PROTOCOL, 0, &mut []), Some(0));
    block_on(async {
        mouse.press(1).await.unwrap();
        mouse.move_by(-128, 0).await.unwrap();
        mouse.scroll(1, 0).await.unwrap();
    });
    assert_eq!(fake.take(), [[1, 0, 0], [1, 0x81, 0], [1, 0xff, 0], [1, 0, 0]]);
}

#[test]
fn a_mouse_moves_once_in_the_boot_protocol_however_many_reports_have_its_axes() {
    #[rustfmt::skip]
    let descriptor = [
        0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x15, 0x81, 0x25, 0x7f, 0x75, 0x08, 0x95, 0x01,
        0x85, 0x01, 0x09, 0x30, 0x81, 0x06, 0x85, 0x02, 0x09, 0x31, 0x81, 0x06, 0xc0,
    ];
    let (mouse, fake) = added(Mouse::with_descriptor(descriptor.to_vec()).unwrap().boot_protocol(true));
    block_on(mouse.move_by(3, 4)).unwrap();
    assert_eq!(fake.take(), [[1, 3], [2, 4]]);
    assert_eq!(request(&*mouse, 0x21, SET_PROTOCOL, 0, &mut []), Some(0));
    block_on(mouse.move_by(3, 4)).unwrap();
    assert_eq!(fake.take(), [[0, 3, 4]]);
}
