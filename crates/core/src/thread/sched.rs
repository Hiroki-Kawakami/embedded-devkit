/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Which thread runs on which core. Knows nothing of the hardware: what is to
 * be done with it is left in `requests`. Everything here takes place inside
 * the critical section.
 */

use core::alloc::Layout;
use core::ptr;

#[cfg(feature = "sched-stats")]
use super::counters::{CoreCounters, ThreadCounters};
use super::{Inheritance, ThreadId};
use crate::code;

pub const PRIORITIES: u32 = 32;
pub const NEVER: u64 = u64::MAX;
/// For how long a thread keeps others of its priority waiting, in microseconds.
pub const SLICE: u32 = 10_000;

/// No thread; as what runs on a core, its idle loop.
pub const NO_SLOT: u8 = u8::MAX;
pub const ANY_CORE: u8 = u8::MAX;
const MIN_CAPACITY: usize = 8;
const MAX_CAPACITY: usize = NO_SLOT as usize;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Ready,
    /// On a core, until that core has switched to another.
    Running,
    Waiting,
}

/// What the running thread wants of the next switch.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Wish {
    None,
    Yield,
    Wait,
    Exit,
}

pub struct Node {
    slot: u8,
    /// That of `inheritance`, at the last `set_priority`.
    pub priority: u8,
    pub inheritance: Inheritance,
    /// The only core it may run on, or `ANY_CORE`.
    affinity: u8,
    /// Where it runs, or last ran.
    core: u8,
    state: State,
    wish: Wish,
    next: u8,
    prev: u8,
    notified: u8,
    wanted: u8,
    /// The deadlines it is among, and where. `NO_SLOT` if it is not.
    deadline_core: u8,
    deadline_index: u8,
    /// What is left, unless the slice is running out (see `Core`).
    slice: u32,
    /// Lower for what was queued earlier, save for wrapping around.
    order: u32,
    deadline: u64,
    #[cfg(feature = "sched-stats")]
    counters: ThreadCounters,
}

impl Node {
    pub const fn new(priority: u8, affinity: u8) -> Self {
        Self {
            slot: NO_SLOT,
            priority,
            inheritance: Inheritance::new(priority),
            affinity,
            core: 0,
            state: State::Waiting,
            wish: Wish::None,
            next: NO_SLOT,
            prev: NO_SLOT,
            notified: 0,
            wanted: 0,
            deadline_core: 0,
            deadline_index: NO_SLOT,
            slice: SLICE,
            order: 0,
            deadline: NEVER,
            #[cfg(feature = "sched-stats")]
            counters: ThreadCounters::new(),
        }
    }

    pub fn affinity(&self) -> u8 {
        self.affinity
    }

    fn level(&self) -> u8 {
        self.priority + 1
    }

    fn may_run_on(&self, core: usize) -> bool {
        self.affinity == ANY_CORE || self.affinity as usize == core
    }
}

struct Core {
    started: bool,
    /// A switch was requested, and has not taken place.
    pending: bool,
    running: u8,
    deadlines: u8,
    /// One more than the priority of what runs, or if higher, of what the
    /// pending switch is for. 0 is the idle loop.
    level: u8,
    /// `NEVER` while no other thread of the same priority could run here.
    slice_end: u64,
    #[cfg(feature = "sched-stats")]
    counters: CoreCounters,
}

/// Bit masks of cores.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Requests {
    /// To call `switch` on.
    pub switch: u32,
    /// Whose alarm is later than `next_event`.
    pub alarm: u32,
}

pub struct Switch {
    /// What runs now, `NO_SLOT` for the idle loop.
    pub running: u8,
    /// The thread that ended, or null.
    pub ended: *mut Node,
}

/// `GROUPS` is 1 for one core, and else one more than `CORES`.
///
/// The tables, of `capacity` entries, are one block of memory.
pub struct Sched<const CORES: usize, const GROUPS: usize> {
    /// Of a free slot, the next free one instead.
    nodes: *mut *mut Node,
    generations: *mut u16,
    /// For each core a binary heap of slots.
    deadlines: *mut u8,
    capacity: usize,
    free: u8,
    order: u32,
    /// Which queues of each group have threads in them. The groups are the
    /// threads that may run only on each core, then those that may on any.
    ready: [u32; GROUPS],
    /// The last thread of each queue, whose `next` is the first.
    tails: [[u8; PRIORITIES as usize]; GROUPS],
    cores: [Core; CORES],
    pub requests: Requests,
}

