/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Runs what `Sched` decides on the hardware.
 */

use alloc::sync::Arc;
use core::alloc::{Allocator, Layout};
use core::cell::{Cell, UnsafeCell};
use core::fmt::{self, Arguments};
use core::mem::ManuallyDrop;
use core::ops::Range;
use core::ptr::{self, NonNull};
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicUsize, Ordering};

#[cfg(devkit_sched_stats)]
use super::counters::{CoreCounters, ThreadCounters};
use super::sched::{self, ANY_CORE, NO_SLOT, Node, Requests, Switch};
use super::{DEFAULT_PRIORITY, Inheritance, Name, SpawnError, ThreadId};
use crate::code;
use crate::heap::{self, Caps};
use crate::platform::{self, STACK_ALIGN, STACK_GUARD};
use crate::sync::{Spinlock, critical};

pub const CORES: usize = if cfg!(devkit_cores = "1") { 1 } else { 2 };
const GROUPS: usize = if CORES == 1 { 1 } else { CORES + 1 };

type Sched = sched::Sched<CORES, GROUPS>;

static SCHED: Spinlock<Sched> = Spinlock::new(Sched::new());

static RUNNING: [AtomicU32; CORES] = [const { AtomicU32::new(ThreadId::NONE.bits()) }; CORES];
static IDLE: [AtomicPtr<Tcb>; CORES] = [const { AtomicPtr::new(ptr::null_mut()) }; CORES];
static INTERRUPT_STACKS: [AtomicUsize; CORES] = [const { AtomicUsize::new(0) }; CORES];
static INTERRUPT_STACK_ENDS: [AtomicUsize; CORES] = [const { AtomicUsize::new(0) }; CORES];

/// What stacks are filled with, to tell how much was used. If it is gone right
/// after the guard, the stack has overflowed.
const FILL: u32 = 0xa5a5_a5a5;
/// What the idle loop's own calls use: without the guard, and without what the
/// platform saves on it when switching away.
const IDLE_STACK: usize = 96;
/// How close to its limit a stack pointer makes an overflow likely.
const NEAR_LIMIT: usize = 128;

#[derive(Clone, Copy)]
struct Stack {
    /// The stack starts at the next multiple of `STACK_GUARD`. The heap is not
    /// asked to align it, as it could not reuse freed stacks then.
    block: usize,
    end: usize,
    /// `None` if it is not from the heap.
    caps: Option<Caps>,
}

impl Stack {
    fn layout(size: usize) -> Option<Layout> {
        Layout::from_size_align(size, STACK_ALIGN).ok()
    }

    fn new(size: usize, caps: Caps) -> Option<Self> {
        let block = caps.allocate(Self::layout(size)?).ok()?.cast::<u8>();
        let usable = unsafe { heap::usable_size(block) };
        let block = block.as_ptr().expose_provenance();
        let stack = Self { block, end: (block + usable) & !(STACK_ALIGN - 1), caps: Some(caps) };
        unsafe { stack.fill(stack.end) };
        Some(stack)
    }

    unsafe fn free(&self) {
        if let (Some(caps), Some(layout)) = (self.caps, Self::layout(self.end - self.block)) {
            unsafe { caps.deallocate(NonNull::new_unchecked(ptr::with_exposed_provenance_mut(self.block)), layout) };
        }
    }

    fn start(&self) -> usize {
        self.block.next_multiple_of(STACK_GUARD)
    }

    // Volatile, as the compiler does not know that this is a stack.
    unsafe fn fill(&self, end: usize) {
        for address in (self.start()..end).step_by(size_of::<u32>()) {
            unsafe { ptr::with_exposed_provenance_mut::<u32>(address).write_volatile(FILL) };
        }
    }

    fn unused(&self) -> usize {
        let words = (self.start() + STACK_GUARD..self.end).step_by(size_of::<u32>());
        words.take_while(|&address| is_filled(address)).count() * size_of::<u32>()
    }

    fn has_overflowed(&self, sp: usize) -> bool {
        let limit = self.start() + STACK_GUARD;
        sp < limit || !is_filled(limit)
    }
}

fn is_filled(address: usize) -> bool {
    unsafe { ptr::with_exposed_provenance::<u32>(address).read_volatile() == FILL }
}

