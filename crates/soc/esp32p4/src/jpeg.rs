/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The JPEG codec, as a decoder: a picture as a whole, or in strips through
 * buffers that are used again.
 */

use alloc::boxed::Box;
use core::alloc::AllocError;
use core::cell::UnsafeCell;
use core::ptr;

use devkit::Zeroable;
use devkit::cache;
use devkit::executor;
use devkit::hal::{self, Error};
use devkit::heap::{self, Caps};
use devkit::reg::{Reg, W};
use devkit::sync::{Mutex, MutexGuard, OnceLock, Signal, Spinlock, critical};
use devkit::time::Duration;

pub use crate::dma2d::{Format, Yuv};
use crate::dma2d::{self, Channels, Conversion, Descriptor, Hook, InConfig, MAX_SIZE, OutConfig, Picture, Port, Transfer};
use crate::interrupt::{Interrupt, Source};
use crate::regs::{HP_SYS_CLKRST, JPEG};

const OUT_JPEG: u32 = 0;
const IN_JPEG: u32 = 0;
/// Of what is decoded into, in address and size.
pub const BUFFER_ALIGN: usize = 64;
pub const MAX_BUFFERS: usize = 2;

/// Everything that is wrong with the data; bit 9 is the end of the output.
const ERRORS: u32 = 0x01fc_e1fc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sampling {
    Gray,
    Yuv444,
    Yuv422,
    Yuv420,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Component {
    pub id: u8,
    pub h: u8,
    pub v: u8,
    pub quantization: u8,
}

/// What the header says beside the size of the picture.
#[derive(Clone, Copy)]
pub struct Tables<'a> {
    pub components: [Component; 4],
    pub component_count: usize,
    /// Row by row, not in zigzag order.
    pub quantization: &'a [[u32; 64]],
    /// Those of DC and AC, for luma and chroma each: how many codes there are
    /// of each length, and the values.
    pub huffman_bits: &'a [[[u8; 16]; 2]; 2],
    pub huffman_values: &'a [[[u8; 162]; 2]; 2],
    pub restart_interval: u16,
}

#[derive(Clone, Copy, Debug)]
pub enum Output {
    /// The address of a picture.
    Whole(usize),
    Strips(Strips),
}

#[derive(Clone, Copy, Debug)]
pub struct Strips {
    pub buffers: [usize; MAX_BUFFERS],
    pub count: usize,
    /// Of each strip, a multiple of the height of an MCU.
    pub rows: u32,
}

#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub tables: Tables<'a>,
    pub sampling: Sampling,
    /// In whole MCUs.
    pub width: u32,
    pub height: u32,
    pub mcu_height: u32,
    /// `L8` for a gray picture, or an RGB one.
    pub format: Format,
    pub yuv: Yuv,
    /// The file in pieces.
    pub data: &'a [&'a [u8]],
    /// Where the marker of the scan is.
    pub scan: usize,
    pub output: Output,
}

/// Runs in interrupt context for each strip, in order, once it is decoded.
/// `release_strip` has to follow, from any context.
#[derive(Clone, Copy)]
pub struct OnStrip {
    pub handler: unsafe fn(arg: *const (), index: u32),
    pub arg: *const (),
}

unsafe impl Send for OnStrip {}

/// Whoever has it uses the codec and what is static here.
static CODEC: Mutex<()> = Mutex::new(());
static CHANGED: Signal<()> = Signal::new();
static STATE: Spinlock<State> = Spinlock::new(State::new());
static SETUP: Setup = Setup(UnsafeCell::new(None));
static TRANSFER: Link = Link(UnsafeCell::new(
    Transfer::new(Port::Jpeg, 1, start, ptr::null())
        .on_descriptor(on_strip)
        .on_end(Hook { handler: on_end, arg: ptr::null() }),
));
/// One more than there are buffers, so that none is linked to itself.
static OUTPUTS: [Descriptor; MAX_BUFFERS + 1] = [const { Descriptor::new() }; MAX_BUFFERS + 1];

/// Only written while no transfer runs.
struct Setup(UnsafeCell<Option<Start>>);

unsafe impl Sync for Setup {}

struct Link(UnsafeCell<Transfer>);

unsafe impl Sync for Link {}

