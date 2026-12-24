/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The display of the simulator, of one layer that covers the screen.
 */

#![no_std]

extern crate alloc;

use alloc::vec;
use core::ptr::null_mut;

use devkit::device::display::{Driver, Format, Formats, Info, LayerConfig, LayerInfo, Layout, Scanout, Size};
use devkit::device::{Error, Mount, Result};
use devkit::hal;
use devkit::heap::Caps;
use devkit::reg::{R, Reg, W};
use devkit::sync::{Mutex, Signal};
use soc::interrupt::Interrupt;

#[allow(dead_code)]
mod protocol;

const fn reg<A>(offset: usize) -> Reg<u32, A> {
    unsafe { Reg::new(protocol::ADDRESS + offset) }
}

const WIDTH: Reg<u32, W> = reg(protocol::WIDTH);
const HEIGHT: Reg<u32, W> = reg(protocol::HEIGHT);
const FORMAT: Reg<u32, W> = reg(protocol::FORMAT);
const PITCH: Reg<u32, W> = reg(protocol::PITCH);
const BUFFER: Reg<u32, W> = reg(protocol::BUFFER);
const CONTROL: Reg<u32, W> = reg(protocol::CONTROL);
const SCANNING: Reg<u32, R> = reg(protocol::SCANNING);
const FRAMES: Reg<u32, R> = reg(protocol::FRAMES);
const INTERRUPT_CLEAR: Reg<u32, W> = reg(protocol::INTERRUPT_CLEAR);
const BRIGHTNESS: Reg<u32, W> = reg(protocol::BRIGHTNESS);

const ALIGN: usize = 4;

/// A frame started, or the display stopped.
static FRAME: Signal<()> = Signal::new();
static WAITERS: Mutex<()> = Mutex::new(());

pub struct SimDisplay {
    info: Info,
    _interrupt: Interrupt,
}

impl SimDisplay {
    /// `InUse` if there is one already.
    pub fn new(size: Size, ppi: u16) -> hal::Result<Self> {
        let interrupt = unsafe { Interrupt::new(protocol::INTERRUPT, None, frame_started, null_mut()) }?;
        WIDTH.write_value(size.width.into());
        HEIGHT.write_value(size.height.into());
        interrupt.enable();
        let formats = Formats::of(&[Format::Rgb565, Format::Bgr888]);
        let layer = LayerInfo { formats, placement: false, alpha: false };
        Ok(Self { info: Info { size, ppi, layers: vec![layer], mount: None }, _interrupt: interrupt })
    }

    pub fn with_mount(mut self, mount: Mount) -> Self {
        self.info.mount = Some(mount);
        self
    }
}

impl Drop for SimDisplay {
    fn drop(&mut self) {
        CONTROL.write_value(0);
    }
}

impl Driver for SimDisplay {
    fn info(&self) -> &Info {
        &self.info
    }

    fn layout(&self, _layer: usize, format: Format, size: Size) -> Result<Layout> {
        let pitch = format.row_bytes(size.width);
        let len = pitch * usize::from(size.height);
        Ok(Layout { format, size, pitch, len, align: ALIGN, caps: Caps::DMA })
    }

    async fn start(&self) -> Result<()> {
        CONTROL.write_value(1);
        Ok(())
    }

    async fn stop(&self) -> Result<()> {
        CONTROL.write_value(0);
        FRAME.signal(());
        Ok(())
    }

    async fn configure(&self, _layer: usize, _config: &LayerConfig, scanout: &Scanout) -> Result<()> {
        FORMAT.write_value(match scanout.format {
            Format::Rgb565 => protocol::FORMAT_RGB565,
            Format::Bgr888 => protocol::FORMAT_BGR888,
            _ => return Err(Error::Unsupported),
        });
        PITCH.write_value(scanout.pitch as u32);
        BUFFER.write_value(scanout.address as u32);
        Ok(())
    }

    async fn present(&self, layer: usize, scanout: &Scanout) -> Result<()> {
        self.configure(layer, &LayerConfig::default(), scanout).await
    }

    fn scanning(&self, _layer: usize) -> Option<usize> {
        Some(SCANNING.read() as usize).filter(|&address| address != 0)
    }

    async fn wait_frame(&self) -> Result<()> {
        let last = FRAMES.read();
        // `FRAME` wakes one waiter, which lets the next one look.
        let _waiting = WAITERS.lock_async().await;
        while FRAMES.read() == last {
            if self.scanning(0).is_none() {
                return Err(Error::InvalidArgument);
            }
            FRAME.wait_async().await;
        }
        Ok(())
    }

    async fn set_brightness(&self, level: u8) -> Result<()> {
        BRIGHTNESS.write_value(level.into());
        Ok(())
    }
}

unsafe fn frame_started(_: *mut ()) {
    INTERRUPT_CLEAR.write_value(1);
    FRAME.signal(());
}
