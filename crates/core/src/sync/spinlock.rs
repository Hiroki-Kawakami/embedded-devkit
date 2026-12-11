/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::{Cell, UnsafeCell};

use crate::platform;
use crate::time::{Duration, Instant};

/// Runs `f` with interrupts off on this core, and no other core in a critical
/// section. May be nested. Keep `f` short, and free of anything that blocks,
/// allocates or takes longer the more there is of something.
// Always, as `code` would not apply to an `f` that is not inlined.
#[inline(always)]
pub fn critical<R>(f: impl FnOnce() -> R) -> R {
    struct Section(bool);

    impl Drop for Section {
        #[inline(always)]
        fn drop(&mut self) {
            unsafe { platform::critical_exit(self.0) };
        }
    }

    let _section = Section(platform::critical_enter());
    f()
}

/// As `critical`, but `None` if other cores keep it from entering for
/// `timeout`, as one stuck in a critical section after a panic would.
pub fn critical_within<R>(timeout: Duration, f: impl FnOnce() -> R) -> Option<R> {
    let start = Instant::now();
    let restore = loop {
        if let Some(restore) = platform::critical_try_enter() {
            break restore;
        }
        if start.elapsed() >= timeout {
            return None;
        }
    };
    let out = f();
    unsafe { platform::critical_exit(restore) };
    Some(out)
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

    /// From any context. `f` is subject to the same as that of `critical`.
    #[inline(always)]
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

    /// As `with`, but `None` instead of a panic from inside `f`.
    pub fn try_with<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        critical(|| {
            if self.busy.replace(true) {
                return None;
            }
            let out = f(unsafe { &mut *self.data.get() });
            self.busy.set(false);
            Some(out)
        })
    }

    /// As `try_with`, but `None` also if other cores keep it from entering the
    /// critical section for `timeout`, as for `critical_within`.
    pub fn try_with_within<R>(&self, timeout: Duration, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        critical_within(timeout, || {
            if self.busy.replace(true) {
                return None;
            }
            let out = f(unsafe { &mut *self.data.get() });
            self.busy.set(false);
            Some(out)
        })
        .flatten()
    }

    /// Without the lock, for what reports a panic or a fault: another core may
    /// be stuck with it, or the caller was in `with` itself.
    ///
    /// # Safety
    /// Nothing else may access the value meanwhile.
    pub unsafe fn with_unlocked<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        f(unsafe { &mut *self.data.get() })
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
    use crate::platform::host::DEPTH;
    use std::thread;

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

    #[test]
    fn tries_inside_itself() {
        let lock = Spinlock::new(1);
        assert_eq!(lock.try_with(|outer| lock.try_with(|_| ()).is_none() && *outer == 1), Some(true));
        assert_eq!(lock.try_with(|n| *n), Some(1));
        assert_eq!(DEPTH.get(), 0);
    }
}
