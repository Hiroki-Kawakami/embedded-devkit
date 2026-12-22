/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The 2D-DMA, which moves pictures between memory and the media peripherals:
 * its descriptors, and transfers that wait for the channels they need.
 */

use core::cell::UnsafeCell;
use core::hint::spin_loop;
use core::mem;
use core::ptr;
use core::sync::atomic::{AtomicBool, Ordering, fence};
use core::task::{Context, Poll, Waker};

use devkit::cache;
use devkit::hal;
use devkit::sync::{OnceLock, Spinlock, critical};

use crate::interrupt::{Interrupt, Source};
use crate::regs::{DMA2D, HP_SYS_CLKRST};

const OUTS: usize = 3;
const INS: usize = 2;
const NON_CACHEABLE: usize = 0x4000_0000;
/// Of the sizes in descriptors.
pub(crate) const MAX_SIZE: u32 = (1 << 14) - 1;
const BURST_128: u32 = 4;
const NO_PERIPHERAL: u32 = 7;
const NO_CONVERSION: u32 = 7;

const IN_DONE: u32 = 1 << 0;
const IN_SUC_EOF: u32 = 1 << 1;
const IN_ERR_EOF: u32 = 1 << 2;
const IN_DSCR_ERR: u32 = 1 << 3;
const IN_ENDS: u32 = IN_SUC_EOF | IN_ERR_EOF | IN_DSCR_ERR;

/// How pixels lie in memory: byte formats are named in the order of the bytes,
/// `Rgb565` and `Argb8888` by the bits of a little-endian word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Argb8888,
    Rgb888,
    Bgr888,
    Rgb565,
    L8,
    A8,
    Yuv444,
    /// 4:2:0 with two rows packed together.
    Yuv420,
}

impl Format {
    pub const fn bits(self) -> usize {
        match self {
            Self::L8 | Self::A8 => 8,
            Self::Yuv420 => 12,
            Self::Rgb565 => 16,
            Self::Rgb888 | Self::Bgr888 | Self::Yuv444 => 24,
            Self::Argb8888 => 32,
        }
    }

    const fn descriptor_code(self) -> u32 {
        match self.bits() {
            8 => 1,
            12 => 2,
            16 => 3,
            24 => 4,
            _ => 5,
        }
    }
}

/// How YUV pixels convert to and from RGB.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Yuv {
    pub full_range: bool,
    pub bt709: bool,
}

/// A converter computes `256 * out = a * in0 + b * in1 + c * in2 + d` for each
/// row.
pub(crate) type Matrix = [[i32; 4]; 3];

const LIMITED_BT601: Matrix = [[298, 0, 409, -56906], [298, -100, -208, 34707], [298, 516, 0, -70836]];
const LIMITED_BT709: Matrix = [[298, 0, 459, -63367], [298, -55, -136, 19681], [298, 541, 0, -73918]];
const FULL_BT601: Matrix = [[256, 0, 359, -45952], [256, -88, -183, 34688], [256, 454, 0, -58112]];
const FULL_BT709: Matrix = [[256, 0, 403, -51584], [256, -48, -120, 21504], [256, 475, 0, -60800]];

impl Yuv {
    pub(crate) fn to_rgb(self) -> &'static Matrix {
        match (self.full_range, self.bt709) {
            (false, false) => &LIMITED_BT601,
            (false, true) => &LIMITED_BT709,
            (true, false) => &FULL_BT601,
            (true, true) => &FULL_BT709,
        }
    }
}

fn matrix_words([a, b, c, d]: [i32; 4]) -> [u32; 2] {
    [(a as u32 & 0x3ff) | (b as u32 & 0x7ff) << 10, (c as u32 & 0x3ff) | (d as u32 & 0x3_ffff) << 10]
}

#[derive(Clone, Copy, Debug)]
pub struct Picture {
    pub address: usize,
    /// In pixels.
    pub stride: u32,
    pub height: u32,
    pub format: Format,
    /// Ignored for other formats than YUV.
    pub yuv: Yuv,
}

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// In internal memory. The hardware and the CPU, which uses the address that is
/// not cached, access it at the same time.
#[repr(C, align(64))]
pub(crate) struct Descriptor(UnsafeCell<[u32; 5]>);

unsafe impl Sync for Descriptor {}
unsafe impl Send for Descriptor {}

impl Descriptor {
    pub(crate) const fn new() -> Self {
        Self(UnsafeCell::new([0; 5]))
    }