#[derive(Clone, Copy)]
struct Start {
    input: *const Descriptor,
    macro_block: u32,
    convert: Option<Conversion>,
}

#[derive(Clone, Copy)]
struct Geometry {
    strips: Strips,
    block: (u32, u32),
    width: u32,
    height: u32,
    format: Format,
}

impl Geometry {
    fn strip_count(&self) -> u32 {
        self.height.div_ceil(self.strips.rows)
    }

    fn buffer(&self, index: u32) -> usize {
        self.strips.buffers[index as usize % self.strips.count]
    }

    fn picture(&self, index: u32) -> Picture {
        let height = self.strips.rows.min(self.height - index * self.strips.rows);
        Picture { address: self.buffer(index), stride: self.width, height, format: self.format, yuv: Yuv::default() }
    }

    fn describe(&self, index: u32) -> &'static Descriptor {
        let descriptor = &OUTPUTS[index as usize % OUTPUTS.len()];
        descriptor.write_blocks(&self.picture(index), self.block.0, self.block.1);
        descriptor
    }
}

#[derive(Clone, Copy)]
struct State {
    geometry: Option<Geometry>,
    on_strip: Option<OnStrip>,
    decoded: u32,
    /// Up to the first strip that is not.
    released: u32,
    /// By the buffer, those that were released before an earlier one.
    free_buffers: u32,
    ended: bool,
    failed: bool,
    errors: u32,
}

unsafe impl Send for State {}

impl State {
    const fn new() -> Self {
        Self { geometry: None, on_strip: None, decoded: 0, released: 0, free_buffers: 0, ended: false, failed: false, errors: 0 }
    }
}

/// Sets the codec up on the first call.
pub fn init() -> hal::Result<()> {
    static INTERRUPT: OnceLock<Interrupt> = OnceLock::new();
    INTERRUPT
        .get_or_try_init(|| {
            dma2d::init()?;
            critical(|| {
                HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_jpeg_sys_clk_en(true));
                HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_jpeg(true));
                HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_jpeg(false));
            });
            OUTPUTS.iter().for_each(Descriptor::uncache);
            JPEG.int_clr().write(|w| w.0 = u32::MAX);
            let interrupt = unsafe { Interrupt::new(Source::Jpeg, None, on_error, ptr::null_mut()) }?;
            interrupt.enable();
            JPEG.int_ena().write(|w| w.0 = ERRORS);
            Ok(interrupt)
        })
        .map(|_| ())
}

unsafe fn on_error(_: *mut ()) {
    let status = JPEG.int_st().read().0;
    JPEG.int_clr().write(|w| w.0 = status);
    STATE.with(|s| s.errors |= status);
    CHANGED.signal(());
}

unsafe fn on_strip(_: *const ()) {
    deliver(false);
}

/// The descriptor of the last strip may end without `on_strip`.
unsafe fn on_end(_: *const (), done: bool) {
    STATE.with(|s| s.failed |= !done);
    if done {
        deliver(true);
    }
    STATE.with(|s| s.ended = true);
    CHANGED.signal(());
}

fn deliver(all: bool) {
    let (range, hook) = STATE.with(|s| {
        let from = s.decoded;
        if let Some(geometry) = s.geometry {
            let count = geometry.strip_count();
            s.decoded = if all { count } else { count.min(s.decoded + 1) };
        }
        (from..s.decoded, s.on_strip)
    });
    match hook {
        Some(OnStrip { handler, arg }) => range.for_each(|index| unsafe { handler(arg, index) }),
        None => CHANGED.signal(()),
    }
}

/// Lets strip `index` be overwritten by a later one. `done` is false if what
/// was done with it failed, which fails the frame. From any context.
pub fn release_strip(index: u32, done: bool) {
    let linked = STATE.with(|s| {
        let Some(geometry) = s.geometry else { return false };
        s.failed |= !done;
        let count = geometry.strips.count as u32;
        s.free_buffers |= 1 << (index % count);
        let mut linked = false;
        // The descriptors are linked in order, but strips may not be released so.
        while s.free_buffers & 1 << (s.released % count) != 0 {
            s.free_buffers &= !(1 << (s.released % count));
            let next = s.released + count;
            s.released += 1;
            if next < geometry.strip_count() {
                let descriptor = geometry.describe(next);
                OUTPUTS[(next as usize - 1) % OUTPUTS.len()].link(descriptor);
                linked = true;
            }
        }
        linked
    });
    if linked {
        unsafe { dma2d::follow_link(TRANSFER.0.get()) };
    }
    CHANGED.signal(());
}

