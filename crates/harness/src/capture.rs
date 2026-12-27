/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The command that answers with a picture of the first display.
 */

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use devkit::console::{self, Answer};
use devkit::device::display::{Display, Format, Layout};
use devkit::executor::{block_on, sleep};
use devkit::sync::oneshot;
use devkit::thread;
use devkit::time::{Duration, Instant};
use devkit_image::{Error, ImageFormat, JpegEncoder, JpegOptions, Subsampling, default_caps, encode_buffer};

use crate::PATIENCE;

const INTERVAL: Duration = Duration::from_millis(20);
const QUALITY: u8 = 90;

/// Answers a picture of what the display shows, with its size.
#[console::command(data = "image/jpeg")]
pub async fn capture() -> Result<Answer, String> {
    let display = display().await?;
    let (sender, picture) = oneshot::channel();
    // Compressing would block the drivers.
    thread::Builder::new()
        .name("capture")
        .spawn(move || {
            let result = compress(&display, || !sender.is_closed());
            let _ = sender.send(result);
        })
        .map_err(|_| "there is no memory for a thread")?;
    picture.await.unwrap_or_else(|_| Err("the thread ended".into()))
}

/// The first one, once it shows something.
async fn display() -> Result<Display, String> {
    loop {
        let display = Display::first();
        if let Some(display) = &display
            && display.hold().await.shown().next().is_some()
        {
            return Ok(display.clone());
        }
        if Instant::now().since_boot() >= PATIENCE {
            return Err(if display.is_some() { "the display is off" } else { "there is no display" }.into());
        }
        sleep(INTERVAL).await;
    }
}

/// Gives up once it is not wanted any more.
fn compress(display: &Display, is_wanted: impl Fn() -> bool) -> Result<Answer, String> {
    let hold = block_on(display.hold());
    let mut shown = hold.shown();
    let (_, view) = shown.next().ok_or("the display is off")?;
    if shown.next().is_some() {
        return Err("the display shows more than one layer".into());
    }
    let Layout { format, size, pitch, len, .. } = *view.layout();
    let format = match format {
        Format::Rgb565 => ImageFormat::Rgb565,
        Format::Rgb888 => ImageFormat::Rgb888,
        Format::Bgr888 => ImageFormat::Bgr888,
        _ => return Err(format!("there is no way to compress {format:?}")),
    };
    // A program that draws in what is shown may do so meanwhile.
    let pixels = unsafe { core::slice::from_raw_parts(view.as_ptr().as_ptr(), len) };
    let mut data = Vec::new_in(default_caps());
    let options = JpegOptions { quality: QUALITY, subsampling: Subsampling::S444, caps: None };
    let sink = |bytes: &[u8]| {
        if !is_wanted() {
            return Err(Error::Io);
        }
        data.try_reserve(bytes.len()).map_err(|_| Error::OutOfMemory)?;
        data.extend_from_slice(bytes);
        Ok(())
    };
    JpegEncoder::new(size.width, size.height, format, &options, sink)
        .and_then(|encoder| encode_buffer(encoder, pixels, pitch))
        .map(drop)
        .map_err(|e| format!("the picture is not compressed: {e}"))?;
    Ok(Answer { text: format!("{}x{}", size.width, size.height), data })
}

#[cfg(test)]
mod tests;