    /// Has to be called once it is where it stays, before anything else.
    pub(crate) fn uncache(&self) {
        let start = self.0.get().cast::<u8>();
        cache::writeback(start, size_of::<Self>());
        unsafe { cache::invalidate(start, size_of::<Self>()) };
    }

    fn address(&self) -> u32 {
        self.0.get().addr() as u32
    }

    fn write(&self, words: [u32; 5]) {
        let uncached = (self.0.get().addr() + NON_CACHEABLE) as *mut u32;
        for (i, word) in words.into_iter().enumerate() {
            unsafe { uncached.add(i).write_volatile(word) };
        }
        fence(Ordering::SeqCst);
    }

    /// `block` of `picture`, and the end of the transfer.
    pub(crate) fn write_block(&self, picture: &Picture, block: Block) {
        self.write_picture(picture, block, 1 << 30, 0);
    }

    /// All of `picture`, in blocks of `width` and `height` from its start.
    pub(crate) fn write_blocks(&self, picture: &Picture, width: u32, height: u32) {
        self.write_picture(picture, Block { x: 0, y: 0, width, height }, 0, 1 << 28);
    }

    fn write_picture(&self, picture: &Picture, block: Block, eof: u32, repeat: u32) {
        self.write([
            block.height | block.width << 14 | 1 << 29 | eof | 1 << 31,
            picture.height | picture.stride << 14 | picture.format.descriptor_code() << 28,
            block.y | block.x << 14 | repeat,
            picture.address as u32,
            0,
        ]);
    }

    pub(crate) fn write_bytes(&self, bytes: &[u8]) {
        let len = bytes.len() as u32;
        let (low, high) = (len & MAX_SIZE, len >> 14);
        self.write([low | low << 14 | 1 << 31, high | high << 14, 0, bytes.as_ptr().addr() as u32, 0]);
    }

    pub(crate) fn link(&self, next: &Descriptor) {
        let uncached = (self.0.get().addr() + NON_CACHEABLE) as *mut u32;
        unsafe { uncached.add(4).write_volatile(next.address()) };
        fence(Ordering::SeqCst);
    }
}

/// What a transfer is for. Each serves one transfer at a time.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Port {
    Jpeg,
    Srm,
    Blend,
}

const PORTS: usize = 3;

