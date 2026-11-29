/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::{Cell, UnsafeCell};

// Defined by the soc crate, and bound by the linker so that they work before
// anything is initialized. `enter` returns what `exit` takes.
unsafe extern "Rust" {
    fn __devkit_critical_enter() -> bool;
    fn __devkit_critical_exit(restore: bool);
}

/// Runs `f` with interrupts off on this core, and no other core in a critical
/// section. May be nested. Keep `f` short.
pub fn critical<R>(f: impl FnOnce() -> R) -> R {
    struct Section(bool);

    impl Drop for Section {
        fn drop(&mut self) {
            unsafe { __devkit_critical_exit(self.0) };
        }
    }

    let _section = Section(unsafe { __devkit_critical_enter() });
    f()
}

/// State shared with interrupt handlers and the other cores, which is
/// accessible in a critical section. Calling `with` again from inside `f`
/// panics, but that of another `Spinlock` may be called.
pub struct Spinlock<T> {
    busy: Cell<bool>,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Send for Spinlock<T> {}
unsafe impl<T: Send> Sync for Spinlock<T> {}

impl<T> Spinlock<T> {
    pub const fn new(value: T) -> Self {
        Self { busy: Cell::new(false), data: UnsafeCell::new(value) }
    }

    /// From any context. Keep `f` short, and free of anything that blocks.
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        critical(|| {
            if self.busy.replace(true) {
                panic!("Spinlock::with called inside itself");
            }
            let out = f(unsafe { &mut *self.data.get() });
            self.busy.set(false);
            out
        })
    }

    pub fn get_mut(&mut self) -> &mut T {
        self.data.get_mut()
    }

    pub fn into_inner(self) -> T {
        self.data.into_inner()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    // A critical section for the host: threads for cores, without interrupts.
    static LOCKED: AtomicBool = AtomicBool::new(false);

    thread_local! {
        static DEPTH: Cell<u32> = const { Cell::new(0) };
    }

    #[unsafe(no_mangle)]
    fn __devkit_critical_enter() -> bool {
        if DEPTH.get() == 0 {
            while LOCKED.swap(true, Ordering::Acquire) {
                thread::yield_now();
            }
        }
        DEPTH.set(DEPTH.get() + 1);
        false
    }

    #[unsafe(no_mangle)]
    fn __devkit_critical_exit(_restore: bool) {
        DEPTH.set(DEPTH.get() - 1);
        if DEPTH.get() == 0 {
            LOCKED.store(false, Ordering::Release);
        }
    }

    #[test]
    fn excludes_other_threads() {
        static COUNT: Spinlock<u32> = Spinlock::new(0);
        thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| (0..10_000).for_each(|_| COUNT.with(|n| *n += 1)));
            }
        });
        assert_eq!(COUNT.with(|n| *n), 40_000);
    }

    #[test]
    fn nests() {
        let (a, b) = (Spinlock::new(1), Spinlock::new(2));
        assert_eq!(a.with(|a| b.with(|b| *a + *b)), 3);
        assert_eq!(DEPTH.get(), 0);
        assert_eq!((a.into_inner(), b.into_inner()), (1, 2));
    }

    #[test]
    fn panics_inside_itself() {
        let lock = Spinlock::new(0);
        let nested = std::panic::AssertUnwindSafe(|| lock.with(|_| lock.with(|_| ())));
        assert!(std::panic::catch_unwind(nested).is_err());
        assert_eq!(DEPTH.get(), 0);
    }
}
