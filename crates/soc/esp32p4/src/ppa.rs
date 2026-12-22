/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The PPA: one engine that scales, rotates and mirrors pictures, and one that
 * blends and fills them.
 */

use core::future::Future;
use core::pin::Pin;
use core::ptr;
use core::task::{Context, Poll};

use devkit::hal::{self, Error};
use devkit::sync::{OnceLock, critical};
use devkit::time::{Duration, Instant};
use devkit::{cache, thread};

pub use crate::dma2d::{Block, Format, Hook, Picture, Yuv};
use crate::dma2d::{self, Channels, Descriptor, InConfig, MAX_SIZE, Matrix, OutConfig, Port, Transfer};
use crate::regs::ppa::{BlendByteOrder, BlendColorMode, BlendFixAlpha, SrByteOrder, SrColorMode, SrFixAlpha, SrScalRotate};
use crate::regs::{HP_SYS_CLKRST, PPA};

const DROP_TIMEOUT: Duration = Duration::from_secs(1);

const OUT_SRM: u32 = 1;
const OUT_BACKGROUND: u32 = 2;
const OUT_FOREGROUND: u32 = 3;
const IN_SRM: u32 = 1;
const IN_BLEND: u32 = 2;

/// The blocks that the scaling engine works in.
const MACRO_BLOCK: u32 = 16;
pub const SCALE_ONE: u32 = 16;
const MAX_SCALE: u32 = 256 * SCALE_ONE - 1;

/// What is done to the alpha of the pixels that are read.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Alpha {
    #[default]
    Keep,
    Fixed(u8),
    /// Multiplied by `n / 256`.
    Scale(u8),
    Invert,
}

#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub picture: Picture,
    pub block: Block,
    /// Exchanges red and blue.
    pub rgb_swap: bool,
    /// Reverses the bytes of each pixel, of `Argb8888` and `Rgb565` only.
    pub byte_swap: bool,
    pub alpha: Alpha,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Rotation {
    #[default]
    R0,
    R90,
    R180,
    R270,
}

/// Scales `source`, rotates it counter-clockwise, and then mirrors it.
#[derive(Clone, Copy, Debug)]
pub struct Srm {
    pub source: Source,
    pub target: Picture,
    /// Where it goes; its size has to be what `source` comes to.
    pub block: Block,
    /// In sixteenths, from 1.
    pub scale_x: u32,
    pub scale_y: u32,
    pub rotation: Rotation,
    pub mirror_x: bool,
    pub mirror_y: bool,
}

/// Lays `foreground` over `background`, blocks of the size of `block`.
#[derive(Clone, Copy, Debug)]
pub struct Blend {
    /// May be of `target`.
    pub background: Source,
    pub foreground: Source,
    /// The red, green and blue of a foreground in `A8`.
    pub color: [u8; 3],
    pub target: Picture,
    pub block: Block,
}

#[derive(Clone, Copy, Debug)]
pub struct Fill {
    pub target: Picture,
    pub block: Block,
    /// Alpha, red, green and blue.
    pub color: [u8; 4],
}

#[derive(Clone, Copy, Debug)]
pub enum Operation {
    Srm(Srm),
    Blend(Blend),
    Fill(Fill),
}

#[derive(Clone, Copy)]
enum Setup {
    None,
    Srm {
        source: (Picture, Block),
        target: (Picture, Block),
        convert: Option<&'static Matrix>,
        color_mode: SrColorMode,
        byte_order: SrByteOrder,
        alpha: SrFixAlpha,
        scale_rotate: SrScalRotate,
    },
    Blend {
        background: (Picture, Block),
        foreground: (Picture, Block),
        target: (Picture, Block),
        color_mode: BlendColorMode,
        byte_order: BlendByteOrder,
        alpha: BlendFixAlpha,
        color: [u8; 3],
    },
    Fill {
        target: (Picture, Block),
        color_mode: BlendColorMode,
        color: u32,
    },
}

/// Where an operation waits for its turn, and is kept while it runs.
pub struct Slot {
    transfer: Transfer,
    setup: Setup,
}

unsafe impl Send for Slot {}

impl Slot {
    pub const fn new() -> Self {
        Self { transfer: Transfer::new(Port::Srm, 0, start, ptr::null()), setup: Setup::None }
    }
}

impl Default for Slot {
    fn default() -> Self {
        Self::new()
    }
}

/// Each of one transfer at a time, written once that has its channels.
static SRM: [Descriptor; 2] = [const { Descriptor::new() }; 2];
static BLEND: [Descriptor; 3] = [const { Descriptor::new() }; 3];

