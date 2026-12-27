/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::mpsc;

use devkit::device::display::Size;
use devkit::device::touch::{Axis, ChipAxis, Driver, Info, Mapping, Samples};
use devkit::device;

use super::*;

struct Panel(Info);

impl Driver for Panel {
    fn info(&self) -> &Info {
        &self.0
    }

    async fn run(&self, _: &Samples) {}
}

fn on_drivers<T: Send + 'static>(future: impl Future<Output = T> + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    device::spawn(async move { tx.send(future.await).unwrap() });
    rx.recv_timeout(core::time::Duration::from_secs(20)).expect("it does not end")
}

// One test, as they would share the fingers.
#[test]
fn commands_touch_the_panel() {
    device::start(device::Config::default()).unwrap();
    let error = |text: &str| Err(text.into());
    let ok = Ok(String::new());

    // The panel is only registered while the command waits for it. A pad is none.
    let size = Size::new(10, 20);
    let pad = Touch::register(Panel(Info { size, max_contacts: 2, display: None })).unwrap();
    let (tx, first) = mpsc::channel();
    device::spawn(async move { tx.send(down(1, 2, None).await).unwrap() });
    std::thread::sleep(core::time::Duration::from_millis(20));
    let (tx, samples) = mpsc::channel();
    let _subscription = Touch::subscribe(on_display(), move |sample| {
        tx.send(sample.contacts.iter().map(|c| (c.x, c.y, c.id)).collect::<Vec<_>>()).unwrap();
    });
    let axis = |from, end| Axis { from, edges: (0, end) };
    // Any ID will do, as nothing looks for the display.
    let display = Mapping { display: pad.id(), x: axis(ChipAxis::X, 10), y: axis(ChipAxis::Y, 20) };
    Touch::register(Panel(Info { size, max_contacts: 2, display: Some(display) })).unwrap();
    assert_eq!(first.recv_timeout(core::time::Duration::from_secs(20)).unwrap(), ok);

    assert_eq!(on_drivers(r#move(3, 4, None)), ok);
    assert_eq!(on_drivers(tap(5, 6, Some(1))), ok);
    assert_eq!(on_drivers(down(10, 0, None)), error("10,0 is not on the touch panel of 10x20"));
    assert_eq!(on_drivers(up(Some(1))), error("finger 1 does not touch"));
    assert_eq!(on_drivers(down(7, 8, Some(2))), ok);
    assert_eq!(on_drivers(down(9, 9, Some(3))), error("the touch panel takes 2 fingers"));
    assert_eq!(on_drivers(up(None)), ok);
    assert_eq!(on_drivers(up(Some(2))), ok);
    let expected: [&[_]; 7] = [
        &[(1, 2, 0)],
        &[(3, 4, 0)],
        &[(3, 4, 0), (5, 6, 1)],
        &[(3, 4, 0)],
        &[(3, 4, 0), (7, 8, 2)],
        &[(7, 8, 2)],
        &[],
    ];
    assert_eq!(samples.try_iter().collect::<Vec<_>>(), expected);
}
