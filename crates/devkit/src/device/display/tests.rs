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
    /// The next and the one being read, of each layer.
    addresses: StdMutex<[(Option<usize>, Option<usize>); 2]>,
    /// Polls that a frame takes.
    polls: usize,
}

impl Fake {
    fn frame(&self) {
        self.addresses.lock().unwrap().iter_mut().for_each(|(next, address)| *address = *next);
    }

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
        self.frame();
        Ok(())
    }

    async fn stop(&self) -> Result<()> {
        self.record(Call::Stop);
        *self.addresses.lock().unwrap() = Default::default();
        Ok(())
    }

    async fn configure(&self, layer: usize, config: &LayerConfig, scanout: &Scanout) -> Result<()> {
        self.record(Call::Configure(layer, *config, *scanout));
        self.addresses.lock().unwrap()[layer].0 = Some(scanout.address);
        Ok(())
    }

    async fn present(&self, layer: usize, scanout: &Scanout) -> Result<()> {
        self.record(Call::Present(layer, *scanout));
        self.addresses.lock().unwrap()[layer].0 = Some(scanout.address);
        Ok(())
    }

    fn scanning(&self, layer: usize) -> Option<usize> {
        self.addresses.lock().unwrap()[layer].1
    }

    async fn wait_frame(&self) -> Result<()> {
        self.record(Call::WaitFrame);
        let mut left = self.polls;
        poll_fn(|cx| {
            if left == 0 {
                return Poll::Ready(());
            }
            left -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        })
        .await;
        self.frame();
        Ok(())
    }
}

const SCREEN: Size = Size::new(30, 20);
const FULL: LayerInfo = LayerInfo { formats: Formats::of(&[Format::Rgb565, Format::Bgr888]), placement: false, alpha: false };
const PLACED: LayerInfo = LayerInfo { formats: Formats::of(&[Format::Argb8888]), placement: true, alpha: true };

fn display(layers: &[LayerInfo]) -> (Display, Arc<StdMutex<Vec<Call>>>) {
    crate::device::started();
    let calls = Arc::default();
    let info = Info { size: SCREEN, ppi: 100, layers: layers.to_vec(), mount: None };
    (Display::register(Fake { info, calls: Arc::clone(&calls), addresses: StdMutex::default(), polls: 2 }), calls)
}

fn next_frame(display: &Display) {
    display.downcast_ref::<Fake>().unwrap().frame();
}

fn poll_once<T>(future: Pin<&mut impl Future<Output = T>>) -> Poll<T> {
    future.poll(&mut core::task::Context::from_waker(core::task::Waker::noop()))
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
        display.configure(&LayerConfig::default(), first).await.unwrap();
        assert_eq!(display.reclaim().await.err(), Some(Error::InvalidArgument));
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
        assert_eq!(held.iter().map(Buffer::scanout).collect::<Vec<_>>(), [b]);
        assert_eq!(display.present(first).await.err(), Some(Error::InvalidArgument));
        display.wait_frame().await.unwrap();
        assert_eq!(display.start().await, Err(Error::InvalidArgument));
        assert_eq!(taken(&calls), [Call::Stop]);
    });
}

#[test]
fn a_third_buffer_is_free_while_the_second_waits() {
    let _heap = use_global_heap();
    let (display, calls) = display(&[FULL]);
    let layout = display.layout(0, Format::Rgb565, SCREEN).unwrap();
    let [a, b, c] = [(); 3].map(|()| layout.allocate(Caps::empty()).unwrap());
    let [at_a, at_b, at_c] = [&a, &b, &c].map(|buffer| buffer.view.address());
    let waits = |calls: Vec<Call>| calls.iter().filter(|call| **call == Call::WaitFrame).count();
    block_on(async {
        display.configure(&LayerConfig::default(), a).await.unwrap();
        display.start().await.unwrap();
        display.submit(b).await.unwrap();
        assert_eq!(display.shown().await.unwrap().address(), at_b);
        assert_eq!(waits(taken(&calls)), 0);

        display.submit(c).await.unwrap();
        assert_eq!(waits(taken(&calls)), 1);
        assert_eq!(display.reclaim().await.unwrap().view.address(), at_a);
        assert_eq!(waits(taken(&calls)), 0);

        assert_eq!(display.reclaim().await.unwrap().view.address(), at_b);
        assert_eq!(waits(taken(&calls)), 1);
        assert_eq!(display.reclaim().await.err(), Some(Error::InvalidArgument));
        assert_eq!(display.stop().await.unwrap().iter().map(|buffer| buffer.view.address()).collect::<Vec<_>>(), [at_c]);
    });
}

