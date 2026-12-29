/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ops::{Deref, DerefMut};

use devkit::Zeroable;

/// `T` on a 16-byte boundary, as vector instructions take their operands.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub(crate) struct A16<T>(pub T);

impl<T> Deref for A16<T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for A16<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

unsafe impl<T: Zeroable> Zeroable for A16<T> {}
