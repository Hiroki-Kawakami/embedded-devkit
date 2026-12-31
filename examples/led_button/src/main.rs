/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Blinks the board's LED, logs what its buttons do, and stops or starts the
 * blinking on a click.
 */

#![no_std]
#![no_main]

use devkit::device::input::{Action, Input, Recognizer, gestures};
use devkit::device::led::Led;
use devkit::executor::{block_on, timeout};
use devkit::sync::Signal;
use devkit::time::Duration;
use devkit::{info, warn};

devkit::entry!(main);

static CLICKED: Signal<()> = Signal::new();

fn main() -> ! {
    let _recognizer = Recognizer::subscribe(
        |_, key| key.button().and(gestures![Down, Up, Click, DoubleClick(None), LongPress(None)]),
        |event| {
            info!("button {:?}: {:?} at {} ms", event.key().button(), event.action, event.time.since_boot().as_millis());
            if event.action == Action::Click {
                CLICKED.signal(());
            }
        },
    );
    let led = Led::first();
    info!("LED: {:?}, inputs: {}", led.as_ref().map(|led| *led.info()), Input::find(|_| true).count());
    block_on(async {
        let mut blinking = true;
        let mut on = false;
        loop {
            if timeout(Duration::from_millis(500), CLICKED.wait_async()).await.is_ok() {
                blinking = !blinking;
                info!("blinking: {blinking}");
            }
            if blinking {
                on = !on;
            }
            if let Some(led) = &led
                && let Err(error) = led.set_on(0, on).await
            {
                warn!("LED: {error:?}");
            }
        }
    })
}