/// A thread, or the idle loop of a core. Kept by the scheduler until the
/// thread ends, and by each `Thread`.
#[repr(C)]
pub struct Tcb {
    /// First, as the scheduler points to it.
    node: UnsafeCell<Node>,
    /// `NONE` for an idle loop.
    id: Cell<ThreadId>,
    /// While it does not run.
    sp: Cell<usize>,
    executor: Cell<*const ()>,
    stack: Stack,
    pub(super) name: Name,
}

// `id` is set before the thread starts, `node` and `sp` belong to the
// scheduler, and `executor` to the thread.
unsafe impl Send for Tcb {}
unsafe impl Sync for Tcb {}

pub(super) type TcbRef = Arc<Tcb, Caps>;

impl Tcb {
    fn new(name: Name, node: Node, stack: Stack) -> Result<TcbRef, SpawnError> {
        let tcb = Self {
            node: UnsafeCell::new(node),
            id: Cell::new(ThreadId::NONE),
            sp: Cell::new(stack.end),
            executor: Cell::new(ptr::null()),
            stack,
            name,
        };
        Arc::try_new_in(tcb, Caps::INTERNAL).map_err(|_| {
            unsafe { stack.free() };
            SpawnError::NoMemory
        })
    }

    fn into_raw(this: TcbRef) -> *mut Self {
        Arc::into_raw_with_allocator(this).0.cast_mut()
    }

    unsafe fn from_raw(this: *const Self) -> TcbRef {
        unsafe { Arc::from_raw_in(this, Caps::INTERNAL) }
    }

    pub(super) fn id(&self) -> ThreadId {
        self.id.get()
    }

    pub(super) fn base_priority(&self) -> u8 {
        critical(|| unsafe { (*self.node.get()).inheritance.base })
    }

    pub(super) fn set_base_priority(&self, priority: u8) {
        critical(|| unsafe {
            (*self.node.get()).inheritance.base = priority;
            crate::sync::priority_changed(self.id());
        });
    }

    pub(super) fn affinity(&self) -> Option<u32> {
        let affinity = critical(|| unsafe { (*self.node.get()).affinity() });
        (affinity != ANY_CORE).then_some(affinity as u32)
    }

    pub(super) fn unused_stack(&self) -> usize {
        if with(|sched, _, _| sched.find(self.id()).is_some()) { self.stack.unused() } else { 0 }
    }
}

/// Runs `f` with the calling core and the time, and then follows the requests.
#[inline(always)]
fn with<R>(f: impl FnOnce(&mut Sched, usize, u64) -> R) -> R {
    SCHED.with(|sched| {
        let here = platform::core();
        let out = f(sched, here, platform::now());
        let Requests { switch, alarm } = core::mem::take(&mut sched.requests);
        if switch & 1 << here != 0 {
            platform::request_switch();
        }
        if alarm & 1 << here != 0 {
            platform::set_alarm(sched.next_event(here));
        }
        for core in (0..CORES).filter(|&core| core != here && (switch | alarm) & 1 << core != 0) {
            #[cfg(devkit_sched_stats)]
            sched.count_interrupt(here);
            platform::interrupt_core(core);
        }
        out
    })
}

#[cfg(devkit_sched_stats)]
pub(super) fn core_counters(core: usize) -> CoreCounters {
    with(|sched, _, now| sched.core_counters(core, now))
}

#[cfg(devkit_sched_stats)]
pub(super) fn thread_counters(slot: u8) -> Option<(Name, u8, ThreadCounters)> {
    with(|sched, _, now| {
        if slot as usize >= sched.capacity() {
            return None;
        }
        let (node, counters) = sched.thread_counters(slot, now)?;
        let tcb = unsafe { &*node.cast::<Tcb>() };
        Some((tcb.name, unsafe { (*node).inheritance.base }, counters))
    })
}

/// `None` until the kernel runs.
fn current<'a>() -> Option<&'a Tcb> {
    unsafe { platform::current().cast::<Tcb>().as_ref() }
}

pub(super) fn current_ref() -> TcbRef {
    let tcb = current().expect("the kernel is not running");
    let tcb = ManuallyDrop::new(unsafe { Tcb::from_raw(tcb) });
    Arc::clone(&tcb)
}

#[code(kernel)]
pub(crate) fn current_id() -> ThreadId {
    current().map_or(ThreadId::MAIN, Tcb::id)
}

