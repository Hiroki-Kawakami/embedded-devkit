/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Counts the times the board started, and keeps a greeting, in the partition
 * `nvs`.
 */

#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::String;

use devkit::executor::block_on;
use devkit::{error, info, warn};
use devkit_nvs::{Error, Key, Nvs};

devkit::entry!(main);

const BOOTS: Key<u32> = Key::new("boots");
const GREETING: Key<String> = Key::new("greeting");
const BLOCK_SIZE: usize = 4096;

async fn open() -> Result<Nvs, Error> {
    match Nvs::open("nvs").await {
        Err(Error::Unformatted) => {
            warn!("the partition holds something else; formatting it");
            Nvs::format("nvs", BLOCK_SIZE).await?;
            Nvs::open("nvs").await
        }
        result => result,
    }
}

fn main() -> ! {
    block_on(async {
        let nvs = match open().await {
            Ok(nvs) => nvs,
            Err(e) => return error!("open: {e:?}"),
        };
        let settings = nvs.namespace("example").unwrap();
        let boots = settings.get(BOOTS).await.ok().flatten().unwrap_or(0) + 1;
        let greeting = match settings.get(GREETING).await {
            Ok(Some(greeting)) => greeting,
            _ => String::from("hello"),
        };
        settings.set(BOOTS, &boots);
        settings.set(GREETING, &greeting);
        match settings.commit().await {
            Ok(()) => info!("{greeting}, started {boots} times"),
            Err(e) => error!("commit: {e:?}"),
        }
    });
    loop {
        devkit::thread::sleep(devkit::time::Duration::from_secs(1));
    }
}
