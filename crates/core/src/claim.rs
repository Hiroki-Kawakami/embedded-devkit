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

/// Which of up to `32 * WORDS` things, such as the pins of a chip, are in use.
#[derive(Debug)]
pub struct Claims<const WORDS: usize = 1> {
    used: [AtomicU32; WORDS],
}

impl<const WORDS: usize> Claims<WORDS> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self { used: [const { AtomicU32::new(0) }; WORDS] }
    }

    /// Panics unless `n` is below `32 * WORDS`.
    pub fn claim(&'static self, n: usize) -> Result<Claim, InUse> {
        let used = &self.used[n / 32];
        let bit = 1 << (n % 32);
        if used.fetch_or(bit, Ordering::Acquire) & bit != 0 {
            return Err(InUse);
        }
        Ok(Claim { used, bit })
    }
}

/// Ends when dropped.
#[derive(Debug)]
pub struct Claim {
    used: &'static AtomicU32,
    bit: u32,
}

impl Drop for Claim {
    fn drop(&mut self) {
        self.used.fetch_and(!self.bit, Ordering::Release);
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

    #[test]
    fn claims_beyond_one_word() {
        static CLAIMS: Claims<3> = Claims::new();
        let high = CLAIMS.claim(70).unwrap();
        assert!(CLAIMS.claim(6).is_ok());
        assert_eq!(CLAIMS.claim(70).unwrap_err(), InUse);
        drop(high);
        assert!(CLAIMS.claim(70).is_ok());
    }

    #[test]
    #[should_panic]
    fn panics_beyond_its_words() {
        static CLAIMS: Claims = Claims::new();
        let _ = CLAIMS.claim(32);
    }
}