/// With what it inherits.
#[code(kernel)]
pub(crate) fn current_priority() -> u8 {
    current().map_or(DEFAULT_PRIORITY, |tcb| critical(|| unsafe { (*tcb.node.get()).priority }))
}

/// Inside the critical section. `None` if the thread has ended.
#[code(kernel)]
pub(crate) fn with_inheritance<R>(id: ThreadId, f: impl FnOnce(&mut Inheritance) -> R) -> Option<R> {
    with(|sched, _, _| sched.find(id).map(|node| f(&mut node.inheritance)))
}

/// Inside the critical section. Makes the priority of the thread what it
/// inherits, and returns what it is blocked with if that is another than
/// before.
#[code(kernel)]
pub(crate) fn update_priority(id: ThreadId) -> Option<NonNull<()>> {
    with(|sched, here, now| {
        let node = sched.find(id)?;
        let (priority, blocked) = (node.inheritance.priority(), node.inheritance.blocked);
        if priority == node.priority {
            return None;
        }
        sched.set_priority(id, priority, here, now);
        NonNull::new(blocked)
    })
}

pub(crate) fn is_idle() -> bool {
    current().is_some_and(|tcb| tcb.id() == ThreadId::NONE)
}

pub(crate) fn runs_elsewhere(id: ThreadId) -> bool {
    CORES > 1 && id != ThreadId::NONE && RUNNING.iter().any(|r| r.load(Ordering::Relaxed) == id.bits())
}

/// Waits until the calling thread is notified of some of `bits`, which it
/// returns, or until `deadline`. What it was notified of before counts, too.
#[code(kernel)]
pub(crate) fn wait(bits: u8, deadline: u64) -> u8 {
    assert!(platform::can_wait(), "waited in an interrupt handler or with interrupts off");
    loop {
        // The switch takes place at the end of `with`, or shortly after.
        if let Some(taken) = with(|sched, here, now| sched.wait(here, bits, deadline, now)) {
            return taken;
        }
    }
}

/// Takes those of `bits` that the calling thread was notified of.
#[code(kernel)]
pub(crate) fn take_notified(bits: u8) -> u8 {
    with(|sched, here, now| sched.wait(here, bits, 0, now)).unwrap_or(0)
}

/// From any context.
#[code(kernel)]
pub(crate) fn notify(id: ThreadId, bits: u8) {
    with(|sched, here, now| sched.notify(id, bits, here, now));
}

/// The executor that the calling thread polls for, null at first.
pub(crate) fn executor() -> *const () {
    current().map_or(ptr::null(), |tcb| tcb.executor.get())
}

pub(crate) fn set_executor(executor: *const ()) {
    current().expect("the kernel is not running").executor.set(executor);
}

#[code(kernel)]
pub(super) fn yield_now() {
    assert!(platform::can_wait(), "yielded in an interrupt handler or with interrupts off");
    with(|sched, here, _| sched.yield_now(here));
}

/// Nothing that has to be dropped may be left on the stack.
#[code(kernel)]
pub(super) fn exit() -> ! {
    with(|sched, here, _| sched.exit(here));
    loop {
        core::hint::spin_loop();
    }
}

fn make_room() -> Result<(), SpawnError> {
    loop {
        let (is_full, capacity) = with(|sched, _, _| (sched.is_full(), sched.capacity()));
        if !is_full {
            return Ok(());
        }
        let larger = Sched::larger(capacity).ok_or(SpawnError::TooManyThreads)?;
        let block = Caps::INTERNAL.allocate(Sched::tables_layout(larger)).map_err(|_| SpawnError::NoMemory)?;
        let (unused, capacity) = with(|sched, _, _| unsafe { sched.grow(block.cast().as_ptr(), larger) });
        if let Some(unused) = NonNull::new(unused) {
            unsafe { Caps::INTERNAL.deallocate(unused, Sched::tables_layout(capacity)) };
        }
    }
}

pub(super) struct NewThread {
    pub name: Name,
    pub stack_size: usize,
    pub stack_caps: Caps,
    pub priority: u8,
    pub affinity: u8,
    pub entry: extern "C" fn(*mut ()) -> !,
    pub arg: *mut (),
}