/// Sets the PPA up on the first call.
pub fn init() -> hal::Result<()> {
    static READY: OnceLock<()> = OnceLock::new();
    READY
        .get_or_try_init(|| {
            dma2d::init()?;
            critical(|| {
                HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_ppa_sys_clk_en(true));
                HP_SYS_CLKRST.hp_rst_en1().modify(|w| w.set_reg_rst_en_ppa(true));
                HP_SYS_CLKRST.hp_rst_en1().modify(|w| w.set_reg_rst_en_ppa(false));
            });
            SRM.iter().chain(&BLEND).for_each(Descriptor::uncache);
            Ok(())
        })
        .map(|_| ())
}

/// Whether the PPA can do `operation`: `InvalidArgument` or `Unsupported` if
/// not.
pub fn check(operation: &Operation) -> hal::Result<()> {
    setup(operation).map(|_| ())
}

/// Queues `operation`, after writing back and dropping what the caches hold of
/// its pictures.
///
/// # Safety
/// `slot` must not move, and the pictures must stay valid, until the job is
/// dropped. Until then, nothing else may access what it writes, nor write what
/// it reads. The job must not be leaked.
pub unsafe fn submit(operation: &Operation, slot: *mut Slot) -> hal::Result<Job> {
    init()?;
    let setup = setup(operation)?;
    match operation {
        Operation::Srm(op) => {
            writeback(&op.source.picture, &op.source.block);
            writeback_invalidate(&op.target, &op.block);
        }
        Operation::Blend(op) => {
            writeback(&op.background.picture, &op.background.block);
            writeback(&op.foreground.picture, &op.foreground.block);
            writeback_invalidate(&op.target, &op.block);
        }
        Operation::Fill(op) => writeback_invalidate(&op.target, &op.block),
    }
    unsafe { enqueue(setup, slot, None) };
    Ok(Job { slot })
}

/// Queues `operation` as `submit` does, but leaves the caches to the caller,
/// and calls `hook` at its end. Also from interrupt context, once `init` was
/// called.
///
/// # Safety
/// As for `submit`, until `hook` was called or `settle` returned.
pub unsafe fn chain(operation: &Operation, slot: *mut Slot, hook: Hook) -> hal::Result<()> {
    let setup = setup(operation)?;
    unsafe { enqueue(setup, slot, Some(hook)) };
    Ok(())
}

