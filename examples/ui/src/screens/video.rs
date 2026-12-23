/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use devkit::error;
use devkit::executor::block_on;
use devkit::heap::Caps;
use devkit::thread;
use devkit::time::Duration;
use devkit_gfx::{Bgr888, Color, Image, ImageFormat, Pixel, Rgb565};
use devkit_ui::widgets::{button, top_bar};
use devkit_ui::{Component, Cx, Element, ExternalFrame, ExternalSurface, Policy, Screen, Ui, id};
use media_engine::{Error, Placement, Slot, Transform, transform};

const BAND_ROWS: usize = 64;
const MAX_WIDTH: usize = 1280;
const BAR_WIDTH: usize = 90;
const BARS: [Color; 4] = [Color::hex(0xe53935), Color::hex(0x43a047), Color::hex(0x1e88e5), Color::hex(0xfdd835)];

#[derive(Default)]
struct Playback {
    stop: AtomicBool,
    paused: AtomicBool,
    refresh: AtomicBool,
}

fn write_row<P: Pixel>(row: &mut [u8], shift: usize) {
    for (x, pixel) in row.chunks_exact_mut(P::BYTES).enumerate() {
        unsafe { P::fill(pixel.as_mut_ptr(), 1, P::pack(BARS[(x + shift) / BAR_WIDTH % BARS.len()])) };
    }
}

/// Moving bars down the frame, a band at a time.
async fn write_frame(frame: &mut ExternalFrame, pixels: &mut [u8], slot: &mut Slot, shift: usize) -> media_engine::Result<()> {
    let area = frame.area();
    let format = frame.target().ok_or(Error::InvalidArgument)?.format();
    let stride = format.row_bytes(area.w as usize);
    let (first, rest) = pixels.split_at_mut(stride);
    match format {
        ImageFormat::Bgr888 => write_row::<Bgr888>(first, shift),
        _ => write_row::<Rgb565>(first, shift),
    }
    for row in rest[..stride * (BAND_ROWS - 1)].chunks_exact_mut(stride) {
        row.copy_from_slice(first);
    }
    let mut y = 0;
    while y < area.h {
        let height = (area.h - y).min(BAND_ROWS as i16);
        let image = Image::from_pixels(format, area.w as u16, height as u16, area.w as usize, &pixels[..stride * height as usize]);
        let mut target = frame.target().ok_or(Error::InvalidArgument)?;
        transform(&Transform::new(image, Placement::at(area.x, area.y + y)), &mut target, slot)?.await?;
        y += height;
    }
    Ok(())
}

fn produce(video: ExternalSurface, playback: Arc<Playback>) {
    let mut pixels: Vec<u8, Caps> = Vec::new_in(Caps::EXTERNAL | Caps::CACHE_ALIGNED);
    pixels.resize(MAX_WIDTH * BAND_ROWS * Bgr888::BYTES, 0);
    let mut slot = Slot::new();
    let mut shift = 0;
    while !playback.stop.load(Ordering::Acquire) {
        let paused = playback.paused.load(Ordering::Acquire);
        if paused && !playback.refresh.swap(false, Ordering::AcqRel) {
            thread::sleep(Duration::from_millis(5));
            continue;
        }
        let Some(mut frame) = block_on(video.begin()) else {
            thread::sleep(Duration::from_millis(20));
            continue;
        };
        if let Err(e) = block_on(write_frame(&mut frame, &mut pixels, &mut slot, shift)) {
            error!("video: {e}");
        }
        block_on(frame.end());
        if !paused {
            shift = (shift + 3) % (BAR_WIDTH * BARS.len());
        }
    }
}

#[derive(Clone, Copy)]
pub enum VideoMsg {
    Back,
    Pause,
    Menu,
    Policy(Policy),
}

pub struct VideoDemo {
    video: ExternalSurface,
    playback: Arc<Playback>,
    menu: bool,
}

impl VideoDemo {
    pub fn new() -> Self {
        let video = ExternalSurface::new().expect("surface");
        let playback = Arc::new(Playback::default());
        let refresh = playback.clone();
        video.set_on_refresh(move |_| refresh.refresh.store(true, Ordering::Release));
        let writer = (video.clone(), playback.clone());
        if let Err(e) = thread::Builder::new().name("video").stack_size(8192).priority(5).spawn(move || produce(writer.0, writer.1)) {
            error!("video: {e:?}");
        }
        Self { video, playback, menu: false }
    }
}

impl Drop for VideoDemo {
    fn drop(&mut self) {
        self.playback.stop.store(true, Ordering::Release);
    }
}

impl Component for VideoDemo {
    type Msg = VideoMsg;

    fn update(&mut self, msg: VideoMsg, cx: &mut Cx<Self>) {
        match msg {
            VideoMsg::Back => cx.nav().pop(),
            VideoMsg::Pause => {
                self.playback.paused.fetch_xor(true, Ordering::AcqRel);
            }
            VideoMsg::Menu => self.menu = !self.menu,
            VideoMsg::Policy(policy) => self.video.set_policy(policy),
        }
        cx.rebuild();
    }

    fn view<'a>(&'a self, ui: &'a Ui<VideoMsg>) -> Element<'a, VideoMsg> {
        let theme = ui.theme();
        let style = theme.widgets.button.secondary;
        let menu = if self.menu {
            ui.column([ui.text(theme.fonts.title, "Over the video").foreground(Color::rgb(255, 255, 255))])
                .padding(theme.widgets.unit.padding)
                .radius(theme.widgets.unit.radius)
                .background(Color::rgba(0x20, 0x20, 0x28, 0xC0))
                .absolute(Some(80), Some(400), Some(80), None)
                .height(200)
                .id(id!("video-menu"))
        } else {
            ui.empty()
        };
        ui.column([
            top_bar(ui, Some(VideoMsg::Back), "Video", ui.empty()),
            ui.external(&self.video).grow(1).id(id!("video")),
            ui.row([
                button(ui, "Pause", style, VideoMsg::Pause).grow(1).id(id!("video-pause")),
                button(ui, "Menu", style, VideoMsg::Menu).grow(1).id(id!("video-toggle")),
                button(ui, "Clip", style, VideoMsg::Policy(Policy::Clip)).grow(1).id(id!("video-clip")),
                button(ui, "Stamp", style, VideoMsg::Policy(Policy::Stamp)).grow(1).id(id!("video-stamp")),
                button(ui, "Full", style, VideoMsg::Policy(Policy::Exclusive)).grow(1).id(id!("video-full")),
            ])
            .padding(theme.widgets.unit.padding)
            .gap(theme.widgets.unit.gap),
            menu,
        ])
        .background(ui.colors().surface)
    }
}

impl Screen for VideoDemo {}