unsafe impl<const CORES: usize, const GROUPS: usize> Send for Sched<CORES, GROUPS> {}

impl<const CORES: usize, const GROUPS: usize> Sched<CORES, GROUPS> {
    pub const fn new() -> Self {
        assert!(GROUPS == if CORES == 1 { 1 } else { CORES + 1 });
        Self {
            nodes: ptr::null_mut(),
            generations: ptr::null_mut(),
            deadlines: ptr::null_mut(),
            capacity: 0,
            free: NO_SLOT,
            order: 0,
            ready: [0; GROUPS],
            tails: [[NO_SLOT; PRIORITIES as usize]; GROUPS],
            cores: [const {
                Core {
                    started: false,
                    pending: false,
                    running: NO_SLOT,
                    deadlines: 0,
                    level: 0,
                    slice_end: NEVER,
                    #[cfg(feature = "sched-stats")]
                    counters: CoreCounters::new(),
                }
            }; CORES],
            requests: Requests { switch: 0, alarm: 0 },
        }
    }

    // The reference must be gone before the next one to the same node.
    fn node<'a>(&self, slot: u8) -> &'a mut Node {
        unsafe { &mut **self.nodes.add(slot as usize) }
    }

    pub fn pointer(&self, slot: u8) -> *mut Node {
        unsafe { *self.nodes.add(slot as usize) }
    }

    /// The thread, unless it has ended.
    pub fn find<'a>(&self, id: ThreadId) -> Option<&'a mut Node> {
        let slot = id.slot() as usize;
        if slot >= self.capacity || ThreadId::new(id.slot(), self.generation(slot)) != id {
            return None;
        }
        Some(self.node(id.slot()))
    }

    fn generation(&self, slot: usize) -> u32 {
        unsafe { *self.generations.add(slot) as u32 }
    }

    fn running<'a>(&self, core: usize) -> Option<&'a mut Node> {
        let slot = self.cores[core].running;
        (slot != NO_SLOT).then(|| self.node(slot))
    }
}

impl<const CORES: usize, const GROUPS: usize> Sched<CORES, GROUPS> {
    pub fn tables_layout(capacity: usize) -> Layout {
        let size = capacity * (size_of::<*mut Node>() + size_of::<u16>() + CORES);
        Layout::from_size_align(size, align_of::<*mut Node>()).unwrap()
    }

