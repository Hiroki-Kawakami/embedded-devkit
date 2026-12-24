/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Devices in the address space.
 */

use std::sync::Arc;

/// Registers of 32 bits, by their offset in the device's window. Called on the
/// threads of the harts, by several at a time.
pub trait Device: Send + Sync {
    /// `None` if there is no register to read.
    fn read(&self, offset: u32) -> Option<u32>;

    /// `None` if there is no register to write.
    fn write(&self, offset: u32, value: u32) -> Option<()>;

    /// Called on a thread of its own as the machine starts, for what the device
    /// does by itself until `stop`. It has to wait with a `clock::Waiter`.
    fn run(&self) {}

    /// The machine ends. May come before `run`.
    fn stop(&self) {}
}

struct Window {
    start: u32,
    len: u32,
    device: Arc<dyn Device>,
}

#[derive(Default)]
pub struct Bus {
    windows: Vec<Window>,
}

impl Bus {
    /// Panics if the window overlaps another.
    pub fn add(&mut self, start: usize, len: usize, device: Arc<dyn Device>) {
        let overlaps = |w: &Window| (w.start as usize) < start + len && start < w.start as usize + w.len as usize;
        assert!(!self.windows.iter().any(overlaps), "two devices are at {start:#x}");
        self.windows.push(Window { start: start as u32, len: len as u32, device });
    }

    pub fn devices(&self) -> impl Iterator<Item = &dyn Device> {
        self.windows.iter().map(|w| &*w.device)
    }

    fn find(&self, address: u32) -> Option<(&dyn Device, u32)> {
        let window = self.windows.iter().find(|w| address.wrapping_sub(w.start) < w.len)?;
        Some((&*window.device, address - window.start))
    }

    /// `None` if nothing is there.
    pub fn read(&self, address: u32) -> Option<u32> {
        let (device, offset) = self.find(address)?;
        device.read(offset)
    }

    /// `None` if nothing is there.
    pub fn write(&self, address: u32, value: u32) -> Option<()> {
        let (device, offset) = self.find(address)?;
        device.write(offset, value)
    }
}

/// The interrupt line of a device, which stays as it is set.
pub trait Line: Send + Sync {
    fn set(&self, on: bool);
}