impl Port {
    /// The channels that write to memory: only 0 converts colors and puts the
    /// blocks of the JPEG codec in order.
    fn ins(self) -> u32 {
        if self == Self::Jpeg { 1 << 0 } else { (1 << INS) - 1 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    Waiting,
    Running,
    Done,
    Failed,
}

pub(crate) type Handler = unsafe fn(arg: *const ());

/// Runs in interrupt context when a transfer ended by itself, with whether it
/// went well.
#[derive(Clone, Copy)]
pub struct Hook {
    pub handler: unsafe fn(arg: *const (), done: bool),
    pub arg: *const (),
}

/// `outs` read memory, `input` writes it.
#[derive(Clone, Copy)]
pub(crate) struct Channels {
    outs: [u8; 2],
    count: u8,
    input: u8,
}

/// Belongs to `POOL` once it is submitted.
pub(crate) struct Transfer {
    port: Port,
    outs: u8,
    state: State,
    channels: Channels,
    start: unsafe fn(arg: *const (), channels: &Channels),
    arg: *const (),
    described: Option<Handler>,
    ended: Option<Hook>,
    waker: Option<Waker>,
    order: u32,
    next: *mut Transfer,
}

unsafe impl Send for Transfer {}

impl Transfer {
    /// `outs` channels read memory for it. `start` connects and starts them,
    /// in a critical section.
    pub(crate) const fn new(port: Port, outs: u8, start: unsafe fn(*const (), &Channels), arg: *const ()) -> Self {
        Self {
            port,
            outs,
            state: State::Idle,
            channels: Channels { outs: [0; 2], count: 0, input: 0 },
            start,
            arg,
            described: None,
            ended: None,
            waker: None,
            order: 0,
            next: ptr::null_mut(),
        }
    }

    /// `handler` runs whenever a descriptor of memory to write is done. One run
    /// may stand for several.
    pub(crate) const fn on_descriptor(mut self, handler: Handler) -> Self {
        self.described = Some(handler);
        self
    }

    pub(crate) const fn on_end(mut self, hook: Hook) -> Self {
        self.ended = Some(hook);
        self
    }
}

struct Queue {
    head: *mut Transfer,
    tail: *mut Transfer,
}

struct Pool {
    free_outs: u32,
    free_ins: u32,
    busy_ports: u32,
    queues: [Queue; PORTS],
    order: u32,
    running: [*mut Transfer; INS],
}

unsafe impl Send for Pool {}

static POOL: Spinlock<Pool> = Spinlock::new(Pool {
    free_outs: (1 << OUTS) - 1,
    free_ins: (1 << INS) - 1,
    busy_ports: 0,
    queues: [const { Queue { head: ptr::null_mut(), tail: ptr::null_mut() } }; PORTS],
    order: 0,
    running: [ptr::null_mut(); INS],
});

/// Whether the interrupt of each channel calls handlers of a transfer.
static HANDLING: [AtomicBool; INS] = [const { AtomicBool::new(false) }; INS];

fn take_highest(free: &mut u32, allowed: u32) -> Option<u8> {
    let channel = (*free & allowed).checked_ilog2()?;
    *free &= !(1 << channel);
    Some(channel as u8)
}

impl Pool {
    fn take_channels(&mut self, port: Port, count: u8) -> Option<Channels> {
        let (mut free_outs, mut free_ins) = (self.free_outs, self.free_ins);
        let mut outs = [0; 2];
        for out in &mut outs[..usize::from(count)] {
            *out = take_highest(&mut free_outs, u32::MAX)?;
        }
        let input = take_highest(&mut free_ins, port.ins())?;
        (self.free_outs, self.free_ins) = (free_outs, free_ins);
        Some(Channels { outs, count, input })
    }

    /// Starts what waits, first come first served, up to the first one that
    /// lacks channels. What waits for its port holds up nothing else.
    unsafe fn start_waiting(&mut self) {
        loop {
            let waiting = self.queues.iter().enumerate().filter(|(port, q)| self.busy_ports & 1 << port == 0 && !q.head.is_null());
            let Some((port, t)) = waiting
                .map(|(port, q)| (port, q.head))
                .min_by_key(|&(_, t)| unsafe { (*t).order }.wrapping_sub(self.order))
            else {
                return;
            };
            unsafe {
                let Some(channels) = self.take_channels((*t).port, (*t).outs) else { return };
                self.queues[port].head = (*t).next;
                if (*t).next.is_null() {
                    self.queues[port].tail = ptr::null_mut();
                }
                self.busy_ports |= 1 << port;
                self.running[usize::from(channels.input)] = t;
                (*t).channels = channels;
                (*t).state = State::Running;
                channels.reset((*t).described.is_some());
                ((*t).start)((*t).arg, &channels);
            }
        }
    }

    unsafe fn release(&mut self, t: *mut Transfer) {
        let Channels { outs, count, input } = unsafe { (*t).channels };
        let input = usize::from(input);
        DMA2D.in_int_ena_ch(input).write(|w| w.0 = 0);
        DMA2D.in_peri_sel_ch(input).write(|w| w.set_in_peri_sel_ch(NO_PERIPHERAL));
        for &out in &outs[..usize::from(count)] {
            DMA2D.out_peri_sel_ch(usize::from(out)).write(|w| w.set_out_peri_sel_ch(NO_PERIPHERAL));
            self.free_outs |= 1 << out;
        }
        self.free_ins |= 1 << input;
        self.busy_ports &= !(1 << unsafe { (*t).port } as u32);
        self.running[input] = ptr::null_mut();
    }

    unsafe fn unlink(&mut self, t: *mut Transfer) {
        unsafe {
            let queue = &mut self.queues[(*t).port as usize];
            let mut previous: *mut Transfer = ptr::null_mut();
            let mut at = queue.head;
            while at != t {
                previous = at;
                at = (*at).next;
            }
            *(if previous.is_null() { &raw mut queue.head } else { &raw mut (*previous).next }) = (*t).next;
            if queue.tail == t {
                queue.tail = previous;
            }
        }
    }
}

/// Queues `t`, or starts it if nothing is in its way. From any context.
///
/// # Safety
/// `t` has to stay where it is, and what it accesses valid, until it is stopped
/// or `poll` returned that it ended. The transfer `t` had before has to be over.
pub(crate) unsafe fn submit(t: *mut Transfer) {
    POOL.with(|pool| unsafe {
        (*t).state = State::Waiting;
        (*t).next = ptr::null_mut();
        (*t).order = pool.order;
        pool.order = pool.order.wrapping_add(1);
        let queue = &mut pool.queues[(*t).port as usize];
        *(if queue.tail.is_null() { &raw mut queue.head } else { &raw mut (*queue.tail).next }) = t;
        queue.tail = t;
        pool.start_waiting();
    });
}

/// Whether the transfer went well, once it is over.
///
/// # Safety
/// `t` has to be valid.
pub(crate) unsafe fn poll(t: *mut Transfer, cx: &mut Context<'_>) -> Poll<bool> {
    // Cloned and dropped outside the critical section.
    let mut waker = Some(cx.waker().clone());
    let state = POOL.with(|_| unsafe {
        if matches!((*t).state, State::Waiting | State::Running) {
            mem::swap(&mut (*t).waker, &mut waker);
        }
        (*t).state
    });
    drop(waker);
    match state {
        State::Waiting | State::Running => Poll::Pending,
        state => Poll::Ready(state == State::Done),
    }
}

/// Takes `t` back if it still waits, and returns whether it runs.
///
/// # Safety
/// `t` has to be valid.
pub(crate) unsafe fn cancel(t: *mut Transfer) -> bool {
    POOL.with(|pool| unsafe {
        if (*t).state == State::Waiting {
            pool.unlink(t);
            (*t).state = State::Failed;
            // It may have held up others.
            pool.start_waiting();
        }
        (*t).state == State::Running
    })
}

/// Makes the hardware look again at the link of the last descriptor of memory
/// to write, if `t` runs.
///
/// # Safety
/// `t` has to be valid.
pub(crate) unsafe fn follow_link(t: *mut Transfer) {
    POOL.with(|_| unsafe {
        if (*t).state == State::Running {
            DMA2D.in_link_conf_ch(usize::from((*t).channels.input)).modify(|w| w.set_inlink_restart_ch(true));
        }
    });
}

/// Ends `t` if it is not over. After this, none of its handlers runs. Only in
/// threads.
///
/// # Safety
/// `t` has to be valid.
pub(crate) unsafe fn stop(t: *mut Transfer) {
    let (input, waker) = POOL.with(|pool| unsafe {
        match (*t).state {
            State::Waiting => pool.unlink(t),
            State::Running => {
                (*t).channels.stop();
                pool.release(t);
            }
            _ => return (usize::from((*t).channels.input), None),
        }
        (*t).state = State::Failed;
        pool.start_waiting();
        (usize::from((*t).channels.input), (*t).waker.take())
    });
    drop(waker);
    while HANDLING[input].load(Ordering::Acquire) {
        spin_loop();
    }
}

unsafe fn on_input(arg: *mut ()) {
    let input = arg.addr();
    let (described, ended, waker) = POOL.with(|pool| {
        let events = DMA2D.in_int_st_ch(input).read().0;
        DMA2D.in_int_clr_ch(input).write(|w| w.0 = events);
        let t = pool.running[input];
        if t.is_null() {
            return (None, None, None);
        }
        HANDLING[input].store(true, Ordering::Relaxed);
        unsafe {
            let described = (*t).described.filter(|_| events & IN_DONE != 0).map(|handler| (handler, (*t).arg));
            if events & IN_ENDS == 0 {
                return (described, None, None);
            }
            let done = events & (IN_ERR_EOF | IN_DSCR_ERR) == 0;
            pool.release(t);
            let (ended, waker) = ((*t).ended, (*t).waker.take());
            (*t).state = if done { State::Done } else { State::Failed };
            pool.start_waiting();
            (described, ended.map(|hook| (hook, done)), waker)
        }
    });
    if let Some((handler, arg)) = described {
        unsafe { handler(arg) };
    }
    if let Some((Hook { handler, arg }, done)) = ended {
        unsafe { handler(arg, done) };
    }
    if let Some(waker) = waker {
        waker.wake();
    }
    HANDLING[input].store(false, Ordering::Release);
}

/// Sets the 2D-DMA up on the first call.
pub(crate) fn init() -> hal::Result<()> {
    static INTERRUPTS: OnceLock<[Interrupt; INS]> = OnceLock::new();
    INTERRUPTS
        .get_or_try_init(|| {
            critical(|| {
                HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_dma2d_sys_clk_en(true));
                HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_dma2d(true));
                HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_dma2d(false));
            });
            DMA2D.rst_conf().modify(|w| {
                w.set_clk_en(true);
                w.set_axim_rd_rst(true);
                w.set_axim_wr_rst(true);
            });
            DMA2D.rst_conf().modify(|w| {
                w.set_axim_rd_rst(false);
                w.set_axim_wr_rst(false);
            });
            DMA2D.out_arb_config().write(|w| w.0 = 0);
            DMA2D.in_arb_config().write(|w| w.0 = 0);
            let interrupt = |source, input| unsafe { Interrupt::new(source, None, on_input, ptr::without_provenance_mut(input)) };
            let interrupts = [interrupt(Source::Dma2dInCh0, 0)?, interrupt(Source::Dma2dInCh1, 1)?];
            interrupts.iter().for_each(Interrupt::enable);
            Ok(interrupts)
        })
        .map(|_| ())
}