/// # Safety
/// `entry` must be safe to call with `arg`.
pub(super) unsafe fn spawn(new: NewThread) -> Result<TcbRef, SpawnError> {
    let stack = Stack::new(new.stack_size, new.stack_caps).ok_or(SpawnError::NoMemory)?;
    let tcb = Tcb::new(new.name, Node::new(new.priority, new.affinity), stack)?;
    tcb.sp.set(unsafe { platform::init_context(stack.end, new.entry, new.arg) });
    let node = Tcb::into_raw(tcb.clone()).cast::<Node>();
    loop {
        let room = make_room();
        let added = room.is_ok()
            && with(|sched, here, now| {
                let Some(id) = (unsafe { sched.register(node) }) else { return false };
                tcb.id.set(id);
                sched.add(id, here, now);
                true
            });
        if added {
            return Ok(tcb);
        }
        if let Err(e) = room {
            unsafe {
                drop(Tcb::from_raw(node.cast()));
                stack.free();
            }
            return Err(e);
        }
    }
}

extern "C" fn idle(_: *mut ()) -> ! {
    loop {
        platform::idle();
    }
}

fn make_idle(core: usize) -> Result<(), SpawnError> {
    // Aligning the start to the guard can take up to all but one of its bytes.
    let size = IDLE_STACK + platform::switch_frame() + STACK_GUARD + (STACK_GUARD - 1);
    let stack = Stack::new(size, Caps::INTERNAL).ok_or(SpawnError::NoMemory)?;
    let tcb = Tcb::new(Name::new("idle"), Node::new(0, core as u8), stack)?;
    tcb.sp.set(unsafe { platform::init_context(stack.end, idle, ptr::null_mut()) });
    IDLE[core].store(Tcb::into_raw(tcb), Ordering::Relaxed);
    Ok(())
}

extern "C" fn core_main() -> ! {
    let idle_loop = with(|sched, here, now| {
        let idle_loop = IDLE[here].load(Ordering::Relaxed);
        unsafe {
            platform::set_current(idle_loop.cast());
            platform::guard_stack((*idle_loop).stack.start());
        }
        sched.start(here, None, now);
        STARTED.fetch_or(1 << here, Ordering::Release);
        idle_loop
    });
    unsafe { platform::leave_interrupt_stack((*idle_loop).stack.end, idle) }
}

/// Starts the kernel on all cores, with the caller as its first thread. The
/// platform must be ready. Called once, on the first core.
pub fn start() {
    let stack = platform::main_stack();
    let stack = Stack { block: stack.start, end: stack.end, caps: None };
    let main = Tcb::new(Name::new("main"), Node::new(DEFAULT_PRIORITY, ANY_CORE), stack);
    let main = Tcb::into_raw(main.unwrap());
    make_idle(0).unwrap();
    make_room().unwrap();

    let interrupt_stack = critical(|| unsafe {
        // Leaves alone what is in use, also by `fill`.
        let here = (&raw const stack).addr();
        stack.fill((here - 1024).max(stack.start()) & !3);
        let interrupt_stack = platform::start_kernel();
        INTERRUPT_STACKS[0].store(interrupt_stack.start, Ordering::Relaxed);
        INTERRUPT_STACK_ENDS[0].store(interrupt_stack.end, Ordering::Relaxed);
        platform::guard_stack(stack.start());
        with(|sched, here, now| {
            let id = sched.register(main.cast()).unwrap();
            debug_assert!(id == ThreadId::MAIN);
            (*main).id.set(id);
            platform::set_current(main.cast());
            RUNNING[here].store(id.bits(), Ordering::Relaxed);
            sched.start(here, Some(id), now);
            STARTED.fetch_or(1 << here, Ordering::Relaxed);
        });
        interrupt_stack
    });

    // Nothing moves the caller off the first core yet.
    for (core, start) in INTERRUPT_STACKS.iter().enumerate().skip(1) {
        make_idle(core).unwrap();
        let stack = Stack::new(interrupt_stack.len(), Caps::INTERNAL).unwrap();
        start.store(stack.start(), Ordering::Relaxed);
        INTERRUPT_STACK_ENDS[core].store(stack.end, Ordering::Relaxed);
        unsafe { platform::start_core(core, stack.start()..stack.end, core_main) };
        while STARTED.load(Ordering::Acquire) & 1 << core == 0 {
            core::hint::spin_loop();
        }
    }
}