#[test]
fn configure_returns_all_buffers_from_before() {
    let _heap = use_global_heap();
    let (display, _) = display(&[FULL]);
    let narrow = display.layout(0, Format::Rgb565, SCREEN).unwrap();
    let wide = display.layout(0, Format::Bgr888, SCREEN).unwrap();
    let [a, b, c] = [(); 3].map(|()| narrow.allocate(Caps::empty()).unwrap());
    let addresses = [&a, &b, &c].map(|buffer| buffer.view.address());
    block_on(async {
        assert!(display.configure(&LayerConfig::default(), a).await.unwrap().is_empty());
        display.start().await.unwrap();
        display.submit(b).await.unwrap();
        display.submit(c).await.unwrap();
        let old = display.configure(&LayerConfig::default(), wide.allocate(Caps::empty()).unwrap()).await.unwrap();
        assert_eq!(old.iter().map(|buffer| buffer.view.address()).collect::<Vec<_>>(), addresses);
        let next = display.present(wide.allocate(Caps::empty()).unwrap()).await.unwrap();
        assert_eq!(next.layout(), &wide);
        assert_eq!(display.stop().await.unwrap().len(), 1);
    });
}

#[test]
fn buffers_stay_while_the_display_reads_them() {
    let _heap = use_global_heap();
    let (display, _) = display(&[FULL]);
    let layout = display.layout(0, Format::Rgb565, SCREEN).unwrap();
    let [a, b, c] = [(); 3].map(|()| layout.allocate(Caps::empty()).unwrap());
    let (at_a, at_b) = (a.view.address(), b.view.address());
    block_on(display.configure(&LayerConfig::default(), a)).unwrap();
    block_on(display.start()).unwrap();
    {
        let mut present = core::pin::pin!(display.present(b));
        assert!(poll_once(present.as_mut()).is_pending());
        // Others are not held up by the wait.
        assert_eq!(block_on(display.shown()).unwrap().address(), at_b);
    }
    {
        let mut submit = core::pin::pin!(display.submit(c));
        assert!(poll_once(submit.as_mut()).is_pending());
    }
    assert_eq!(block_on(display.shown()).unwrap().address(), at_b);
    next_frame(&display);
    assert_eq!(block_on(display.reclaim()).unwrap().view.address(), at_a);

    let layer = display.layer(0);
    let mut released = core::pin::pin!(layer.released(at_b));
    assert!(poll_once(released.as_mut()).is_pending());
    block_on(display.stop()).unwrap();
    assert!(poll_once(released.as_mut()).is_ready());
}

