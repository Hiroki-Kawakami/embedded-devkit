/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;

use crate::executor::block_on;
use crate::heap::tests::use_global_heap;

use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Call {
    Start,
    Stop,
    Configure(usize, LayerConfig, Scanout),
    Present(usize, Scanout),
    WaitFrame,
}

struct Fake {
    info: Info,
    calls: Arc<StdMutex<Vec<Call>>>,
}

impl Fake {
    fn record(&self, call: Call) {
        self.calls.lock().unwrap().push(call);
    }
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &self.info
    }

    fn layout(&self, _layer: usize, format: Format, size: Size) -> Result<Layout> {
        let pitch = format.row_bytes(size.width).next_multiple_of(8);
        Ok(Layout { format, size, pitch, len: pitch * usize::from(size.height), align: 64, caps: Caps::DMA })
    }

    async fn start(&self) -> Result<()> {
        self.record(Call::Start);
        Ok(())
    }

    async fn stop(&self) -> Result<()> {
        self.record(Call::Stop);
        Ok(())
    }

    async fn configure(&self, layer: usize, config: &LayerConfig, scanout: &Scanout) -> Result<()> {
        self.record(Call::Configure(layer, *config, *scanout));
        Ok(())
    }

    async fn present(&self, layer: usize, scanout: &Scanout) -> Result<()> {
        self.record(Call::Present(layer, *scanout));
        Ok(())
    }

    async fn wait_frame(&self) -> Result<()> {
        self.record(Call::WaitFrame);
        Ok(())
    }
}

const SCREEN: Size = Size::new(30, 20);
const FULL: LayerInfo = LayerInfo { formats: Formats::of(&[Format::Rgb565, Format::Bgr888]), placement: false, alpha: false };
const PLACED: LayerInfo = LayerInfo { formats: Formats::of(&[Format::Argb8888]), placement: true, alpha: true };

fn display(layers: &[LayerInfo]) -> (Display, Arc<StdMutex<Vec<Call>>>) {
    crate::device::started();
    let calls = Arc::default();
    let info = Info { size: SCREEN, ppi: 100, layers: layers.to_vec() };
    (Display::register(Fake { info, calls: Arc::clone(&calls) }), calls)
}

fn taken(calls: &StdMutex<Vec<Call>>) -> Vec<Call> {
    core::mem::take(&mut *calls.lock().unwrap())
}

#[test]
fn layouts_follow_what_the_layer_can_show() {
    let (display, _) = display(&[FULL, PLACED]);
    let layout = display.layout(0, Format::Bgr888, SCREEN).unwrap();
    assert_eq!((layout.pitch, layout.len), (96, 96 * 20));
    assert_eq!(display.layout(0, Format::Argb8888, SCREEN), Err(Error::Unsupported));
    assert_eq!(display.layout(0, Format::Rgb565, Size::new(10, 10)), Err(Error::Unsupported));
    assert!(display.layout(1, Format::Argb8888, Size::new(10, 10)).is_ok());
    assert_eq!(display.layout(1, Format::Argb8888, Size::new(31, 10)), Err(Error::InvalidArgument));
    assert_eq!(display.layout(1, Format::Argb8888, Size::new(0, 10)), Err(Error::InvalidArgument));
    assert_eq!(display.layout(2, Format::Rgb565, SCREEN), Err(Error::InvalidArgument));
}