/// See `Platform::request_switch`.
///
/// # Safety
/// Only for the platform.
#[code(kernel)]
pub unsafe extern "C" fn switch(sp: usize) -> usize {
    if WITHOUT_FLASH.load(Ordering::Relaxed) == platform::core() as u32 {
        return sp;
    }
    let previous = current().unwrap();
    previous.sp.set(sp);
    if previous.stack.has_overflowed(sp) {
        panic!("the stack of thread `{}` has overflowed", previous.name.as_str());
    }
    let (next, ended) = with(|sched, here, now| {
        let Switch { running, ended } = sched.switch(here, now);
        let next = match running {
            NO_SLOT => IDLE[here].load(Ordering::Relaxed),
            slot => sched.pointer(slot).cast::<Tcb>(),
        };
        let id = unsafe { (*next).id() };
        RUNNING[here].store(id.bits(), Ordering::Relaxed);
        unsafe { platform::set_current(next.cast()) };
        platform::set_alarm(sched.next_event(here));
        let next = unsafe { &*next };
        // Not later: another core may run the previous thread to its end, and
        // what its stack is used for next has to be accessible here.
        unsafe { platform::guard_stack(next.stack.start()) };
        (next, ended)
    });
    if !ended.is_null() {
        unsafe { Tcb::from_raw(ended.cast()).stack.free() };
    }
    next.sp.get()
}

/// See `Platform::set_alarm`.
#[code(kernel)]
pub fn alarm() {
    while with(|sched, here, now| sched.expire(here, now)) {}
    with(|sched, here, _| platform::set_alarm(sched.next_event(here)));
}

/// See `Platform::interrupt_core`.
#[code(kernel)]
pub fn interrupted() {
    if STOPPED_BY.load(Ordering::Relaxed) != NOT_STOPPED {
        halt();
    }
    let without_flash = WITHOUT_FLASH.load(Ordering::Relaxed);
    if without_flash != NO_CORE && without_flash != platform::core() as u32 {
        park();
    }
    with(|sched, here, _| {
        if sched.is_pending(here) {
            platform::request_switch();
        }
        platform::set_alarm(sched.next_event(here));
    });
    if let Some(Call { run, arg }) = CALLS.with(|calls| calls[platform::core()].take()) {
        critical(|| unsafe { run(arg) });
    }
}

struct Call {
    run: unsafe fn(*mut ()),
    arg: *mut (),
}

unsafe impl Send for Call {}

static CALLS: Spinlock<[Option<Call>; CORES]> = Spinlock::new([const { None }; CORES]);

/// Runs `f` on `core` in a critical section, while no interrupt handler runs
/// there unless it is the caller, and returns once it has. Panics if `core` is
/// another one and has not started, or cannot be waited for, as in interrupt
/// handlers or with interrupts off.
pub fn call_on<R: Send, F: FnOnce() -> R + Send>(core: usize, f: F) -> R {
    struct Task<F, R> {
        f: Cell<Option<F>>,
        out: Cell<Option<R>>,
        done: AtomicBool,
    }

    unsafe fn run<R, F: FnOnce() -> R>(task: *mut ()) {
        let task = unsafe { &*task.cast::<Task<F, R>>() };
        task.out.set(task.f.take().map(|f| f()));
        // `task` may be gone after this.
        task.done.store(true, Ordering::Release);
    }

    let task = Task { f: Cell::new(Some(f)), out: Cell::new(None), done: AtomicBool::new(false) };
    let arg = (&raw const task).cast_mut().cast::<()>();
    let can_wait = platform::can_wait();
    // True once it has run, or will on the other core. Until then the caller
    // may move to another one.
    let post = || {
        critical(|| {
            if platform::core() == core {
                unsafe { run::<R, F>(arg) };
                return true;
            }
            assert!(core < CORES && STARTED.load(Ordering::Relaxed) & 1 << core != 0, "core {core} has not started");
            assert!(can_wait, "another core called in an interrupt handler or with interrupts off");
            CALLS.with(|calls| {
                let free = calls[core].is_none();
                if free {
                    calls[core] = Some(Call { run: run::<R, F>, arg });
                    #[cfg(devkit_sched_stats)]
                    with(|sched, here, _| sched.count_interrupt(here));
                    platform::interrupt_core(core);
                }
                free
            })
        })
    };
    while !post() {
        core::hint::spin_loop();
    }
    while !task.done.load(Ordering::Acquire) {
        core::hint::spin_loop();
    }
    task.out.take().unwrap()
}