pub(crate) struct OutConfig {
    pub peripheral: u32,
    /// The size of the blocks that the peripheral asks for, if it does.
    pub request: Option<(u32, u32)>,
    /// From `Yuv444` to `Bgr888`.
    pub convert: Option<&'static Matrix>,
}

pub(crate) struct InConfig {
    pub peripheral: u32,
    /// The peripheral tells where each block goes.
    pub addressed: bool,
    pub convert: Option<Conversion>,
    /// Blocks of the JPEG codec, to be put in order: 0 for 8x8, 1 for 16x8 and
    /// 2 for 16x16.
    pub macro_block: Option<u32>,
}

/// From the YUV of the JPEG codec, on channel 0.
#[derive(Clone, Copy)]
pub(crate) struct Conversion {
    pub matrix: &'static Matrix,
    pub rgb565: bool,
    /// The first byte of a pixel is the red one.
    pub red_first: bool,
}

const NO_MACRO_BLOCK: u32 = 3;
const SCRAMBLE_NONE: u32 = 0;
const SCRAMBLE_REVERSE: u32 = 5;

impl Channels {
    fn reset(&self, described: bool) {
        for &out in &self.outs[..usize::from(self.count)] {
            let out = usize::from(out);
            let conf = DMA2D.out_conf0_ch(out);
            DMA2D.out_link_conf_ch(out).modify(|w| w.set_outlink_stop_ch(true));
            conf.modify(|w| w.set_out_cmd_disable_ch(true));
            while !DMA2D.out_state_ch(out).read().out_reset_avail_ch() {
                spin_loop();
            }
            conf.modify(|w| w.set_out_rst_ch(true));
            conf.modify(|w| w.set_out_rst_ch(false));
            conf.modify(|w| w.set_out_cmd_disable_ch(false));
        }
        let input = usize::from(self.input);
        let conf = DMA2D.in_conf0_ch(input);
        DMA2D.in_link_conf_ch(input).modify(|w| w.set_inlink_stop_ch(true));
        conf.modify(|w| w.set_in_cmd_disable_ch(true));
        while !DMA2D.in_state_ch(input).read().in_reset_avail_ch() {
            spin_loop();
        }
        conf.modify(|w| w.set_in_rst_ch(true));
        conf.modify(|w| w.set_in_rst_ch(false));
        conf.modify(|w| w.set_in_cmd_disable_ch(false));
        DMA2D.in_int_clr_ch(input).write(|w| w.0 = u32::MAX);
        DMA2D.in_int_ena_ch(input).write(|w| w.0 = IN_ENDS | if described { IN_DONE } else { 0 });
    }