unsafe fn start(_: *const (), channels: &Channels) {
    let Some(Start { input, macro_block, convert }) = (unsafe { *SETUP.0.get() }) else { return };
    channels.start_out(0, &OutConfig { peripheral: OUT_JPEG, request: None, convert: None }, unsafe { &*input });
    let config = InConfig { peripheral: IN_JPEG, addressed: false, convert, macro_block: Some(macro_block) };
    channels.start_in(&config, &OUTPUTS[0]);
    JPEG.config().modify(|w| w.set_jpeg_start(true));
}

/// The width of the blocks that the 2D-DMA writes, or `None` for a format that
/// cannot come from the sampling.
fn block_width(sampling: Sampling, format: Format) -> Option<u32> {
    let rgb888 = matches!(format, Format::Rgb888 | Format::Bgr888);
    match (sampling, format) {
        (Sampling::Gray, Format::L8) => Some(96),
        (Sampling::Yuv444, _) if rgb888 => Some(40),
        (Sampling::Yuv444, Format::Rgb565) => Some(32),
        (Sampling::Yuv422, _) if rgb888 => Some(32),
        (Sampling::Yuv422, Format::Rgb565) => Some(64),
        (Sampling::Yuv420, _) if rgb888 => Some(32),
        (Sampling::Yuv420, Format::Rgb565) => Some(48),
        _ => None,
    }
}

#[repr(transparent)]
struct Input(Descriptor);

unsafe impl Zeroable for Input {}

/// What the hardware reads to find the pieces of a file.
pub struct Inputs(Box<[Input], Caps>);

impl Inputs {
    /// For a file in `pieces`.
    pub fn new(pieces: usize) -> Result<Self, AllocError> {
        heap::zeroed_slice(pieces.max(1), Caps::INTERNAL | Caps::DMA).map(Self)
    }
}

/// A picture that is decoded, or waits for the codec. Dropping it stops the
/// codec; it must not be leaked.
pub struct Decoding<'a> {
    frame: Frame<'a>,
    geometry: Option<Geometry>,
    block_width: u32,
    on_strip: Option<OnStrip>,
    timeout: Duration,
    inputs: Inputs,
    guard: Option<MutexGuard<'static, ()>>,
    next: u32,
    finished: bool,
}

impl<'a> Decoding<'a> {
    /// `timeout` is how long the codec may go without progress. With
    /// `on_strip`, `next` only waits for the end.
    ///
    /// # Safety
    /// The output must be valid, and nothing else may access it, except strips
    /// that are not released, until this is dropped. `on_strip` has to be safe
    /// to call until `stop` returned.
    pub unsafe fn new(frame: &Frame<'a>, inputs: Inputs, on_strip: Option<OnStrip>, timeout: Duration) -> hal::Result<Self> {
        init()?;
        let block_width = block_width(frame.sampling, frame.format).ok_or(Error::Unsupported)?;
        let Frame { width, height, mcu_height, .. } = *frame;
        let sizes = 1..=MAX_SIZE;
        if !sizes.contains(&width) || !sizes.contains(&height) || !(1..=16).contains(&mcu_height) {
            return Err(Error::InvalidArgument);
        }
        let row = width as usize * frame.format.bits() / 8;
        let aligned = |address: usize, rows: u32| address != 0 && address.is_multiple_of(BUFFER_ALIGN) && (row * rows as usize).is_multiple_of(BUFFER_ALIGN);
        let geometry = match frame.output {
            Output::Whole(address) if aligned(address, height) => None,
            Output::Strips(strips) => {
                let buffers = strips.buffers.get(..strips.count).filter(|b| !b.is_empty());
                let whole = strips.rows != 0 && strips.rows.is_multiple_of(mcu_height);
                if !whole || !buffers.is_some_and(|b| b.iter().all(|&address| aligned(address, strips.rows))) {
                    return Err(Error::InvalidArgument);
                }
                Some(Geometry { strips, block: (block_width, mcu_height), width, height, format: frame.format })
            }
            Output::Whole(_) => return Err(Error::InvalidArgument),
        };
        Ok(Self { frame: *frame, geometry, block_width, on_strip, timeout, inputs, guard: None, next: 0, finished: false })
    }