const NO_CORE: u32 = u32::MAX;
/// The core in `without_flash`.
static WITHOUT_FLASH: AtomicU32 = AtomicU32::new(NO_CORE);
/// Whether each core waits for it.
static PARKED: [AtomicU32; CORES] = [const { AtomicU32::new(0) }; CORES];

/// Runs `f`, during which the flash may be unreadable, while other cores wait,
/// only interrupts that `Platform::hold_interrupts` leaves on are handled, and
/// the calling thread keeps its core. What runs while the flash is unreadable
/// has to be in RAM, with all that it uses. Only for threads, and one at a
/// time.
#[inline(always)]
pub fn without_flash<R>(f: impl FnOnce() -> R) -> R {
    let held = enter_without_flash();
    let result = f();
    exit_without_flash(held);
    result
}

fn enter_without_flash() -> usize {
    assert!(platform::can_wait(), "without_flash in an interrupt handler or with interrupts off");
    let on = platform::critical_enter();
    let here = platform::core();
    let taken = WITHOUT_FLASH.compare_exchange(NO_CORE, here as u32, Ordering::Acquire, Ordering::Relaxed).is_err();
    let held = if taken { 0 } else { platform::hold_interrupts() };
    unsafe { platform::critical_exit(on) };
    assert!(!taken, "without_flash while another core is in it");
    let others = STARTED.load(Ordering::Relaxed) & !(1 << here);
    let others = || (0..CORES).filter(move |core| others & 1 << core != 0);
    others().for_each(platform::interrupt_core);
    for core in others() {
        while PARKED[core].load(Ordering::Acquire) == 0 {
            core::hint::spin_loop();
        }
    }
    held
}

fn exit_without_flash(held: usize) {
    WITHOUT_FLASH.store(NO_CORE, Ordering::Release);
    // Or the next call could take a core that is leaving for one that waits.
    while PARKED.iter().any(|parked| parked.load(Ordering::Acquire) != 0) {
        core::hint::spin_loop();
    }
    critical(|| {
        unsafe { platform::release_interrupts(held) };
        with(|sched, here, _| {
            if sched.is_pending(here) {
                platform::request_switch();
            }
        });
    });
}

fn park() {
    let held = platform::hold_interrupts();
    let parked = &PARKED[platform::core()] as *const AtomicU32 as *mut u32;
    unsafe { wait_for_flash(parked) };
    unsafe { platform::release_interrupts(held) };
}

/// Sets `parked` while it waits, so that the flash is only made unreadable
/// once nothing here can read it. Without calls, which could lead to the flash
/// even from RAM: debug builds do not inline atomics.
///
/// # Safety
/// `parked` is that of the calling core.
#[code(ram)]
unsafe fn wait_for_flash(parked: *mut u32) {
    let state = &raw const WITHOUT_FLASH as *const u32;
    unsafe {
        core::intrinsics::volatile_store(parked, 1);
        while core::intrinsics::volatile_load(state) != NO_CORE {}
        core::intrinsics::volatile_store(parked, 0);
    }
}

const NOT_STOPPED: u32 = u32::MAX;
static STOPPED_BY: AtomicU32 = AtomicU32::new(NOT_STOPPED);
/// Bit masks of cores.
static STOPPED: AtomicU32 = AtomicU32::new(0);
static STARTED: AtomicU32 = AtomicU32::new(0);

fn halt() -> ! {
    platform::turn_off_interrupts();
    STOPPED.fetch_or(1 << platform::core(), Ordering::Release);
    loop {
        platform::idle();
    }
}

/// Stops everything but the caller, for good. If another core already did,
/// also the caller. A core that keeps its interrupts off may go on.
pub(crate) fn stop() {
    platform::turn_off_interrupts();
    let here = platform::core();
    let by = STOPPED_BY.compare_exchange(NOT_STOPPED, here as u32, Ordering::Relaxed, Ordering::Relaxed);
    if by.is_err_and(|by| by != here as u32) {
        halt();
    }
    let others = STARTED.load(Ordering::Relaxed) & !(1 << here);
    (0..CORES).filter(|core| others & 1 << core != 0).for_each(platform::interrupt_core);
    let start = platform::now();
    while !others_halted() && platform::now() - start < 1000 {
        core::hint::spin_loop();
    }
}