    pub fn is_full(&self) -> bool {
        self.free == NO_SLOT
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn larger(capacity: usize) -> Option<usize> {
        (capacity < MAX_CAPACITY).then(|| (capacity * 2).clamp(MIN_CAPACITY, MAX_CAPACITY))
    }

    /// Moves the tables to `block`, if that is larger. Returns the block that
    /// is not used any more, null if there was none, and its capacity.
    ///
    /// # Safety
    /// `block` must be valid for `tables_layout(capacity)`.
    pub unsafe fn grow(&mut self, block: *mut u8, capacity: usize) -> (*mut u8, usize) {
        let old = (self.nodes.cast::<u8>(), self.capacity);
        if capacity <= old.1 {
            return (block, capacity);
        }
        unsafe {
            let nodes = block.cast::<*mut Node>();
            let generations = nodes.add(capacity).cast::<u16>();
            let deadlines = generations.add(capacity).cast::<u8>();
            if old.1 > 0 {
                nodes.copy_from_nonoverlapping(self.nodes, old.1);
                generations.copy_from_nonoverlapping(self.generations, old.1);
                for core in 0..CORES {
                    let from = self.deadlines.add(core * old.1);
                    let len = self.cores[core].deadlines as usize;
                    deadlines.add(core * capacity).copy_from_nonoverlapping(from, len);
                }
            }
            (self.nodes, self.generations, self.deadlines) = (nodes, generations, deadlines);
            self.capacity = capacity;
            for slot in (old.1..capacity).rev() {
                generations.add(slot).write(0);
                self.release(slot as u8);
            }
        }
        old
    }

    unsafe fn release(&mut self, slot: u8) {
        unsafe { *self.nodes.add(slot as usize) = ptr::without_provenance_mut(self.free as usize) };
        self.free = slot;
    }

    /// Gives the thread a number, unless the tables are full. It is not run
    /// before `add` or `start`.
    ///
    /// # Safety
    /// The node must be valid, and only accessed here, until `switch` returns
    /// it.
    pub unsafe fn register(&mut self, node: *mut Node) -> Option<ThreadId> {
        let slot = self.free;
        if slot == NO_SLOT {
            return None;
        }
        unsafe {
            let entry = self.nodes.add(slot as usize);
            self.free = (*entry).addr() as u8;
            *entry = node;
            (*node).slot = slot;
        }
        Some(ThreadId::new(slot, self.generation(slot as usize)))
    }

    /// Lets a registered thread run. `here` is the calling core.
    pub fn add(&mut self, id: ThreadId, here: usize, now: u64) {
        let node = self.node(id.slot());
        node.core = here as u8;
        self.wake(id.slot(), here, now);
    }

    /// Starts scheduling on `core`, where the registered thread `id` runs, or
    /// the idle loop.
    pub fn start(&mut self, core: usize, id: Option<ThreadId>, now: u64) {
        self.cores[core].started = true;
        if let Some(id) = id {
            let node = self.node(id.slot());
            node.state = State::Running;
            node.core = core as u8;
            #[cfg(feature = "sched-stats")]
            node.counters.start(false);
            self.cores[core].running = id.slot();
            self.cores[core].level = node.level();
        }
        #[cfg(feature = "sched-stats")]
        (self.cores[core].counters.since = now);
        self.check(core, now);
    }
}

impl<const CORES: usize, const GROUPS: usize> Sched<CORES, GROUPS> {
    fn group(node: &Node) -> usize {
        match node.affinity {
            _ if CORES == 1 => 0,
            ANY_CORE => CORES,
            core => core as usize,
        }
    }

    #[inline(always)]
    fn push(&mut self, slot: u8, front: bool) {
        let node = self.node(slot);
        let (group, priority) = (Self::group(node), node.priority as usize);
        node.state = State::Ready;
        if !front {
            node.order = self.order;
            self.order = self.order.wrapping_add(1);
        }
        let tail = self.tails[group][priority];
        if tail == NO_SLOT {
            (node.next, node.prev) = (slot, slot);
            self.ready[group] |= 1 << priority;
        } else {
            let head = self.node(tail).next;
            (node.next, node.prev) = (head, tail);
            self.node(tail).next = slot;
            self.node(head).prev = slot;
        }
        if tail == NO_SLOT || !front {
            self.tails[group][priority] = slot;
        }
    }

    #[code(kernel)]
    fn unqueue(&mut self, slot: u8) {
        let node = self.node(slot);
        let (group, priority) = (Self::group(node), node.priority as usize);
        let (next, prev) = (node.next, node.prev);
        if next == slot {
            self.tails[group][priority] = NO_SLOT;
            self.ready[group] &= !(1 << priority);
            return;
        }
        self.node(prev).next = next;
        self.node(next).prev = prev;
        if self.tails[group][priority] == slot {
            self.tails[group][priority] = prev;
        }
    }

    /// The level of the first thread ready to run on `core`, 0 if none is.
    #[inline(always)]
    fn ready_level(&self, core: usize) -> u8 {
        let mut ready = self.ready[if CORES == 1 { 0 } else { core }];
        if CORES > 1 {
            ready |= self.ready[CORES];
        }
        (u32::BITS - ready.leading_zeros()) as u8
    }