    /// Waits for the next strip and returns its index, or `None` at the end of
    /// the picture. A strip is valid until it is released.
    pub async fn next(&mut self) -> hal::Result<Option<u32>> {
        if self.finished {
            return Ok(None);
        }
        let result = self.advance().await;
        if !matches!(result, Ok(Some(_))) {
            self.stop();
        }
        result
    }

    async fn advance(&mut self) -> hal::Result<Option<u32>> {
        if self.guard.is_none() {
            self.guard = Some(CODEC.lock_async().await);
            self.start()?;
        }
        loop {
            let state = STATE.with(|s| *s);
            if state.errors != 0 {
                devkit::error!("JPEG: the codec reports {:#x}", state.errors);
                return Err(Error::Bus);
            }
            if state.failed {
                devkit::error!("JPEG: strip {} failed", state.released);
                return Err(Error::Bus);
            }
            match self.geometry {
                None if state.ended => {
                    if let Output::Whole(address) = self.frame.output {
                        self.invalidate(address, self.frame.height);
                    }
                    return Ok(None);
                }
                Some(geometry) if self.on_strip.is_some() => {
                    if state.ended && state.released == geometry.strip_count() {
                        return Ok(None);
                    }
                }
                Some(geometry) if self.next < state.decoded => {
                    let picture = geometry.picture(self.next);
                    self.invalidate(picture.address, picture.height);
                    self.next += 1;
                    return Ok(Some(self.next - 1));
                }
                Some(geometry) if state.ended && self.next == geometry.strip_count() => return Ok(None),
                _ => {}
            }
            if executor::timeout(self.timeout, CHANGED.wait_async()).await.is_err() {
                devkit::error!("JPEG: no progress after {} strips", state.decoded);
                return Err(Error::Timeout);
            }
        }
    }

    fn bytes(&self, rows: u32) -> usize {
        self.frame.width as usize * self.frame.format.bits() / 8 * rows as usize
    }

    fn invalidate(&self, address: usize, rows: u32) {
        let len = self.bytes(rows).next_multiple_of(BUFFER_ALIGN);
        unsafe { cache::invalidate(address as *const u8, len) };
    }

    fn start(&mut self) -> hal::Result<()> {
        let Frame { format, sampling, .. } = self.frame;
        self.describe_input()?;
        self.program();

        match (self.frame.output, self.geometry) {
            (Output::Strips(strips), Some(geometry)) => {
                for &buffer in &strips.buffers[..strips.count] {
                    cache::writeback(buffer as *const u8, self.bytes(strips.rows));
                    self.invalidate(buffer, strips.rows);
                }
                let first = geometry.describe(0);
                if strips.count > 1 && geometry.strip_count() > 1 {
                    first.link(geometry.describe(1));
                }
            }
            (Output::Whole(address), _) => {
                let Frame { width: stride, height, mcu_height, .. } = self.frame;
                cache::writeback(address as *const u8, self.bytes(height));
                self.invalidate(address, height);
                let picture = Picture { address, stride, height, format, yuv: Yuv::default() };
                OUTPUTS[0].write_blocks(&picture, self.block_width, mcu_height);
            }
            _ => return Err(Error::InvalidArgument),
        }

        let convert = (format != Format::L8).then(|| Conversion {
            matrix: self.frame.yuv.to_rgb(),
            rgb565: format == Format::Rgb565,
            red_first: format == Format::Rgb888,
        });
        let macro_block = match sampling {
            Sampling::Gray | Sampling::Yuv444 => 0,
            Sampling::Yuv422 => 1,
            Sampling::Yuv420 => 2,
        };
        unsafe { *SETUP.0.get() = Some(Start { input: &raw const self.inputs.0[0].0, macro_block, convert }) };
        STATE.with(|s| *s = State { geometry: self.geometry, on_strip: self.on_strip, ..State::new() });
        CHANGED.try_take();
        unsafe { dma2d::submit(TRANSFER.0.get()) };
        Ok(())
    }

