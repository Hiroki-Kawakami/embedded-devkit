/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec::Vec;

use super::*;

/// Modifiers, a reserved byte, LEDs and 6 keys, as that of the specification.
#[rustfmt::skip]
const KEYBOARD: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xa1, 0x01,
    0x05, 0x07, 0x19, 0xe0, 0x29, 0xe7, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x08, 0x81, 0x02,
    0x95, 0x01, 0x75, 0x08, 0x81, 0x01,
    0x95, 0x05, 0x75, 0x01, 0x05, 0x08, 0x19, 0x01, 0x29, 0x05, 0x91, 0x02,
    0x95, 0x01, 0x75, 0x03, 0x91, 0x01,
    0x95, 0x06, 0x75, 0x08, 0x15, 0x00, 0x25, 0x65, 0x05, 0x07, 0x19, 0x00, 0x29, 0x65, 0x81, 0x00,
    0xc0,
];

/// A mouse with 12 bit axes as report 2, and media keys as report 3.
#[rustfmt::skip]
const RECEIVER: &[u8] = &[
    0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x85, 0x02, 0x09, 0x01, 0xa1, 0x00,
    0x05, 0x09, 0x19, 0x01, 0x29, 0x10, 0x15, 0x00, 0x25, 0x01, 0x95, 0x10, 0x75, 0x01, 0x81, 0x02,
    0x05, 0x01, 0x16, 0x01, 0xf8, 0x26, 0xff, 0x07, 0x75, 0x0c, 0x95, 0x02, 0x09, 0x30, 0x09, 0x31, 0x81, 0x06,
    0x15, 0x81, 0x25, 0x7f, 0x75, 0x08, 0x95, 0x01, 0x09, 0x38, 0x81, 0x06,
    0xc0, 0xc0,
    0x05, 0x0c, 0x09, 0x01, 0xa1, 0x01, 0x85, 0x03, 0x75, 0x10, 0x95, 0x02,
    0x15, 0x01, 0x26, 0xff, 0x02, 0x19, 0x01, 0x2a, 0xff, 0x02, 0x81, 0x00,
    0xc0,
];

const KEYBOARD_PAGE: u16 = 0x07;

fn values(field: &Field, report: &[u8]) -> Vec<i32> {
    field.values(report).collect()
}

#[test]
fn a_keyboard_has_modifiers_and_an_array_of_keys() {
    let reports = Reports::parse(KEYBOARD).unwrap();
    assert_eq!(reports.applications(), [Usage::new(1, 6)]);
    assert!(!reports.has_ids());
    assert_eq!(reports.length(ReportKind::Input, 0), Some(8));
    assert_eq!(reports.length(ReportKind::Output, 0), Some(1));
    assert_eq!(reports.length(ReportKind::Feature, 0), None);
    let [modifiers, leds, keys] = reports.fields() else { panic!("{reports:?}") };
    assert_eq!((modifiers.usage, modifiers.last, modifiers.is_array), (Usage::new(KEYBOARD_PAGE, 0xe0), 0xe7, false));
    assert_eq!((leds.kind, leds.usage_at(4)), (ReportKind::Output, Usage::new(8, 5)));
    let report = [0x22, 0, 4, 0, 0x65, 0x66, 0, 0];
    assert_eq!(values(modifiers, &report), [0, 1, 0, 0, 0, 1, 0, 0]);
    let selected: Vec<_> = keys.selected(&report).map(|usage| usage.id).collect();
    assert_eq!(selected, [4, 0, 0x65, 0, 0], "0x66 is past the extent");
    assert_eq!(keys.selected(&report[..4]).count(), 2);
}