    /// The first thread ready to run on `core`.
    fn first(&self, core: usize) -> u8 {
        let Some(priority) = self.ready_level(core).checked_sub(1) else { return NO_SLOT };
        let head = |group: usize| match self.tails[group][priority as usize] {
            NO_SLOT => NO_SLOT,
            tail => self.node(tail).next,
        };
        if CORES == 1 {
            return head(0);
        }
        match (head(core), head(CORES)) {
            (NO_SLOT, slot) | (slot, NO_SLOT) => slot,
            (own, any) => {
                let after = self.node(own).order.wrapping_sub(self.node(any).order) as i32;
                if after < 0 { own } else { any }
            }
        }
    }
}

/// The policy: where a thread that becomes ready goes, and what a core runs.
impl<const CORES: usize, const GROUPS: usize> Sched<CORES, GROUPS> {
    /// Decides whether a thread that was just queued preempts what runs on
    /// some core. Idle cores come first, as their level is the lowest.
    #[code(kernel)]
    fn place(&mut self, slot: u8, here: usize, now: u64) {
        let node = self.node(slot);
        let (level, last) = (node.level(), node.core as usize);
        let may_run = |core: &usize| node.may_run_on(*core);
        let best = (0..CORES)
            .filter(may_run)
            .filter(|&core| self.cores[core].started)
            .min_by_key(|&core| (self.cores[core].level, core != last, core != here));
        match best {
            Some(core) if level > self.cores[core].level => self.preempt(core, level),
            _ => (0..CORES).filter(may_run).for_each(|core| self.check(core, now)),
        }
    }

    /// Preempts what runs on `core` if a thread of a higher priority is ready,
    /// or makes sure that its slice runs out if one of the same is.
    #[inline(always)]
    fn check(&mut self, core: usize, now: u64) {
        let level = self.ready_level(core);
        let this = &mut self.cores[core];
        if !this.started {
            return;
        }
        if level > this.level {
            self.preempt(core, level);
        } else if level == this.level && !this.pending && this.slice_end == NEVER && level > 0 {
            let running = this.running;
            let end = now + self.node(running).slice as u64;
            self.cores[core].slice_end = end;
            self.requests.alarm |= 1 << core;
        }
    }

    fn preempt(&mut self, core: usize, level: u8) {
        let this = &mut self.cores[core];
        this.level = level;
        if !this.pending {
            this.pending = true;
            self.requests.switch |= 1 << core;
        }
    }

    /// Chooses what `core`, which is the calling one, runs from now on. The
    /// registers of what ran until now must have been saved.
    #[code(kernel)]
    pub fn switch(&mut self, core: usize, now: u64) -> Switch {
        let mut ended = ptr::null_mut();
        let mut runnable = NO_SLOT;
        let mut rotate = now >= self.cores[core].slice_end;
        self.cores[core].pending = false;
        self.requests.switch &= !(1 << core);
        #[cfg(feature = "sched-stats")]
        let is_slice_over = rotate;
        #[cfg(feature = "sched-stats")]
        self.count_time(core, now);

        if let Some(node) = self.running(core) {
            runnable = node.slot;
            match core::mem::replace(&mut node.wish, Wish::None) {
                Wish::None => {}
                Wish::Yield => rotate = true,
                Wish::Wait if node.notified & node.wanted != 0 || node.deadline <= now => {}
                Wish::Wait => {
                    node.state = State::Waiting;
                    if node.deadline != NEVER {
                        self.add_deadline(core, node.slot);
                    }
                    runnable = NO_SLOT;
                }
                Wish::Exit => {
                    ended = self.remove(node.slot);
                    runnable = NO_SLOT;
                }
            }
        }

        let level = if runnable == NO_SLOT { 0 } else { self.node(runnable).level() };
        let ready = self.ready_level(core);
        if runnable != NO_SLOT {
            let left = match self.cores[core].slice_end {
                _ if rotate => SLICE,
                NEVER => self.node(runnable).slice,
                end => (end - now) as u32,
            };
            self.node(runnable).slice = left;
        }
        self.cores[core].slice_end = NEVER;
        if ready > level || ready == level && rotate && level > 0 {
            let next = self.first(core);
            self.unqueue(next);
            if runnable != NO_SLOT {
                #[cfg(feature = "sched-stats")]
                if is_slice_over || !rotate {
                    let counters = &mut self.node(runnable).counters;
                    *if ready > level { &mut counters.preemptions } else { &mut counters.slices } += 1;
                }
                self.push(runnable, !rotate);
            }
            let node = self.node(next);
            #[cfg(feature = "sched-stats")]
            node.counters.start(node.core as usize != core);
            node.state = State::Running;
            node.core = core as u8;
            runnable = next;
        }
        #[cfg(feature = "sched-stats")]
        (self.cores[core].counters.switches += (self.cores[core].running != runnable) as u32);
        self.cores[core].running = runnable;
        self.cores[core].level = if runnable == NO_SLOT { 0 } else { self.node(runnable).level() };

        // Another core may have to take what this one ran, or what it left
        // for this one, which may have found something better.
        (0..CORES).for_each(|core| self.check(core, now));
        self.requests.alarm &= !(1 << core);
        Switch { running: runnable, ended }
    }