    /// From the scan on.
    fn describe_input(&self) -> hal::Result<()> {
        let mut skip = self.frame.scan;
        let mut last: Option<&Descriptor> = None;
        let mut descriptors = self.inputs.0.iter();
        for piece in self.frame.data {
            let Some(bytes) = piece.get(skip..).filter(|b| !b.is_empty()) else {
                skip -= piece.len();
                continue;
            };
            skip = 0;
            let Some(Input(descriptor)) = descriptors.next() else { return Err(Error::InvalidArgument) };
            cache::writeback(bytes.as_ptr(), bytes.len());
            descriptor.uncache();
            descriptor.write_bytes(bytes);
            if let Some(last) = last {
                last.link(descriptor);
            }
            last = Some(descriptor);
        }
        last.map(|_| ()).ok_or(Error::InvalidArgument)
    }

    fn program(&self) {
        let tables = &self.frame.tables;
        JPEG.config().modify(|w| w.set_soft_rst(true));
        JPEG.config().modify(|w| w.set_soft_rst(false));
        JPEG.config().modify(|w| w.set_mode(true));

        let coefficients = [JPEG.t0qnr().address(), JPEG.t1qnr().address(), JPEG.t2qnr().address(), JPEG.t3qnr().address()];
        JPEG.dqt_info().write(|w| {
            w.set_t0_dqt_info(0);
            w.set_t1_dqt_info(1);
            w.set_t2_dqt_info(2);
            w.set_t3_dqt_info(3);
        });
        for (table, address) in tables.quantization.iter().zip(coefficients) {
            let fifo = fifo(address);
            table.iter().for_each(|&q| fifo.write_value(q));
        }

        JPEG.pic_size().write(|w| {
            w.set_ha(self.frame.width);
            w.set_va(self.frame.height);
        });
        JPEG.decode_conf().modify(|w| {
            w.set_component_num(tables.component_count as u32);
            w.set_restart_interval(u32::from(tables.restart_interval));
        });
        for (n, component) in tables.components.iter().enumerate().take(tables.component_count) {
            JPEG.c(n).write(|w| {
                w.set_c_id(u32::from(component.id));
                w.set_c_x_factor(u32::from(component.h));
                w.set_c_y_factor(u32::from(component.v));
                w.set_c_dqt_tbl_sel(u32::from(component.quantization));
            });
        }
        for n in 0..2 {
            let dc = [JPEG.dht_totlen_dc(n).address(), JPEG.dht_codemin_dc(n).address(), JPEG.dht_val_dc(n).address()];
            let ac = [JPEG.dht_totlen_ac(n).address(), JPEG.dht_codemin_ac(n).address(), JPEG.dht_val_ac(n).address()];
            write_huffman(dc, &tables.huffman_bits[0][n], &tables.huffman_values[0][n][..12]);
            write_huffman(ac, &tables.huffman_bits[1][n], &tables.huffman_values[1][n]);
        }
    }

    /// Stops the codec, but keeps it from others until this is dropped. After
    /// this, `on_strip` does not run, and releasing strips does nothing.
    pub fn stop(&mut self) {
        if self.guard.is_none() {
            self.finished = true;
            return;
        }
        if !self.finished {
            self.finished = true;
            STATE.with(|s| *s = State::new());
            unsafe { dma2d::stop(TRANSFER.0.get()) };
            // What its handlers did since.
            STATE.with(|s| *s = State::new());
        }
    }
}

impl Drop for Decoding<'_> {
    fn drop(&mut self) {
        self.stop();
    }
}

/// A register that takes the entries of a table one after the other.
fn fifo(address: usize) -> Reg<u32, W> {
    unsafe { Reg::new(address) }
}

fn write_huffman([total, minimum, value]: [usize; 3], bits: &[u8; 16], values: &[u8]) {
    let (mut count, mut code) = (0, 0u32);
    for (n, &bits) in bits.iter().enumerate() {
        let bits = u32::from(bits);
        count += bits;
        fifo(total).write_value(count);
        fifo(minimum).write_value(if bits == 0 { 0xffff } else { code << (15 - n) });
        code = (code + bits) << 1;
    }
    values.iter().for_each(|&v| fifo(value).write_value(u32::from(v)));
}