#[test]
fn buffers_go_back_once_replaced() {
    let _heap = use_global_heap();
    let (display, calls) = display(&[FULL]);
    let layout = display.layout(0, Format::Rgb565, SCREEN).unwrap();
    let (first, second) = (layout.allocate(Caps::empty()).unwrap(), layout.allocate(Caps::empty()).unwrap());
    let (a, b) = (first.scanout(), second.scanout());
    assert_eq!(a.address % 64, 0);

    block_on(async {
        assert_eq!(display.start().await, Err(Error::InvalidArgument));
        assert!(display.present(first).await.is_err());
        let first = layout.allocate(Caps::empty()).unwrap();
        let a = first.scanout();
        assert!(display.configure(&LayerConfig::default(), first).await.unwrap().is_none());
        display.start().await.unwrap();
        let first = display.present(second).await.unwrap();
        assert_eq!(first.scanout(), a);
        assert_eq!(taken(&calls), [
            Call::Configure(0, LayerConfig::default(), a),
            Call::Start,
            Call::Present(0, b),
            Call::WaitFrame,
        ]);

        let held = display.stop().await.unwrap();
        assert_eq!(held.iter().map(|b| b.as_ref().map(Buffer::scanout)).collect::<Vec<_>>(), [Some(b)]);
        assert_eq!(display.present(first).await.err(), Some(Error::InvalidArgument));
        display.wait_frame().await.unwrap();
        assert_eq!(display.start().await, Err(Error::InvalidArgument));
        assert_eq!(taken(&calls), [Call::Stop]);
    });
}

#[test]
fn buffers_of_another_layout_are_refused() {
    let _heap = use_global_heap();
    let (display, calls) = display(&[FULL, PLACED]);
    let rgb565 = display.layout(0, Format::Rgb565, SCREEN).unwrap();
    let bgr888 = display.layout(0, Format::Bgr888, SCREEN).unwrap();
    block_on(async {
        display.configure(&LayerConfig::default(), rgb565.allocate(Caps::empty()).unwrap()).await.unwrap();
        assert_eq!(display.present(bgr888.allocate(Caps::empty()).unwrap()).await.err(), Some(Error::InvalidArgument));
        let mut wrong = rgb565;
        wrong.pitch += 8;
        wrong.len += 8 * 20;
        assert_eq!(display.present(wrong.allocate(Caps::empty()).unwrap()).await.err(), Some(Error::InvalidArgument));
        let replaced = display.configure(&LayerConfig::default(), bgr888.allocate(Caps::empty()).unwrap()).await;
        assert!(replaced.unwrap().is_some());

        let overlay = display.layout(1, Format::Argb8888, Size::new(10, 10)).unwrap();
        let placed = LayerConfig { position: Point::new(25, 0), alpha: 128 };
        assert_eq!(display.layer(1).configure(&placed, overlay.allocate(Caps::empty()).unwrap()).await.err(), Some(Error::InvalidArgument));
        let placed = LayerConfig { position: Point::new(20, 10), alpha: 128 };
        assert!(display.layer(1).configure(&placed, overlay.allocate(Caps::empty()).unwrap()).await.unwrap().is_none());
        let moved = LayerConfig { position: Point::new(1, 0), ..LayerConfig::default() };
        assert_eq!(display.configure(&moved, rgb565.allocate(Caps::empty()).unwrap()).await.err(), Some(Error::Unsupported));
        assert_eq!(display.stop().await.unwrap().iter().filter(|b| b.is_some()).count(), 2);
    });
    assert_eq!(taken(&calls).len(), 3);
}

#[test]
fn brightness_is_up_to_the_driver() {
    let (display, _) = display(&[FULL]);
    block_on(async {
        assert_eq!(display.set_brightness(101).await, Err(Error::InvalidArgument));
        assert_eq!(display.set_brightness(50).await, Err(Error::Unsupported));
    });
}

#[test]
fn spans_cover_the_rows_of_a_rect() {
    let _heap = use_global_heap();
    let (display, _) = display(&[FULL]);
    let buffer = display.layout(0, Format::Rgb565, SCREEN).unwrap().allocate(Caps::empty()).unwrap();
    let base = buffer.pixels().as_ptr().addr();
    let spans = |rect| {
        let mut spans = Vec::new();
        buffer.spans(rect, |start, len| spans.push((start.addr() - base, len)));
        spans
    };
    assert_eq!(spans(Rect::new(0, 2, 30, 3)), [(2 * 64, 2 * 64 + 60)]);
    assert_eq!(spans(Rect::new(4, 2, 5, 2)), [(2 * 64 + 8, 10), (3 * 64 + 8, 10)]);
    assert_eq!(spans(Rect::new(28, 19, 10, 10)), [(19 * 64 + 56, 4)]);
    assert!(spans(Rect::new(30, 0, 5, 5)).is_empty());
}
