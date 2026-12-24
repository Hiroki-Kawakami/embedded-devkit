/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A panel on a MIPI DSI host in video mode, as a display of one layer that
 * covers the screen.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

use alloc::vec;
use core::future::Future;

use devkit::device::display::{
    Brightness, Driver, Format, Formats, Info, LayerConfig, LayerInfo, Layout, Scanout, Size,
};
use devkit::device::{Error, Mount, Result};
use devkit::hal::mipi_dsi::{self, Host, Link, Scanout as _, Timing, Video};
use devkit::heap::Caps;
use devkit::sync::{Mutex, Spinlock};

/// The DMA of hosts reads whole words of 8 bytes, at the start of a cache
/// line.
const ALIGN: usize = 64;
const WORD: usize = 8;

/// What a driver of a panel tells, and does over the link.
pub trait Panel: Send + Sync + 'static {
    fn size(&self) -> Size;

    fn ppi(&self) -> u16;

    /// Of buffers, which are `Rgb565` or `Bgr888`.
    fn formats(&self) -> Formats;

    fn link(&self, format: Format) -> Link;

    /// Without the size, which is `size`.
    fn timing(&self, format: Format) -> Timing;

    /// After a reset of the panel, or to change its format: sets it up for
    /// pixels of `format` and turns it on.
    fn init<H: Host>(&self, host: &mut H, format: mipi_dsi::Format) -> impl Future<Output = Result<()>> + Send;
}

/// A display without a way to set how bright it is.
pub struct NoBrightness;

impl Brightness for NoBrightness {
    async fn set(&self, _level: u8) -> Result<()> {
        Err(Error::Unsupported)
    }
}

struct State<H: Host> {
    host: H,
    shown: Option<Scanout>,
    started: bool,
}

/// Changing the format of buffers sets the panel up again, with the
/// brightness at 0 meanwhile.
pub struct MipiDsiDisplay<H: Host, P, B = NoBrightness> {
    info: Info,
    panel: P,
    brightness: B,
    level: Spinlock<Option<u8>>,
    state: Mutex<State<H>>,
    scanout: Spinlock<Option<H::Scanout>>,
}

impl<H: Host, P: Panel> MipiDsiDisplay<H, P> {
    pub fn new(host: H, panel: P) -> Self {
        let layer = LayerInfo { formats: panel.formats(), placement: false, alpha: false };
        Self {
            info: Info { size: panel.size(), ppi: panel.ppi(), layers: vec![layer], mount: None },
            panel,
            brightness: NoBrightness,
            level: Spinlock::new(None),
            state: Mutex::new(State { host, shown: None, started: false }),
            scanout: Spinlock::new(None),
        }
    }
}

impl<H: Host, P: Panel, B> MipiDsiDisplay<H, P, B> {
    pub fn with_brightness<C: Brightness>(self, brightness: C) -> MipiDsiDisplay<H, P, C> {
        MipiDsiDisplay {
            info: self.info,
            panel: self.panel,
            brightness,
            level: self.level,
            state: self.state,
            scanout: self.scanout,
        }
    }

    pub fn with_mount(mut self, mount: Mount) -> Self {
        self.info.mount = Some(mount);
        self
    }
}

fn link_format(format: Format) -> Result<mipi_dsi::Format> {
    match format {
        Format::Rgb565 => Ok(mipi_dsi::Format::Rgb565),
        Format::Bgr888 => Ok(mipi_dsi::Format::Rgb888),
        _ => Err(Error::Unsupported),
    }
}

impl<H: Host, P: Panel, B: Brightness> MipiDsiDisplay<H, P, B> {
    async fn start_video(&self, state: &mut State<H>, shown: &Scanout) -> Result<()> {
        let format = link_format(shown.format)?;
        state.host.open(&self.panel.link(shown.format)).await?;
        self.panel.init(&mut state.host, format).await?;
        let timing = Timing { width: self.info.size.width, height: self.info.size.height, ..self.panel.timing(shown.format) };
        let scanout = state.host.start_video(&Video { timing, format }, shown.address).await?;
        self.scanout.with(|video| *video = Some(scanout));
        Ok(())
    }

    fn stop_video(&self, state: &mut State<H>) {
        self.scanout.with(|video| *video = None);
        state.host.close();
    }

    async fn restart(&self, state: &mut State<H>, shown: &Scanout) -> Result<()> {
        let level = self.level.with(|level| *level);
        if level.is_some() {
            self.brightness.set(0).await?;
        }
        self.stop_video(state);
        self.start_video(state, shown).await?;
        if let Some(level) = level {
            self.brightness.set(level).await?;
        }
        Ok(())
    }
}

impl<H: Host, P: Panel, B: Brightness> Driver for MipiDsiDisplay<H, P, B> {
    fn info(&self) -> &Info {
        &self.info
    }

    fn layout(&self, _layer: usize, format: Format, size: Size) -> Result<Layout> {
        let pitch = format.row_bytes(size.width);
        let len = pitch * usize::from(size.height);
        if !len.is_multiple_of(WORD) {
            return Err(Error::Unsupported);
        }
        Ok(Layout { format, size, pitch, len, align: ALIGN, caps: Caps::DMA })
    }

    async fn start(&self) -> Result<()> {
        let mut state = self.state.lock_async().await;
        let shown = state.shown.ok_or(Error::InvalidArgument)?;
        let result = self.start_video(&mut state, &shown).await;
        if result.is_err() {
            self.stop_video(&mut state);
        }
        state.started = result.is_ok();
        result
    }

    async fn stop(&self) -> Result<()> {
        let mut state = self.state.lock_async().await;
        self.stop_video(&mut state);
        state.started = false;
        state.shown = None;
        Ok(())
    }

    async fn configure(&self, _layer: usize, _config: &LayerConfig, scanout: &Scanout) -> Result<()> {
        let mut state = self.state.lock_async().await;
        let same = state.shown.is_some_and(|shown| shown.format == scanout.format);
        state.shown = Some(*scanout);
        if !state.started {
            return Ok(());
        }
        if same {
            self.scanout.with(|video| {
                if let Some(video) = video {
                    video.set_address(scanout.address);
                }
            });
            return Ok(());
        }
        let result = self.restart(&mut state, scanout).await;
        if let Err(error) = result {
            devkit::error!("display: setting up the panel for {:?}: {error:?}", scanout.format);
            self.stop_video(&mut state);
            state.started = false;
        }
        result
    }

    async fn present(&self, layer: usize, scanout: &Scanout) -> Result<()> {
        self.configure(layer, &LayerConfig::default(), scanout).await
    }

    fn scanning(&self, _layer: usize) -> Option<usize> {
        self.scanout.with(|video| video.as_ref().map(|video| video.address()))
    }

    async fn wait_frame(&self) -> Result<()> {
        let video = self.scanout.with(|video| video.clone()).ok_or(Error::InvalidArgument)?;
        Ok(video.wait_frame().await?)
    }

    async fn set_brightness(&self, level: u8) -> Result<()> {
        self.brightness.set(level).await?;
        self.level.with(|last| *last = Some(level));
        Ok(())
    }
}

#[cfg(test)]
mod tests;
