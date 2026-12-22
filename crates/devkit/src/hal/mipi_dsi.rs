/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;

use super::Result;

/// The lanes of a link and their rate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Link {
    pub lanes: u8,
    pub lane_rate_hz: u32,
}

/// What goes over the link, and how pixels of it are laid out in memory:
/// `Rgb565` as native 16-bit words, `Rgb888` as bytes blue, green, red.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Rgb565,
    Rgb888,
}

/// Lengths are in pixels or lines.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Timing {
    pub pixel_clock_hz: u32,
    pub width: u16,
    pub height: u16,
    pub h_sync: u16,
    pub h_back_porch: u16,
    pub h_front_porch: u16,
    pub v_sync: u16,
    pub v_back_porch: u16,
    pub v_front_porch: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Video {
    pub timing: Timing,
    pub format: Format,
}

/// A host controller that streams frames from memory to a panel in video
/// mode.
pub trait Host: Send + 'static {
    type Scanout: Scanout;

    /// Brings the link up in command mode, or again at another rate.
    fn open(&mut self, link: &Link) -> impl Future<Output = Result<()>> + Send;

    /// A DCS command, short or long by the length of `parameters`. Sent at low
    /// power, also between frames of video.
    fn write_dcs(&mut self, command: u8, parameters: &[u8]) -> impl Future<Output = Result<()>> + Send;

    /// Fills `data` with the reply to a DCS read.
    fn read_dcs(&mut self, command: u8, data: &mut [u8]) -> impl Future<Output = Result<()>> + Send;

    /// Streams frames of `video` from `address` until `close`. Rows follow
    /// each other without gaps.
    fn start_video(&mut self, video: &Video, address: usize) -> impl Future<Output = Result<Self::Scanout>> + Send;

    /// Stops the video and the link.
    fn close(&mut self);
}

/// The video that `start_video` started.
pub trait Scanout: Clone + Send + Sync + 'static {
    /// Frames come from `address` from one that starts after this on.
    fn set_address(&self, address: usize);

    /// Where the frame that is being read comes from. Nothing else is read.
    fn address(&self) -> usize;

    /// Returns once a frame has started after the call. It comes from the
    /// address set before that, and the memory of the one before is no
    /// longer read. `Timeout` if frames stopped. Several may wait at a time.
    fn wait_frame(&self) -> impl Future<Output = Result<()>> + Send;
}