    #[code(kernel)]
    fn wake(&mut self, slot: u8, here: usize, now: u64) {
        self.remove_deadline(slot);
        self.node(slot).slice = SLICE;
        self.push(slot, false);
        self.place(slot, here, now);
    }

    unsafe fn forget(&mut self, slot: u8) {
        unsafe {
            let generation = self.generations.add(slot as usize);
            *generation = (*generation).wrapping_add(1);
            self.release(slot);
        }
    }

    fn remove(&mut self, slot: u8) -> *mut Node {
        let node = self.pointer(slot);
        unsafe { self.forget(slot) };
        node
    }
}

/// What threads and interrupts do. `here` is the calling core.
impl<const CORES: usize, const GROUPS: usize> Sched<CORES, GROUPS> {
    fn wish(&mut self, here: usize, wish: Wish) {
        let Some(node) = self.running(here) else { panic!("the idle loop cannot wait") };
        node.wish = wish;
        self.cores[here].pending = true;
        self.requests.switch |= 1 << here;
    }

    pub fn yield_now(&mut self, here: usize) {
        self.wish(here, Wish::Yield);
    }

    pub fn exit(&mut self, here: usize) {
        self.wish(here, Wish::Exit);
    }

    /// Takes the `wanted` bits that the running thread was notified of. If
    /// there are none, and it is before `deadline`, makes the thread wait for
    /// either once it is switched from, and returns `None`.
    #[inline(always)]
    pub fn wait(&mut self, here: usize, wanted: u8, deadline: u64, now: u64) -> Option<u8> {
        if let Some(node) = self.running(here) {
            let taken = node.notified & wanted;
            node.notified &= !taken;
            if taken != 0 || deadline <= now {
                // It may not have been switched from since the last call.
                node.wish = Wish::None;
                return Some(taken);
            }
            (node.wanted, node.deadline) = (wanted, deadline);
        }
        self.wish(here, Wish::Wait);
        None
    }

    pub fn notify(&mut self, id: ThreadId, bits: u8, here: usize, now: u64) {
        let Some(node) = self.find(id) else { return };
        node.notified |= bits;
        if node.state == State::Waiting && node.notified & node.wanted != 0 {
            self.wake(id.slot(), here, now);
        }
    }

    #[code(kernel)]
    pub fn set_priority(&mut self, id: ThreadId, priority: u8, here: usize, now: u64) {
        let Some(node) = self.find(id) else { return };
        if node.priority == priority {
            return;
        }
        match node.state {
            State::Ready => {
                self.unqueue(id.slot());
                self.node(id.slot()).priority = priority;
                self.push(id.slot(), false);
                self.place(id.slot(), here, now);
            }
            State::Running => {
                node.priority = priority;
                let (level, core) = (node.level(), node.core as usize);
                let this = &mut self.cores[core];
                // A pending switch may be for a thread of a higher one.
                this.level = if this.pending { this.level.max(level) } else { level };
                self.check(core, now);
            }
            State::Waiting => node.priority = priority,
        }
    }

    /// For the alarm of the calling core, until it returns false. Wakes one
    /// thread at a time, to keep the critical section short.
    pub fn expire(&mut self, here: usize, now: u64) -> bool {
        if now >= self.cores[here].slice_end {
            self.cores[here].pending = true;
            self.requests.switch |= 1 << here;
        }
        if self.cores[here].deadlines == 0 {
            return false;
        }
        let slot = unsafe { *self.deadlines.add(here * self.capacity) };
        if self.node(slot).deadline > now {
            return false;
        }
        self.wake(slot, here, now);
        true
    }

