/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The drives of a device that is plugged in, as block devices.
 */

mod transport;
mod unit;

use alloc::sync::Arc;
use alloc::vec::Vec;

use devkit::device::block::BlockDevice;
use devkit::executor::timeout;
use devkit::sync::{Mutex, Signal};
use devkit::time::Duration;

use super::*;
use crate::host::{Device, Error, Result};
use transport::Transport;
use unit::Unit;

/// How long `register` waits for a drive that starts.
const SETTLE_TIMEOUT: Duration = Duration::from_secs(5);

/// What the units of an interface share, until the device is unplugged.
type SharedTransport = Arc<Mutex<Option<Transport>>>;

/// Claims the mass storage interfaces of `device`, and registers a block device
/// for each of their units: a reader for several cards has one for each slot.
/// Returns once it is known what is in them, or after 5 s. They are removed as
/// the device is unplugged. What fails is logged and left out.
pub async fn register(device: &Device) -> Vec<BlockDevice> {
    let mut blocks = Vec::new();
    for interface in device.configuration().interfaces() {
        let class = [interface.class, interface.subclass, interface.protocol];
        if class != [CLASS_STORAGE, SUBCLASS_SCSI, PROTOCOL_BULK_ONLY] || interface.alternate != 0 {
            continue;
        }
        match register_interface(device, interface.number).await {
            Ok(registered) => blocks.extend(registered),
            Err(error) => devkit::error!("storage interface {}: {error:?}", interface.number),
        }
    }
    blocks
}

async fn register_interface(device: &Device, number: u8) -> Result<Vec<BlockDevice>> {
    let mut transport = Transport::claim(device, number)?;
    let last = transport.last_unit().await?;
    let transport: SharedTransport = Arc::new(Mutex::new(Some(transport)));
    let mut blocks = Vec::new();
    let mut settled = Vec::new();
    for number in 0..=last {
        let is_settled = Arc::new(Signal::new());
        match Unit::new(&transport, number, &is_settled).await {
            Ok(Some(unit)) => {
                blocks.push(BlockDevice::register(unit));
                settled.push(is_settled);
            }
            Ok(None) => {}
            Err(error) => devkit::error!("storage unit {number}: {error:?}"),
        }
    }
    if blocks.is_empty() {
        return Ok(blocks);
    }
    let (gone, registered) = (device.clone(), blocks.clone());
    devkit::device::spawn(async move {
        gone.gone().await;
        // A transfer that runs ends by itself.
        *transport.lock_async().await = None;
        registered.iter().for_each(|block| block.remove());
    });
    let wait = async {
        for is_settled in settled {
            is_settled.wait_async().await;
        }
    };
    let _ = timeout(SETTLE_TIMEOUT, wait).await;
    Ok(blocks)
}

#[cfg(test)]
mod tests;