    fn stop(&self) {
        DMA2D.in_link_conf_ch(usize::from(self.input)).modify(|w| w.set_inlink_stop_ch(true));
        for &out in &self.outs[..usize::from(self.count)] {
            DMA2D.out_link_conf_ch(usize::from(out)).modify(|w| w.set_outlink_stop_ch(true));
        }
    }

    /// Starts the `n`th channel that reads memory.
    pub(crate) fn start_out(&self, n: usize, config: &OutConfig, first: &Descriptor) {
        let out = usize::from(self.outs[n]);
        DMA2D.out_peri_sel_ch(out).write(|w| w.set_out_peri_sel_ch(config.peripheral));
        DMA2D.out_conf0_ch(out).modify(|w| {
            w.set_out_reorder_en_ch(false);
            w.set_out_dscr_port_en_ch(config.request.is_some());
            w.set_out_check_owner_ch(false);
            w.set_out_auto_wrback_ch(false);
            w.set_out_eof_mode_ch(true);
            w.set_outdscr_burst_en_ch(true);
            w.set_out_mem_burst_length_ch(BURST_128);
            w.set_out_page_bound_en_ch(true);
            w.set_out_macro_block_size_ch(NO_MACRO_BLOCK);
        });
        if let Some((width, height)) = config.request {
            DMA2D.out_dscr_port_blk_ch(out).write(|w| {
                w.set_out_dscr_port_blk_h_ch(width);
                w.set_out_dscr_port_blk_v_ch(height);
            });
        }
        DMA2D.out_color_convert_ch(out).write(|w| {
            w.set_out_color_input_sel_ch(if config.convert.is_some() { 3 } else { NO_CONVERSION });
            w.set_out_color_3b_proc_en_ch(config.convert.is_some());
            w.set_out_color_output_sel_ch(2);
        });
        if let Some(&[h, m, l]) = config.convert {
            let ([h0, h1], [m0, m1], [l0, l1]) = (matrix_words(h), matrix_words(m), matrix_words(l));
            DMA2D.out_color_param0_ch(out).write(|w| w.0 = h0);
            DMA2D.out_color_param1_ch(out).write(|w| w.0 = h1);
            DMA2D.out_color_param2_ch(out).write(|w| w.0 = m0);
            DMA2D.out_color_param3_ch(out).write(|w| w.0 = m1);
            DMA2D.out_color_param4_ch(out).write(|w| w.0 = l0);
            DMA2D.out_color_param5_ch(out).write(|w| w.0 = l1);
        }
        // The converter takes V first and Y last.
        let scramble = if config.convert.is_some() { SCRAMBLE_REVERSE } else { SCRAMBLE_NONE };
        DMA2D.out_scramble_ch(out).write(|w| w.set_out_scramble_sel_pre_ch(scramble));
        DMA2D.out_link_addr_ch(out).write(|w| w.set_outlink_addr_ch(first.address()));
        DMA2D.out_link_conf_ch(out).modify(|w| w.set_outlink_start_ch(true));
    }