    /// When `core` has to call `expire`.
    #[inline(always)]
    pub fn next_event(&self, core: usize) -> u64 {
        // The pending switch looks at the slice.
        let slice_end = if self.cores[core].pending { NEVER } else { self.cores[core].slice_end };
        if self.cores[core].deadlines == 0 {
            return slice_end;
        }
        let first = unsafe { *self.deadlines.add(core * self.capacity) };
        slice_end.min(self.node(first).deadline)
    }

    pub fn is_pending(&self, core: usize) -> bool {
        self.cores[core].pending
    }
}

#[cfg(feature = "sched-stats")]
impl<const CORES: usize, const GROUPS: usize> Sched<CORES, GROUPS> {
    /// Adds the time since the last call to what runs on `core`.
    fn count_time(&mut self, core: usize, now: u64) {
        let counters = &mut self.cores[core].counters;
        let time = now - core::mem::replace(&mut counters.since, now);
        match self.running(core) {
            Some(node) => node.counters.run_time += time,
            None => self.cores[core].counters.idle_time += time,
        }
    }

    pub fn count_interrupt(&mut self, here: usize) {
        self.cores[here].counters.interrupts_sent += 1;
    }

    pub fn core_counters(&mut self, core: usize, now: u64) -> CoreCounters {
        if self.cores[core].started {
            self.count_time(core, now);
        }
        self.cores[core].counters
    }

    /// `None` if no thread has the number.
    pub fn thread_counters(&mut self, slot: u8, now: u64) -> Option<(*mut Node, ThreadCounters)> {
        let node = self.pointer(slot);
        // The entry of a free slot is the next free one.
        if node.addr() <= NO_SLOT as usize {
            return None;
        }
        if let Some(core) = (0..CORES).find(|&core| self.cores[core].running == slot) {
            self.count_time(core, now);
        }
        Some((node, self.node(slot).counters))
    }
}

/// The deadlines of waiting threads, on the core where they began to wait.
impl<const CORES: usize, const GROUPS: usize> Sched<CORES, GROUPS> {
    fn deadline_at(&self, core: usize, index: usize) -> (u8, u64) {
        let slot = unsafe { *self.deadlines.add(core * self.capacity + index) };
        (slot, self.node(slot).deadline)
    }

    fn set_deadline(&mut self, core: usize, index: usize, slot: u8) {
        unsafe { *self.deadlines.add(core * self.capacity + index) = slot };
        self.node(slot).deadline_index = index as u8;
    }

    #[code(kernel)]
    fn add_deadline(&mut self, core: usize, slot: u8) {
        let index = self.cores[core].deadlines as usize;
        self.cores[core].deadlines += 1;
        self.node(slot).deadline_core = core as u8;
        self.move_deadline(core, index, slot);
    }

    #[inline(always)]
    fn remove_deadline(&mut self, slot: u8) {
        let node = self.node(slot);
        let (core, index) = (node.deadline_core as usize, node.deadline_index);
        if index == NO_SLOT {
            return;
        }
        node.deadline_index = NO_SLOT;
        self.cores[core].deadlines -= 1;
        let last = self.cores[core].deadlines as usize;
        if index as usize != last {
            let (moved, _) = self.deadline_at(core, last);
            self.move_deadline(core, index as usize, moved);
        }
    }

    /// Puts `slot` at `index`, which is vacant, or where it has to go from
    /// there.
    #[code(kernel)]
    fn move_deadline(&mut self, core: usize, mut index: usize, slot: u8) {
        let len = self.cores[core].deadlines as usize;
        let deadline = self.node(slot).deadline;
        while index > 0 {
            let (parent, other) = self.deadline_at(core, (index - 1) / 2);
            if other <= deadline {
                break;
            }
            self.set_deadline(core, index, parent);
            index = (index - 1) / 2;
        }
        loop {
            let mut child = 2 * index + 1;
            if child >= len {
                break;
            }
            if child + 1 < len && self.deadline_at(core, child + 1).1 < self.deadline_at(core, child).1 {
                child += 1;
            }
            let (moved, other) = self.deadline_at(core, child);
            if other >= deadline {
                break;
            }
            self.set_deadline(core, index, moved);
            index = child;
        }
        self.set_deadline(core, index, slot);
    }
}

#[cfg(test)]
mod tests;