/// Waits for what was chained with `slot` last, or stops it if it does not
/// end. Its hook does not run after this. Only in threads.
///
/// # Safety
/// `slot` has to be valid.
pub unsafe fn settle(slot: *mut Slot) {
    let transfer = unsafe { &raw mut (*slot).transfer };
    let start = Instant::now();
    while unsafe { dma2d::cancel(transfer) } {
        if start.elapsed() >= DROP_TIMEOUT {
            devkit::error!("PPA: an operation did not end, and was stopped");
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    unsafe { dma2d::stop(transfer) };
}

/// An operation that is queued or runs. Dropping it takes it out of the queue,
/// or waits until it ends.
pub struct Job {
    slot: *mut Slot,
}

unsafe impl Send for Job {}

impl Future for Job {
    type Output = hal::Result<()>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<hal::Result<()>> {
        let slot = self.slot;
        let done = unsafe { dma2d::poll(&raw mut (*slot).transfer, cx) };
        done.map(|done| {
            if !done {
                devkit::error!("PPA: the transfer of an operation failed");
                return Err(Error::Bus);
            }
            Ok(())
        })
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        unsafe { settle(self.slot) };
    }
}

unsafe fn enqueue(setup: Setup, slot: *mut Slot, hook: Option<Hook>) {
    let (port, outs) = match setup {
        Setup::Srm { .. } => (Port::Srm, 1),
        Setup::Blend { .. } => (Port::Blend, 2),
        Setup::Fill { .. } | Setup::None => (Port::Blend, 0),
    };
    let transfer = Transfer::new(port, outs, start, slot.cast_const().cast());
    let transfer = match hook {
        Some(hook) => transfer.on_end(hook),
        None => transfer,
    };
    unsafe {
        *slot = Slot { transfer, setup };
        dma2d::submit(&raw mut (*slot).transfer);
    }
}

/// The bytes from the first to the last pixel of `block`.
fn span(picture: &Picture, block: &Block) -> (*const u8, usize) {
    let bytes = |pixels: u32| pixels as usize * picture.format.bits() / 8;
    let first = block.y as usize * bytes(picture.stride) + bytes(block.x);
    let last = (block.y + block.height - 1) as usize * bytes(picture.stride) + bytes(block.x + block.width);
    ((picture.address + first) as *const u8, last - first)
}

fn writeback(picture: &Picture, block: &Block) {
    let (start, len) = span(picture, block);
    cache::writeback(start, len);
}

/// For memory that is written by hardware next.
pub fn writeback_invalidate(picture: &Picture, block: &Block) {
    let (start, len) = span(picture, block);
    cache::writeback(start, len);
    unsafe { cache::invalidate(start, len) };
}

fn check_block(picture: &Picture, block: &Block) -> hal::Result<()> {
    let Block { x, y, width, height } = *block;
    let fits = |at: u32, size: u32, limit: u32| size != 0 && limit <= MAX_SIZE && at <= limit && size <= limit - at;
    let even = |values: [u32; 6]| values.iter().all(|v| v.is_multiple_of(2));
    let aligned = picture.format != Format::Yuv420 || even([x, y, width, height, picture.stride, picture.height]);
    if picture.address == 0 || !fits(x, width, picture.stride) || !fits(y, height, picture.height) || !aligned {
        return Err(Error::InvalidArgument);
    }
    Ok(())
}

fn check_source(source: &Source) -> hal::Result<()> {
    check_block(&source.picture, &source.block)?;
    let format = source.picture.format;
    let rgb = matches!(format, Format::Argb8888 | Format::Rgb888 | Format::Bgr888 | Format::Rgb565);
    if source.rgb_swap && !rgb || source.byte_swap && !matches!(format, Format::Argb8888 | Format::Rgb565) {
        return Err(Error::InvalidArgument);
    }
    Ok(())
}

/// The number of an RGB format. The engines take the blue byte first.
fn rgb_mode(format: Format) -> Option<u32> {
    match format {
        Format::Argb8888 => Some(0),
        Format::Bgr888 => Some(1),
        Format::Rgb565 => Some(2),
        _ => None,
    }
}

fn read_mode(source: &Source) -> Option<(u32, bool)> {
    match source.picture.format {
        Format::Rgb888 => Some((1, !source.rgb_swap)),
        format => Some((rgb_mode(format)?, source.rgb_swap)),
    }
}

const MODE_YUV420: u32 = 8;
const MODE_A8: u32 = 6;

fn alpha_mode(alpha: Alpha) -> (u32, u32, bool) {
    match alpha {
        Alpha::Keep => (0, 0, false),
        Alpha::Fixed(value) => (1, u32::from(value), false),
        Alpha::Scale(value) => (2, u32::from(value), false),
        Alpha::Invert => (0, 0, true),
    }
}

fn setup(operation: &Operation) -> hal::Result<Setup> {
    match operation {
        Operation::Srm(op) => setup_srm(op),
        Operation::Blend(op) => setup_blend(op),
        Operation::Fill(op) => {
            check_block(&op.target, &op.block)?;
            let mut color_mode = BlendColorMode(0);
            color_mode.set_blend_tx_cm(rgb_mode(op.target.format).ok_or(Error::Unsupported)?);
            Ok(Setup::Fill { target: (op.target, op.block), color_mode, color: u32::from_be_bytes(op.color) })
        }
    }
}

fn scaled(pixels: u32, scale: u32) -> u32 {
    pixels * scale / SCALE_ONE
}

fn setup_srm(op: &Srm) -> hal::Result<Setup> {
    let (source, target) = (&op.source, &op.target);
    check_source(source)?;
    check_block(target, &op.block)?;
    let scales = 1..=MAX_SCALE;
    if !scales.contains(&op.scale_x) || !scales.contains(&op.scale_y) {
        return Err(Error::InvalidArgument);
    }

    let mut color_mode = SrColorMode(0);
    let mut byte_order = SrByteOrder(0);
    let mut convert = None;
    match source.picture.format {
        Format::Yuv420 => color_mode.set_sr_rx_cm(MODE_YUV420),
        // The 2D-DMA makes RGB of it on the way.
        Format::Yuv444 => {
            color_mode.set_sr_rx_cm(1);
            convert = Some(source.picture.yuv.to_rgb());
        }
        _ => {
            let (mode, swap) = read_mode(source).ok_or(Error::Unsupported)?;
            color_mode.set_sr_rx_cm(mode);
            byte_order.set_sr_rx_rgb_swap_en(swap);
        }
    }
    color_mode.set_yuv_rx_range(source.picture.yuv.full_range);
    color_mode.set_yuv2rgb_protocol(source.picture.yuv.bt709);
    color_mode.set_sr_tx_cm(match target.format {
        Format::Yuv420 => MODE_YUV420,
        format => rgb_mode(format).ok_or(Error::Unsupported)?,
    });
    color_mode.set_yuv_tx_range(target.yuv.full_range);
    color_mode.set_rgb2yuv_protocol(target.yuv.bt709);
    byte_order.set_sr_rx_byte_swap_en(source.byte_swap);
    byte_order.set_sr_macro_bk_ro_bypass(needs_bypass(op));

    let (mode, value, invert) = alpha_mode(source.alpha);
    let mut alpha = SrFixAlpha(0);
    alpha.set_sr_rx_alpha_mod(mode);
    alpha.set_sr_rx_fix_alpha(value);
    alpha.set_sr_rx_alpha_inv(invert);

    let step = if target.format == Format::Yuv420 { !1 } else { !0 };
    let (scale_x, scale_y) = (op.scale_x & step, op.scale_y & step);
    if scale_x == 0 || scale_y == 0 {
        return Err(Error::Unsupported);
    }
    let mut scale_rotate = SrScalRotate(0);
    scale_rotate.set_sr_scal_x_int(scale_x / SCALE_ONE);
    scale_rotate.set_sr_scal_x_frag(scale_x % SCALE_ONE);
    scale_rotate.set_sr_scal_y_int(scale_y / SCALE_ONE);
    scale_rotate.set_sr_scal_y_frag(scale_y % SCALE_ONE);
    scale_rotate.set_sr_rotate_angle(op.rotation as u32);
    scale_rotate.set_sr_mirror_x(op.mirror_x);
    scale_rotate.set_sr_mirror_y(op.mirror_y);

    Ok(Setup::Srm {
        source: (source.picture, source.block),
        target: (*target, op.block),
        convert,
        color_mode,
        byte_order,
        alpha,
        scale_rotate,
    })
}

/// Whether the engine has to write its blocks as they come rather than in
/// order. In order, a last block that is smaller than the FIFO of the 2D-DMA
/// never arrives, and the transfer does not end.
fn needs_bypass(op: &Srm) -> bool {
    let Block { width, height, .. } = op.source.block;
    let turned = matches!(op.rotation, Rotation::R90 | Rotation::R270);
    let ((width, scale_x), (height, scale_y)) =
        if turned { ((height, op.scale_y), (width, op.scale_x)) } else { ((width, op.scale_x), (height, op.scale_y)) };
    let last = |size: u32, unit: u32| if size.is_multiple_of(unit) { unit } else { size % unit };
    let width_out = scaled(width, scale_x);
    let unit = if matches!(op.target.format, Format::Argb8888 | Format::Bgr888) { 32 } else { 64 };
    let bits = last(width_out, unit) * scaled(last(height, MACRO_BLOCK), scale_y) * op.target.format.bits() as u32;
    // Blocks of up to 1800 bits were seen to stall, which is more than the FIFO.
    const BYPASS_BELOW_BITS: u32 = 4096;
    (width_out > unit || height > MACRO_BLOCK) && bits < BYPASS_BELOW_BITS
}

fn setup_blend(op: &Blend) -> hal::Result<Setup> {
    check_source(&op.background)?;
    check_source(&op.foreground)?;
    check_block(&op.target, &op.block)?;
    let same = |block: &Block| (block.width, block.height) == (op.block.width, op.block.height);
    if !same(&op.background.block) || !same(&op.foreground.block) {
        return Err(Error::InvalidArgument);
    }

    let mut color_mode = BlendColorMode(0);
    let mut byte_order = BlendByteOrder(0);
    let (mode, swap) = read_mode(&op.background).ok_or(Error::Unsupported)?;
    color_mode.set_blend0_rx_cm(mode);
    byte_order.set_blend0_rx_rgb_swap_en(swap);
    byte_order.set_blend0_rx_byte_swap_en(op.background.byte_swap);
    let (mode, swap) = match op.foreground.picture.format {
        Format::A8 => (MODE_A8, false),
        _ => read_mode(&op.foreground).ok_or(Error::Unsupported)?,
    };
    color_mode.set_blend1_rx_cm(mode);
    byte_order.set_blend1_rx_rgb_swap_en(swap);
    byte_order.set_blend1_rx_byte_swap_en(op.foreground.byte_swap);
    color_mode.set_blend_tx_cm(rgb_mode(op.target.format).ok_or(Error::Unsupported)?);

    let mut alpha = BlendFixAlpha(0);
    let (mode, value, invert) = alpha_mode(op.background.alpha);
    alpha.set_blend0_rx_alpha_mod(mode);
    alpha.set_blend0_rx_fix_alpha(value);
    alpha.set_blend0_rx_alpha_inv(invert);
    let (mode, value, invert) = alpha_mode(op.foreground.alpha);
    alpha.set_blend1_rx_alpha_mod(mode);
    alpha.set_blend1_rx_fix_alpha(value);
    alpha.set_blend1_rx_alpha_inv(invert);

    Ok(Setup::Blend {
        background: (op.background.picture, op.background.block),
        foreground: (op.foreground.picture, op.foreground.block),
        target: (op.target, op.block),
        color_mode,
        byte_order,
        alpha,
        color: op.color,
    })
}

unsafe fn start(slot: *const (), channels: &Channels) {
    match unsafe { &(*slot.cast::<Slot>()).setup } {
        Setup::None => {}
        Setup::Srm { source, target, convert, color_mode, byte_order, alpha, scale_rotate } => {
            PPA.sr_scal_rotate().modify(|w| w.set_scal_rotate_rst(true));
            PPA.sr_scal_rotate().modify(|w| w.set_scal_rotate_rst(false));
            let [read, write] = &SRM;
            read.write_block(&source.0, source.1);
            // The engine tells the size of each block. That of the descriptor is
            // an error if it is 0, or odd in YUV 4:2:0.
            write.write_block(&target.0, Block { width: 2, height: 2, ..target.1 });
            // A block with the pixels around it.
            let request = if source.0.format == Format::Yuv420 { 20 } else { 18 };
            channels.start_out(0, &OutConfig { peripheral: OUT_SRM, request: Some((request, request)), convert: *convert }, read);
            channels.start_in(&InConfig { peripheral: IN_SRM, addressed: true, convert: None, macro_block: None }, write);
            PPA.sr_color_mode().write_value(*color_mode);
            PPA.sr_byte_order().write_value(*byte_order);
            PPA.sr_fix_alpha().write_value(*alpha);
            PPA.sr_scal_rotate().write_value(*scale_rotate);
            PPA.sr_scal_rotate().modify(|w| w.set_scal_rotate_start(true));
        }
        Setup::Blend { background, foreground, target, color_mode, byte_order, alpha, color } => {
            reset_blend();
            let [back, front, write] = &BLEND;
            back.write_block(&background.0, background.1);
            front.write_block(&foreground.0, foreground.1);
            write.write_block(&target.0, target.1);
            channels.start_out(0, &OutConfig { peripheral: OUT_BACKGROUND, request: None, convert: None }, back);
            channels.start_out(1, &OutConfig { peripheral: OUT_FOREGROUND, request: None, convert: None }, front);
            start_blend_in(channels, write);
            PPA.blend_color_mode().write_value(*color_mode);
            PPA.blend_byte_order().write_value(*byte_order);
            PPA.blend_fix_alpha().write_value(*alpha);
            PPA.blend_rgb().write(|w| {
                w.set_blend1_rx_r(u32::from(color[0]));
                w.set_blend1_rx_g(u32::from(color[1]));
                w.set_blend1_rx_b(u32::from(color[2]));
            });
            // Ranges that are empty, for no color key.
            PPA.ck_bg_low().write(|w| w.0 = 0xff_ffff);
            PPA.ck_bg_high().write(|w| w.0 = 0);
            PPA.ck_fg_low().write(|w| w.0 = 0xff_ffff);
            PPA.ck_fg_high().write(|w| w.0 = 0);
            PPA.ck_default().write(|w| w.0 = 0);
            run_blend(&target.1, false);
        }
        Setup::Fill { target, color_mode, color } => {
            reset_blend();
            let write = &BLEND[2];
            write.write_block(&target.0, target.1);
            start_blend_in(channels, write);
            PPA.blend_color_mode().write_value(*color_mode);
            PPA.blend_fix_pixel().write(|w| w.set_blend_tx_fix_pixel(*color));
            run_blend(&target.1, true);
        }
    }
}

fn reset_blend() {
    PPA.blend_trans_mode().modify(|w| w.set_blend_rst(true));
    PPA.blend_trans_mode().modify(|w| w.set_blend_rst(false));
}

fn start_blend_in(channels: &Channels, write: &Descriptor) {
    channels.start_in(&InConfig { peripheral: IN_BLEND, addressed: false, convert: None, macro_block: None }, write);
}

fn run_blend(block: &Block, fill: bool) {
    PPA.blend_tx_size().write(|w| {
        w.set_blend_hb(block.width);
        w.set_blend_vb(block.height);
    });
    PPA.blend_trans_mode().modify(|w| {
        w.set_blend_bypass(false);
        w.set_blend_fix_pixel_fill_en(fill);
    });
    PPA.blend_trans_mode().modify(|w| {
        w.set_blend_en(true);
        w.set_blend_trans_mode_update(true);
    });
}
