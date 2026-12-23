/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Threads that draw the strips of a frame and copy them to a framebuffer.
 */

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use devkit::device::display::View;
use devkit::heap::Caps;
use devkit::sync::Semaphore;
use devkit::thread::{self, JoinHandle};
use devkit::time::Instant;
use devkit_gfx::{Bgr888, ClipStore, DisplayList, ImageFormat, Pixel, Prepared, Rect, Rgb565, Rotation, Size, Surface, draw};
use media_engine::{Placement, Transform};

use super::strips::LaneBuffers;
use super::{Config, MAX_LANES, STRIPS_PER_LANE, view_target};
use crate::copies::{Copies, packed_image};
use crate::error::{Error, Result};

const LANE_STACK: usize = 8192;

/// What the lanes draw.
pub(crate) struct Work {
    pub list: *const DisplayList<'static, Caps>,
    pub prepared: Prepared<Caps>,
    pub strips: Vec<Rect, Caps>,
    pub view: Option<View>,
    pub format: ImageFormat,
    pub rotation: Rotation,
    pub buffers: LaneBuffers,
}

struct Shared {
    start: [Semaphore; MAX_LANES],
    done: Semaphore,
    stop: AtomicBool,
    next: AtomicUsize,
    raster_us: [AtomicU32; MAX_LANES],
    stall_us: [AtomicU32; MAX_LANES],
    work: UnsafeCell<Work>,
}

unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

pub(crate) struct Lanes {
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
}

/// Lanes at work, which is over once this is dropped.
struct Running<'a> {
    done: &'a Semaphore,
    left: usize,
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        for _ in 0..self.left {
            self.done.take();
        }
    }
}

impl Lanes {
    pub(crate) fn new(config: &Config) -> Result<Self> {
        let work = Work {
            list: ptr::null(),
            prepared: Prepared::new_in(config.data_caps),
            strips: Vec::with_capacity_in(64, config.data_caps),
            view: None,
            format: ImageFormat::Rgb565,
            rotation: Rotation::R0,
            buffers: [[ptr::null_mut(); STRIPS_PER_LANE]; MAX_LANES],
        };
        let shared = Arc::new(Shared {
            start: [const { Semaphore::new(0, 1) }; MAX_LANES],
            done: Semaphore::new(0, MAX_LANES as u32),
            stop: AtomicBool::new(false),
            next: AtomicUsize::new(0),
            raster_us: [const { AtomicU32::new(0) }; MAX_LANES],
            stall_us: [const { AtomicU32::new(0) }; MAX_LANES],
            work: UnsafeCell::new(work),
        });
        let mut lanes = Self { shared, threads: Vec::with_capacity(MAX_LANES) };
        for (id, core) in config.lane_cores.into_iter().enumerate() {
            let shared = lanes.shared.clone();
            let builder = thread::Builder::new()
                .name("ui_lane")
                .stack_size(LANE_STACK)
                .priority(config.priority)
                .core(Some(core))
                .stack_caps(config.lane_stack_caps);
            let lane = Lane { id, copies: Copies::new(), turn: 0, raster: 0, stall: 0, clips: ClipStore::new_in(Caps::INTERNAL) };
            lanes.threads.push(builder.spawn(move || lane.run(&shared))?);
        }
        Ok(lanes)
    }

    /// To fill in before `run`.
    pub(crate) fn work(&mut self) -> &mut Work {
        // No lane is at work: `run` borrows this until none is.
        unsafe { &mut *self.shared.work.get() }
    }

    /// Draws the work on `count` lanes, and returns how long they drew and
    /// waited for copies, added up.
    ///
    /// # Safety
    /// The list of the work and what it draws stay valid until the future is
    /// done or dropped, and it is not leaked.
    pub(crate) async unsafe fn run(&mut self, count: usize) -> (u32, u32) {
        let shared = &*self.shared;
        shared.next.store(0, Ordering::Relaxed);
        let mut running = Running { done: &shared.done, left: count };
        // A lane on this thread's core preempts it, so that lane starts last.
        for start in shared.start[..count].iter().rev() {
            start.give();
        }
        while running.left > 0 {
            shared.done.take_async().await;
            running.left -= 1;
        }
        let sum = |times: &[AtomicU32]| times[..count].iter().map(|t| t.load(Ordering::Relaxed)).sum();
        (sum(&shared.raster_us), sum(&shared.stall_us))
    }
}

impl Drop for Lanes {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        for start in &self.shared.start {
            start.give();
        }
        self.threads.drain(..).for_each(JoinHandle::join);
    }
}

struct Lane {
    id: usize,
    copies: Copies<STRIPS_PER_LANE>,
    turn: usize,
    raster: u32,
    stall: u32,
    clips: ClipStore<Caps>,
}

impl Lane {
    fn run(mut self, shared: &Shared) {
        loop {
            shared.start[self.id].take();
            if shared.stop.load(Ordering::Acquire) {
                return;
            }
            let work = unsafe { &*shared.work.get() };
            (self.raster, self.stall) = (0, 0);
            match work.format {
                ImageFormat::Bgr888 => self.draw::<Bgr888>(shared, work),
                _ => self.draw::<Rgb565>(shared, work),
            }
            while !self.copies.is_empty() {
                self.finish_one(shared, work);
            }
            shared.raster_us[self.id].store(self.raster, Ordering::Relaxed);
            shared.stall_us[self.id].store(self.stall, Ordering::Relaxed);
            shared.done.give();
        }
    }

    fn finish_one(&mut self, shared: &Shared, work: &Work) {
        let from = Instant::now();
        let id = self.id;
        let stalled = || {
            let next = shared.next.load(Ordering::Relaxed);
            devkit::error!("ui: lane {id}: copy stalled at strip {next}/{}, {:?}", work.strips.len(), work.rotation);
        };
        if let Err(err) = self.copies.finish_one(stalled) {
            devkit::error!("ui: lane {id}: copy: {err:?}");
        }
        self.stall += from.elapsed().as_micros() as u32;
    }

    fn draw<P: Pixel>(&mut self, shared: &Shared, work: &Work) {
        let Some(view) = &work.view else { return };
        let list = unsafe { &*work.list };
        loop {
            let index = shared.next.fetch_add(1, Ordering::Relaxed);
            let Some(strip) = work.strips.get(index) else { return };
            if self.copies.is_full() {
                self.finish_one(shared, work);
            }
            let from = Instant::now();
            let buffer = work.buffers[self.id][self.turn];
            self.turn = (self.turn + 1) % STRIPS_PER_LANE;
            let surface = unsafe { Surface::new(buffer, strip.w as usize * P::BYTES, *strip) };
            draw::<P, _, _, _>(list, &work.prepared, &mut self.clips, &surface);
            self.raster += from.elapsed().as_micros() as u32;
            if let Err(err) = self.copy(work, view, buffer, *strip) {
                devkit::error!("ui: lane {}: strip {strip:?}: {err:?}", self.id);
            }
        }
    }

    fn copy(&mut self, work: &Work, view: &View, buffer: *const u8, strip: Rect) -> Result<()> {
        let target = unsafe { view_target(view) }.and_then(|t| t.rotated(work.rotation).crop(strip)).ok_or(Error::InvalidArgument)?;
        let image = unsafe { packed_image(buffer, work.format, Size::new(strip.w as u16, strip.h as u16)) };
        unsafe { self.copies.start(&Transform::new(image, Placement::at(strip.x, strip.y)), target) }
    }
}