    pub(crate) fn start_in(&self, config: &InConfig, first: &Descriptor) {
        let input = usize::from(self.input);
        DMA2D.in_peri_sel_ch(input).write(|w| w.set_in_peri_sel_ch(config.peripheral));
        DMA2D.in_conf0_ch(input).modify(|w| {
            w.set_in_mem_trans_en_ch(false);
            w.set_in_reorder_en_ch(config.macro_block.is_some());
            w.set_in_dscr_port_en_ch(config.addressed);
            w.set_in_check_owner_ch(false);
            w.set_indscr_burst_en_ch(true);
            w.set_in_mem_burst_length_ch(BURST_128);
            w.set_in_page_bound_en_ch(true);
            w.set_in_macro_block_size_ch(config.macro_block.unwrap_or(NO_MACRO_BLOCK));
        });
        if input == 0 {
            DMA2D.in_color_convert_ch0().write(|w| {
                w.set_in_color_input_sel_ch0(if config.convert.is_some() { 0 } else { NO_CONVERSION });
                w.set_in_color_3b_proc_en_ch0(config.convert.is_some());
                w.set_in_color_output_sel_ch0(if config.convert.is_some_and(|c| c.rgb565) { 0 } else { 1 });
            });
            let red_first = config.convert.is_some_and(|c| c.red_first);
            DMA2D.in_scramble_ch0().write(|w| {
                w.set_in_scramble_sel_pre_ch0(SCRAMBLE_NONE);
                w.set_in_scramble_sel_post_ch0(if red_first { SCRAMBLE_REVERSE } else { SCRAMBLE_NONE });
            });
        }
        if let Some(Conversion { matrix: &[h, m, l], .. }) = config.convert {
            let ([h0, h1], [m0, m1], [l0, l1]) = (matrix_words(h), matrix_words(m), matrix_words(l));
            DMA2D.in_color_param0_ch0().write(|w| w.0 = h0);
            DMA2D.in_color_param1_ch0().write(|w| w.0 = h1);
            DMA2D.in_color_param2_ch0().write(|w| w.0 = m0);
            DMA2D.in_color_param3_ch0().write(|w| w.0 = m1);
            DMA2D.in_color_param4_ch0().write(|w| w.0 = l0);
            DMA2D.in_color_param5_ch0().write(|w| w.0 = l1);
        }
        DMA2D.in_link_addr_ch(input).write(|w| w.set_inlink_addr_ch(first.address()));
        DMA2D.in_link_conf_ch(input).modify(|w| {
            w.set_inlink_auto_ret_ch(false);
            w.set_inlink_start_ch(true);
        });
    }
}
