/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Shows what devkit_ui has, one screen for each part. The color mode and the
 * rotation are kept over restarts.
 */

#![no_std]
#![no_main]

extern crate alloc;

mod screens;

use alloc::boxed::Box;

use devkit::device::display::Display;
use devkit::error;
use devkit::executor::block_on;
use devkit::thread;
use devkit::time::Duration;
use devkit_ui::{App, AppConfig, AutoRotation, Result, SavedColorMode};

use screens::{Home, StatusBar, StatusMsg};

devkit::entry!(main);

fn main() -> ! {
    devkit_harness::start();
    if !resources::mount() {
        error!("there is no text without the resources");
    }
    if let Err(e) = block_on(run()) {
        error!("{e:?}");
    }
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}

async fn run() -> Result<()> {
    let Some(display) = Display::first() else {
        error!("no display");
        return Ok(());
    };
    if let Err(e) = display.set_brightness(100).await {
        error!("brightness: {e:?}");
    }
    let mut config = AppConfig::new(&resources::TOUCH);
    config.plugins.push(Box::new(SavedColorMode::new()));
    let rotation = AutoRotation::new();
    config.plugins.push(Box::new(rotation.clone()));
    screens::set_rotation(rotation);
    let mut app = App::new(display, Home, config).await?;
    screens::set_input(app.input());
    let status = app.chrome(StatusBar::new());
    thread::Builder::new().name("clock").spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(1));
            status.post(StatusMsg::Tick);
        }
    })?;
    app.run().await
}
