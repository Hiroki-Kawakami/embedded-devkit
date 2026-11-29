/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Run-time ownership of hardware.
 */

use core::sync::atomic::{AtomicU32, Ordering};

/// What was to be claimed is already in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InUse;

/// Which of up to 32 things, such as the pins of a chip, are in use.
#[derive(Debug)]
pub struct Claims {
    used: AtomicU32,
}

impl Claims {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self { used: AtomicU32::new(0) }
    }

    /// Panics unless `n` is below 32.
    pub fn claim(&'static self, n: usize) -> Result<Claim, InUse> {
        assert!(n < 32);
        let bit = 1 << n;
        if self.used.fetch_or(bit, Ordering::Acquire) & bit != 0 {
            return Err(InUse);
        }
        Ok(Claim { claims: self, bit })
    }
}

/// Ends when dropped.
#[derive(Debug)]
pub struct Claim {
    claims: &'static Claims,
    bit: u32,
}

impl Drop for Claim {
    fn drop(&mut self) {
        self.claims.used.fetch_and(!self.bit, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claims_until_dropped() {
        static CLAIMS: Claims = Claims::new();
        let first = CLAIMS.claim(0).unwrap();
        let last = CLAIMS.claim(31).unwrap();
        assert_eq!(CLAIMS.claim(0).unwrap_err(), InUse);
        drop(first);
        assert!(CLAIMS.claim(0).is_ok());
        assert_eq!(CLAIMS.claim(31).unwrap_err(), InUse);
        drop(last);
    }
}
