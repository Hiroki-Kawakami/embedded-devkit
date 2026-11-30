/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the compiler calls for atomics, as the target spec has it do because
 * ARMv6-M has no instructions for them. See LLVM's "Atomic Instructions and
 * Concurrency Guide".
 */

use core::arch::asm;

use devkit_core::code;

use crate::interrupt;

// Defined by the soc crate. Not the lock of critical sections, in which
// atomics are used. Interrupts are off while it is taken. These must not use
// atomics themselves.
unsafe extern "Rust" {
    fn __devkit_atomic_lock();
    fn __devkit_atomic_unlock();
}

// Also keeps the compiler from moving memory accesses across it.
#[inline(always)]
fn barrier() {
    unsafe { asm!("dmb", options(nostack, preserves_flags)) };
}

#[inline(always)]
fn locked<R>(f: impl FnOnce() -> R) -> R {
    let on = interrupt::is_on();
    interrupt::turn_off();
    unsafe { __devkit_atomic_lock() };
    barrier();
    let out = f();
    barrier();
    unsafe { __devkit_atomic_unlock() };
    if on {
        unsafe { interrupt::turn_on() };
    }
    out
}

macro_rules! atomics {
    ($($ty:ty: $load:ident $store:ident $exchange:ident $compare_exchange:ident
        $($fetch:ident($old:ident, $value:ident) = $new:expr,)*;)*) => {$(
        // A single load sees a value from before or after what others do
        // under the lock, never in between.
        #[code(kernel)]
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $load(ptr: *const $ty, _order: i32) -> $ty {
            let value = unsafe { ptr.read_volatile() };
            barrier();
            value
        }

        // Under the lock, because it would be lost between the load and the
        // store of another core.
        #[code(kernel)]
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $store(ptr: *mut $ty, value: $ty, _order: i32) {
            locked(|| unsafe { ptr.write_volatile(value) });
        }

        #[code(kernel)]
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $exchange(ptr: *mut $ty, value: $ty, _order: i32) -> $ty {
            locked(|| unsafe {
                let old = ptr.read_volatile();
                ptr.write_volatile(value);
                old
            })
        }

        #[code(kernel)]
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $compare_exchange(
            ptr: *mut $ty,
            expected: *mut $ty,
            value: $ty,
            _success: i32,
            _failure: i32,
        ) -> bool {
            let wanted = unsafe { expected.read() };
            let old = locked(|| unsafe {
                let old = ptr.read_volatile();
                if old == wanted {
                    ptr.write_volatile(value);
                }
                old
            });
            if old != wanted {
                unsafe { expected.write(old) };
            }
            old == wanted
        }

        $(
            #[code(kernel)]
            #[unsafe(no_mangle)]
            unsafe extern "C" fn $fetch(ptr: *mut $ty, $value: $ty, _order: i32) -> $ty {
                locked(|| unsafe {
                    let $old = ptr.read_volatile();
                    ptr.write_volatile($new);
                    $old
                })
            }
        )*
    )*};
}

atomics! {
    u8: __atomic_load_1 __atomic_store_1 __atomic_exchange_1 __atomic_compare_exchange_1
        __atomic_fetch_add_1(old, value) = old.wrapping_add(value),
        __atomic_fetch_sub_1(old, value) = old.wrapping_sub(value),
        __atomic_fetch_and_1(old, value) = old & value,
        __atomic_fetch_or_1(old, value) = old | value,
        __atomic_fetch_xor_1(old, value) = old ^ value,
        __atomic_fetch_nand_1(old, value) = !(old & value),;
    u16: __atomic_load_2 __atomic_store_2 __atomic_exchange_2 __atomic_compare_exchange_2
        __atomic_fetch_add_2(old, value) = old.wrapping_add(value),
        __atomic_fetch_sub_2(old, value) = old.wrapping_sub(value),
        __atomic_fetch_and_2(old, value) = old & value,
        __atomic_fetch_or_2(old, value) = old | value,
        __atomic_fetch_xor_2(old, value) = old ^ value,
        __atomic_fetch_nand_2(old, value) = !(old & value),;
    u32: __atomic_load_4 __atomic_store_4 __atomic_exchange_4 __atomic_compare_exchange_4
        __atomic_fetch_add_4(old, value) = old.wrapping_add(value),
        __atomic_fetch_sub_4(old, value) = old.wrapping_sub(value),
        __atomic_fetch_and_4(old, value) = old & value,
        __atomic_fetch_or_4(old, value) = old | value,
        __atomic_fetch_xor_4(old, value) = old ^ value,
        __atomic_fetch_nand_4(old, value) = !(old & value),;
}
