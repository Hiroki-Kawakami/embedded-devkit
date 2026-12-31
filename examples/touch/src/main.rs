/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Draws where fingers touch the board's display, a color for each, and logs
 * where each comes down and leaves. A new touch clears the screen.
 */

#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;

use devkit::device::display::{Buffer, Display, Format, LayerConfig, Size};
use devkit::device::input::{Change, ChipAxis, Contact, Input, MappingAxis, Surface};
use devkit::executor::block_on;
use devkit::heap::Caps;
use devkit::sync::channel;
use devkit::time::Duration;
use devkit::{error, info, warn};

devkit::entry!(main);

const MAX_CONTACTS: usize = 10;
const DOT: u16 = 15;
const BACKGROUND: u16 = 0x2104;
const BORDER: u16 = 0xffff;
const COLORS: [u16; 6] = [0xf800, 0x07e0, 0x001f, 0xffe0, 0x07ff, 0xf81f];

#[derive(Clone, Copy)]
struct Sample {
    contacts: [Contact; MAX_CONTACTS],
    count: usize,
}

impl Sample {
    fn contacts(&self) -> &[Contact] {
        &self.contacts[..self.count]
    }
}

#[derive(Clone, Copy)]
enum Draw {
    Clear,
    Dot(u16, u16, u16),
}

fn main() -> ! {
    devkit_harness::start();
    let surface = Input::find(|info| info.surface.is_some()).next().and_then(|touch| touch.info().surface);
    let (Some(display), Some(surface)) = (Display::first(), surface) else {
        error!("no display or no touch panel");
        loop {
            devkit::thread::sleep(Duration::from_secs(1));
        }
    };
    let screen = display.info().size;
    info!("touch: {surface:?}");
    if surface.display.is_none_or(|m| m.display != display.id()) {
        warn!("the touch panel is not on the display");
    }

    let (tx, rx) = channel(64);
    let _subscription = Input::subscribe(
        |info| info.surface.is_some(),
        move |report| {
            let Change::Contacts(contacts) = report.change else { return };
            let mut copy = Sample { contacts: [Contact::default(); MAX_CONTACTS], count: contacts.len().min(MAX_CONTACTS) };
            copy.contacts[..copy.count].copy_from_slice(&contacts[..copy.count]);
            let _ = tx.try_send(copy);
        },
    );

    block_on(async {
        let layout = display.layout(0, Format::Rgb565, screen).unwrap();
        let mut front = layout.allocate(Caps::empty()).unwrap();
        let mut back = layout.allocate(Caps::empty()).unwrap();
        draw(&mut front, &[Draw::Clear]);
        draw(&mut back, &[Draw::Clear]);
        display.configure(&LayerConfig::default(), front).await.unwrap();
        display.start().await.unwrap();
        display.set_brightness(60).await.unwrap();

        let mut last = Sample { contacts: [Contact::default(); MAX_CONTACTS], count: 0 };
        let mut missing = Vec::new();
        while let Some(sample) = rx.recv_async().await {
            let mut new = Vec::new();
            for sample in core::iter::once(sample).chain(core::iter::from_fn(|| rx.try_recv())) {
                if last.count == 0 && sample.count > 0 {
                    new.clear();
                    new.push(Draw::Clear);
                }
                log_changes(&surface, screen, &last, &sample);
                for contact in sample.contacts() {
                    if let Some((x, y)) = to_screen(&surface, screen, contact) {
                        new.push(Draw::Dot(x, y, COLORS[usize::from(contact.id) % COLORS.len()]));
                    }
                }
                last = sample;
            }
            if new.is_empty() {
                continue;
            }
            missing.extend_from_slice(&new);
            draw(&mut back, &missing);
            back = display.present(back).await.unwrap();
            missing = new;
        }
    });
    loop {
        devkit::thread::sleep(Duration::from_secs(1));
    }
}

fn log_changes(touch: &Surface, screen: Size, last: &Sample, sample: &Sample) {
    for contact in sample.contacts().iter().filter(|c| !last.contacts().iter().any(|l| l.id == c.id)) {
        info!("{} down at {},{} on the chip, {:?} on the screen", contact.id, contact.x, contact.y, to_screen(touch, screen, contact));
    }
    for contact in last.contacts().iter().filter(|l| !sample.contacts().iter().any(|c| c.id == l.id)) {
        info!("{} up at {},{} on the chip, {:?} on the screen", contact.id, contact.x, contact.y, to_screen(touch, screen, contact));
    }
}

fn to_screen(touch: &Surface, screen: Size, contact: &Contact) -> Option<(u16, u16)> {
    let mapping = touch.display?;
    Some((along(mapping.x, contact, screen.width)?, along(mapping.y, contact, screen.height)?))
}

/// The pixel whose span from `edges.0` to `edges.1` has the middle of the
/// chip's coordinate.
fn along(axis: MappingAxis, contact: &Contact, length: u16) -> Option<u16> {
    let value = i32::from(match axis.from {
        ChipAxis::X => contact.x,
        ChipAxis::Y => contact.y,
    });
    let (a, b) = (i32::from(axis.edges.0), i32::from(axis.edges.1));
    let (mut num, mut den) = ((2 * (value - a) + 1) * i32::from(length), 2 * (b - a));
    if den < 0 {
        (num, den) = (-num, -den);
    }
    u16::try_from(num.div_euclid(den)).ok().filter(|&p| p < length)
}

fn draw(buffer: &mut Buffer, draws: &[Draw]) {
    let layout = *buffer.layout();
    let (width, height) = (layout.size.width, layout.size.height);
    let pixels = buffer.pixels_mut();
    let mut put = |x: u16, y: u16, color: u16| {
        let at = usize::from(y) * layout.pitch + usize::from(x) * 2;
        pixels[at..at + 2].copy_from_slice(&color.to_le_bytes());
    };
    for draw in draws {
        match *draw {
            Draw::Clear => {
                for y in 0..height {
                    for x in 0..width {
                        let edge = x < 2 || y < 2 || x >= width - 2 || y >= height - 2;
                        put(x, y, if edge { BORDER } else { BACKGROUND });
                    }
                }
            }
            Draw::Dot(cx, cy, color) => {
                let (x0, y0) = (cx.saturating_sub(DOT / 2), cy.saturating_sub(DOT / 2));
                for y in y0..(y0 + DOT).min(height) {
                    for x in x0..(x0 + DOT).min(width) {
                        put(x, y, color);
                    }
                }
            }
        }
    }
    buffer.writeback_all();
}