/// Whether a panic or a fault has stopped the program.
pub fn is_stopped() -> bool {
    STOPPED_BY.load(Ordering::Relaxed) != NOT_STOPPED
}

/// Whether all other cores that started have halted after `is_stopped`, so
/// that nothing but the caller changes memory any more. One that was in a
/// critical section halts once it leaves it, or never.
pub fn others_halted() -> bool {
    let others = STARTED.load(Ordering::Relaxed) & !(1 << platform::core());
    STOPPED.load(Ordering::Acquire) & others == others
}

/// Whether the caller may wait: it is a thread, with interrupts on.
pub fn can_wait() -> bool {
    platform::can_wait()
}

fn interrupt_stack(core: usize) -> Range<usize> {
    INTERRUPT_STACKS[core].load(Ordering::Relaxed)..INTERRUPT_STACK_ENDS[core].load(Ordering::Relaxed)
}

/// What a stack has from `start` on, for the host to find the calls in. See
/// docs/console.md.
struct StackDump {
    start: usize,
    end: usize,
    /// Of the stack.
    limit: usize,
}

impl StackDump {
    /// At 115200 baud, this takes about a second.
    const MOST: usize = 4096;
    const LINE: usize = 32;

    fn new(sp: usize, stack: Range<usize>) -> Self {
        // The guard may not be readable.
        let start = (sp & !3).max(stack.start + STACK_GUARD).min(stack.end);
        Self { start, end: stack.end.min(start + Self::MOST), limit: stack.end }
    }
}

impl fmt::Display for StackDump {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "stack {:08x} to {:08x} of {:08x}", self.start, self.end, self.limit)?;
        for line in (self.start..self.end).step_by(Self::LINE) {
            write!(f, "{line:08x}:")?;
            for address in (line..self.end.min(line + Self::LINE)).step_by(size_of::<u32>()) {
                write!(f, " {:08x}", unsafe { ptr::with_exposed_provenance::<u32>(address).read_volatile() })?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

/// Set by `report_calls`, so that a program that does not call it does not
/// contain what it takes.
static REPORT_CALLS: AtomicPtr<()> = AtomicPtr::new(ptr::null_mut());

/// From now on, the report of a panic has what the host needs to find the calls
/// that led to it, in the ELF file of the program.
pub fn report_calls() {
    REPORT_CALLS.store(write_calls as fn() as *mut (), Ordering::Relaxed);
}

/// The rest of the report of a panic, for its handler.
pub(crate) fn end_report() {
    let report = REPORT_CALLS.load(Ordering::Relaxed);
    if !report.is_null() {
        let report: fn() = unsafe { core::mem::transmute(report) };
        report();
    }
}

fn write_calls() {
    platform::with_registers(&mut |sp, registers| {
        let of_thread = current().map(|tcb| tcb.stack.start()..tcb.stack.end);
        let stacks = [of_thread, Some(interrupt_stack(platform::core())), Some(platform::main_stack())];
        let stack = stacks.into_iter().flatten().find(|stack| stack.contains(&sp)).unwrap_or(sp..sp);
        crate::console::write_text(format_args!("{registers}{}", StackDump::new(sp, stack)));
    });
}

/// Reports a fault of the code that ran with `sp`, and stops. `what` has its
/// registers, if they are known, and ends in a newline.
pub fn fault(sp: usize, in_handler: bool, what: Arguments) -> ! {
    stop();
    let report = |stack: Range<usize>, place: Arguments| {
        let overflow = if sp < stack.start + STACK_GUARD + NEAR_LIMIT { ", probably a stack overflow" } else { "" };
        let dump = StackDump::new(sp, stack);
        crate::console::write_text(format_args!("fault in {place}{overflow}\n{what}{dump}"));
    };
    match current() {
        Some(tcb) if !in_handler => {
            report(tcb.stack.start()..tcb.stack.end, format_args!("thread `{}`", tcb.name.as_str()));
        }
        _ => {
            let core = platform::core();
            report(interrupt_stack(core), format_args!("an interrupt handler on core {core}"));
        }
    }
    loop {
        core::hint::spin_loop();
    }
}
