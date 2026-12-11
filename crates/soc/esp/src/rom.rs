/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Calls to the functions of the boot ROM, at addresses that the SoC's crate gives.
 */

/// Defines a function for each `fn name(args) -> ret = address;` that calls the
/// boot ROM's function at `address`.
#[macro_export]
macro_rules! rom {
    ($(fn $name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)? = $address:expr;)*) => {
        $(
            /// # Safety
            /// As the ROM's function of the same name.
            #[inline(always)]
            #[allow(non_snake_case)]
            pub unsafe fn $name($($arg: $ty),*) $(-> $ret)? {
                let f: unsafe extern "C" fn($($ty),*) $(-> $ret)? =
                    unsafe { core::mem::transmute::<usize, _>($address as usize) };
                unsafe { f($($arg),*) }
            }
        )*
    };
}