#[test]
fn a_receiver_is_a_mouse_and_media_keys() {
    let reports = Reports::parse(RECEIVER).unwrap();
    assert_eq!(reports.applications(), [Usage::new(1, 2), Usage::new(0x0c, 1)]);
    assert_eq!([2, 3].map(|id| reports.length(ReportKind::Input, id)), [Some(7), Some(5)]);
    assert_eq!(reports.max_length(ReportKind::Input), 7);
    let [buttons, axes, wheel, media] = reports.fields() else { panic!("{reports:?}") };
    let (id, report) = reports.split(&[2, 0x01, 0x80, 0xff, 0x1f, 0x80, 0xfe]).unwrap();
    assert_eq!((id, buttons.report, media.report), (2, 2, 3));
    let pressed: Vec<_> = values(buttons, report).iter().enumerate().filter(|(_, v)| **v != 0).map(|(i, _)| i).collect();
    assert_eq!(pressed, [0, 15]);
    assert_eq!((axes.usage_at(0), axes.usage_at(1), axes.is_relative), (Usage::X, Usage::Y, true));
    assert_eq!(values(axes, report), [-1, -2047]);
    assert_eq!((wheel.usage, values(wheel, report)), (Usage::WHEEL, [-2].into()));
    let selected: Vec<_> = media.selected(&[0xe9, 0, 0, 0]).collect();
    assert_eq!(selected, [Usage::new(0x0c, 0xe9)]);
}

#[test]
fn usages_that_do_not_follow_each_other_are_fields_of_their_own() {
    let head = [0x05, 0x01, 0x09, 0x05, 0xa1, 0x01, 0x15, 0x00, 0x25, 0xff, 0x75, 0x08];
    let parse = |items: &[u8]| Reports::parse(&[&head[..], items, &[0xc0]].concat()).unwrap();
    // The last usage is that of all further values.
    let reports = parse(&[0x95, 0x05, 0x09, 0x30, 0x09, 0x31, 0x0b, 0xc4, 0x00, 0x02, 0x00, 0x81, 0x02]);
    let [xy, other] = reports.fields() else { panic!("{reports:?}") };
    assert_eq!((xy.count, xy.offset, xy.max), (2, 0, 255));
    assert_eq!((other.count, other.offset, other.usage_at(2)), (3, 16, Usage::new(2, 0xc4)));
    assert_eq!(values(other, &[1, 2, 3, 200, 5]), [3, 200, 5]);
    // The values of an array count through all of its usages.
    let reports = parse(&[0x95, 0x02, 0x09, 0x81, 0x09, 0x82, 0x09, 0x90, 0x81, 0x00]);
    let ids: Vec<_> = reports.fields().iter().flat_map(|field| field.selected(&[2, 1])).map(|usage| usage.id).collect();
    assert_eq!(ids, [0x82, 0x90]);
}

#[test]
fn globals_are_pushed_and_popped() {
    #[rustfmt::skip]
    let reports = Reports::parse(&[
        0x05, 0x01, 0x09, 0x04, 0xa1, 0x01, 0x75, 0x08, 0x95, 0x01, 0xa4,
        0x75, 0x10, 0x05, 0x09, 0x09, 0x01, 0x81, 0x02, 0xb4,
        0xfe, 0x02, 0x10, 0xaa, 0xbb,
        0x09, 0x30, 0x81, 0x02, 0xc0,
    ])
    .unwrap();
    let [first, second] = reports.fields() else { panic!("{reports:?}") };
    assert_eq!((first.size, first.usage), (16, Usage::button(1)));
    assert_eq!((second.size, second.offset, second.usage), (8, 16, Usage::X));
}

#[test]
fn malformed_descriptors_are_refused() {
    let malformed: [&[u8]; 8] = [
        &RECEIVER[..RECEIVER.len() - 2],
        &KEYBOARD[..KEYBOARD.len() - 1],
        &[0xc0],
        &[0xb4],
        &[0x85, 0x00],
        &[0x29, 0x05],
        &[0x77, 0xff, 0xff, 0xff, 0xff, 0x95, 0x02, 0x81, 0x02],
        &[0xfe],
    ];
    for descriptor in malformed {
        assert_eq!(Reports::parse(descriptor), None, "{descriptor:02x?}");
    }
    assert_eq!(Reports::parse(&[]), Some(Reports::default()));
}