#[test]
fn a_hold_keeps_what_is_shown() {
    let _heap = use_global_heap();
    let (display, _) = display(&[FULL, PLACED]);
    let shown = || block_on(display.hold()).shown().map(|(layer, view)| (layer, view.address())).collect::<Vec<_>>();
    let layout = display.layout(0, Format::Rgb565, SCREEN).unwrap();
    let [a, b] = [(); 2].map(|()| layout.allocate(Caps::empty()).unwrap());
    let small = display.layout(1, Format::Argb8888, Size::new(10, 10)).unwrap().allocate(Caps::empty()).unwrap();
    let [at_a, at_b, at_small] = [&a, &b, &small].map(|buffer| buffer.view.address());
    block_on(display.configure(&LayerConfig::default(), a)).unwrap();
    assert_eq!(shown(), []);
    block_on(display.start()).unwrap();
    assert_eq!(shown(), [(0, at_a)]);
    {
        let hold = block_on(display.hold());
        let mut submit = core::pin::pin!(display.submit(b));
        assert!(poll_once(submit.as_mut()).is_pending());
        assert_eq!(hold.shown().next().unwrap().1.address(), at_a);
        drop(hold);
        assert!(poll_once(submit.as_mut()).is_ready());
    }
    block_on(display.layer(1).configure(&LayerConfig::default(), small)).unwrap();
    assert_eq!(shown(), [(0, at_b), (1, at_small)]);
    assert_eq!(block_on(display.stop()).unwrap().len(), 3);
}

#[test]
fn views_keep_the_memory() {
    let _heap = use_global_heap();
    let (display, _) = display(&[FULL]);
    let buffer = display.layout(0, Format::Rgb565, SCREEN).unwrap().allocate(Caps::empty()).unwrap();
    let view = buffer.view();
    unsafe { view.as_ptr().write(7) };
    assert_eq!(buffer.pixels()[0], 7);
    drop(buffer);
    assert_eq!(unsafe { view.clone().as_ptr().read() }, 7);
}

#[test]
fn memory_is_used_for_another_layout_that_fits() {
    let _heap = use_global_heap();
    let (display, _) = display(&[FULL]);
    let narrow = display.layout(0, Format::Rgb565, SCREEN).unwrap();
    let wide = display.layout(0, Format::Bgr888, SCREEN).unwrap();
    let buffer = wide.allocate(Caps::empty()).unwrap();
    let address = buffer.view.address();
    let buffer = buffer.relayout(narrow).unwrap();
    assert_eq!((buffer.layout(), buffer.pixels().len()), (&narrow, narrow.len));
    let buffer = buffer.relayout(wide).unwrap();
    assert_eq!((buffer.view.address(), buffer.pixels().len()), (address, wide.len));
    let small = narrow.allocate(Caps::empty()).unwrap();
    assert_eq!(small.relayout(wide).err(), Some(Error::InvalidArgument));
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
        let replaced = display.configure(&LayerConfig::default(), bgr888.allocate(Caps::empty()).unwrap()).await.unwrap();
        assert_eq!(replaced.iter().map(Buffer::layout).collect::<Vec<_>>(), [&rgb565]);
        assert_eq!(display.reclaim().await.err(), Some(Error::InvalidArgument));

        let overlay = display.layout(1, Format::Argb8888, Size::new(10, 10)).unwrap();
        let placed = LayerConfig { position: Point::new(25, 0), alpha: 128 };
        assert_eq!(display.layer(1).configure(&placed, overlay.allocate(Caps::empty()).unwrap()).await.err(), Some(Error::InvalidArgument));
        let placed = LayerConfig { position: Point::new(20, 10), alpha: 128 };
        display.layer(1).configure(&placed, overlay.allocate(Caps::empty()).unwrap()).await.unwrap();
        let moved = LayerConfig { position: Point::new(1, 0), ..LayerConfig::default() };
        assert_eq!(display.configure(&moved, rgb565.allocate(Caps::empty()).unwrap()).await.err(), Some(Error::Unsupported));
        assert_eq!(display.stop().await.unwrap().len(), 2);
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
        buffer.view.spans(rect, |start, len| spans.push((start.addr() - base, len)));
        spans
    };
    assert_eq!(spans(Rect::new(0, 2, 30, 3)), [(2 * 64, 2 * 64 + 60)]);
    assert_eq!(spans(Rect::new(4, 2, 5, 2)), [(2 * 64 + 8, 10), (3 * 64 + 8, 10)]);
    assert_eq!(spans(Rect::new(28, 19, 10, 10)), [(19 * 64 + 56, 4)]);
    assert!(spans(Rect::new(30, 0, 5, 5)).is_empty());
}
