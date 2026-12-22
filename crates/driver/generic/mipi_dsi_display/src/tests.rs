/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::{Arc, Mutex as StdMutex};

use devkit::executor::block_on;
use devkit::hal;

use super::*;

#[derive(Clone, PartialEq, Debug)]
enum Call {
    Open(u32),
    Dcs(u8, Vec<u8>),
    Video(mipi_dsi::Format, u16, usize),
    Address(usize),
    Frame,
    Close,
    Brightness(u8),
}

type Calls = Arc<StdMutex<Vec<Call>>>;

struct FakeHost(Calls);

#[derive(Clone)]
struct FakeScanout {
    calls: Calls,
    next: Arc<StdMutex<usize>>,
    address: Arc<StdMutex<usize>>,
}

impl Host for FakeHost {
    type Scanout = FakeScanout;

    async fn open(&mut self, link: &Link) -> hal::Result<()> {
        self.0.lock().unwrap().push(Call::Open(link.lane_rate_hz));
        Ok(())
    }

    async fn write_dcs(&mut self, command: u8, parameters: &[u8]) -> hal::Result<()> {
        self.0.lock().unwrap().push(Call::Dcs(command, parameters.to_vec()));
        Ok(())
    }

    async fn read_dcs(&mut self, _command: u8, _data: &mut [u8]) -> hal::Result<()> {
        Err(hal::Error::Unsupported)
    }

    async fn start_video(&mut self, video: &Video, address: usize) -> hal::Result<FakeScanout> {
        self.0.lock().unwrap().push(Call::Video(video.format, video.timing.width, address));
        let at = || Arc::new(StdMutex::new(address));
        Ok(FakeScanout { calls: self.0.clone(), next: at(), address: at() })
    }

    fn close(&mut self) {
        self.0.lock().unwrap().push(Call::Close);
    }
}

impl mipi_dsi::Scanout for FakeScanout {
    fn set_address(&self, address: usize) {
        self.calls.lock().unwrap().push(Call::Address(address));
        *self.next.lock().unwrap() = address;
    }

    fn address(&self) -> usize {
        *self.address.lock().unwrap()
    }

    async fn wait_frame(&self) -> hal::Result<()> {
        self.calls.lock().unwrap().push(Call::Frame);
        *self.address.lock().unwrap() = *self.next.lock().unwrap();
        Ok(())
    }
}

struct FakePanel;

impl Panel for FakePanel {
    fn size(&self) -> Size {
        Size::new(10, 4)
    }

    fn ppi(&self) -> u16 {
        100
    }

    fn formats(&self) -> Formats {
        Formats::of(&[Format::Rgb565, Format::Bgr888])
    }

    fn link(&self, format: Format) -> Link {
        Link { lanes: 2, lane_rate_hz: if format == Format::Rgb565 { 800 } else { 900 } }
    }

    fn timing(&self, _format: Format) -> Timing {
        Timing {
            pixel_clock_hz: 1,
            width: 0,
            height: 0,
            h_sync: 1,
            h_back_porch: 1,
            h_front_porch: 1,
            v_sync: 1,
            v_back_porch: 1,
            v_front_porch: 1,
        }
    }

    async fn init<H: Host>(&self, host: &mut H, format: mipi_dsi::Format) -> Result<()> {
        host.write_dcs(0x3a, &[if format == mipi_dsi::Format::Rgb565 { 0x55 } else { 0x77 }]).await?;
        Ok(())
    }
}

struct FakeBrightness(Calls);

impl Brightness for FakeBrightness {
    async fn set(&self, level: u8) -> Result<()> {
        self.0.lock().unwrap().push(Call::Brightness(level));
        Ok(())
    }
}

fn display() -> (MipiDsiDisplay<FakeHost, FakePanel, FakeBrightness>, Calls) {
    let calls = Calls::default();
    let display = MipiDsiDisplay::new(FakeHost(calls.clone()), FakePanel).with_brightness(FakeBrightness(calls.clone()));
    (display, calls)
}

fn scanout(format: Format, address: usize) -> Scanout {
    Scanout { address, format, size: Size::new(10, 4), pitch: format.row_bytes(10) }
}

fn taken(calls: &Calls) -> Vec<Call> {
    core::mem::take(&mut *calls.lock().unwrap())
}

#[test]
fn buffers_are_rows_without_gaps() {
    let (display, _) = display();
    let layout = display.layout(0, Format::Bgr888, Size::new(10, 4)).unwrap();
    assert_eq!((layout.pitch, layout.len, layout.align), (30, 120, 64));
    assert!(layout.caps.contains(Caps::DMA));
    assert_eq!(display.layout(0, Format::Bgr888, Size::new(3, 1)), Err(Error::Unsupported));
}

#[test]
fn the_panel_starts_with_the_format_of_the_buffer() {
    let (display, calls) = display();
    block_on(async {
        assert_eq!(display.start().await, Err(Error::InvalidArgument));
        display.configure(0, &LayerConfig::default(), &scanout(Format::Rgb565, 0x100)).await.unwrap();
        assert!(taken(&calls).is_empty());
        assert_eq!(display.scanning(0), None);
        display.start().await.unwrap();
        display.present(0, &scanout(Format::Rgb565, 0x200)).await.unwrap();
        assert_eq!(display.scanning(0), Some(0x100));
        display.wait_frame().await.unwrap();
        assert_eq!(display.scanning(0), Some(0x200));
    });
    assert_eq!(taken(&calls), [
        Call::Open(800),
        Call::Dcs(0x3a, vec![0x55]),
        Call::Video(mipi_dsi::Format::Rgb565, 10, 0x100),
        Call::Address(0x200),
        Call::Frame,
    ]);
}

#[test]
fn another_format_sets_the_panel_up_again_in_the_dark() {
    let (display, calls) = display();
    block_on(async {
        display.configure(0, &LayerConfig::default(), &scanout(Format::Rgb565, 0x100)).await.unwrap();
        display.start().await.unwrap();
        display.set_brightness(70).await.unwrap();
        taken(&calls);
        display.configure(0, &LayerConfig::default(), &scanout(Format::Bgr888, 0x300)).await.unwrap();
    });
    assert_eq!(taken(&calls), [
        Call::Brightness(0),
        Call::Close,
        Call::Open(900),
        Call::Dcs(0x3a, vec![0x77]),
        Call::Video(mipi_dsi::Format::Rgb888, 10, 0x300),
        Call::Brightness(70),
    ]);
    block_on(display.stop()).unwrap();
    assert_eq!(block_on(display.wait_frame()), Err(Error::InvalidArgument));
    assert_eq!(block_on(display.start()), Err(Error::InvalidArgument));
}

#[test]
fn without_a_backlight_brightness_is_unsupported() {
    let calls = Calls::default();
    let display = MipiDsiDisplay::new(FakeHost(calls), FakePanel);
    assert_eq!(block_on(display.set_brightness(10)), Err(Error::Unsupported));
}
