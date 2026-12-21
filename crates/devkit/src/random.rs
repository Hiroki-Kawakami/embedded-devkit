/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Random numbers from the source that the SoC sets.
 */

use core::sync::atomic::{AtomicPtr, Ordering};

static SOURCE: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());

/// For SoCs, as they start: `source` fills a buffer with random bytes, from
/// any thread.
pub fn set_source(source: fn(&mut [u8])) {
    SOURCE.store(source as *mut (), Ordering::Release);
}

/// Panics if the SoC set no source. On the host, the OS has one.
pub fn fill(buffer: &mut [u8]) {
    let source = SOURCE.load(Ordering::Acquire);
    if source.is_null() {
        #[cfg(not(target_os = "none"))]
        return host::fill(buffer);
        #[cfg(target_os = "none")]
        panic!("no source of random numbers");
    }
    let source: fn(&mut [u8]) = unsafe { core::mem::transmute(source) };
    source(buffer);
}

pub fn u32() -> u32 {
    let mut bytes = [0; 4];
    fill(&mut bytes);
    u32::from_le_bytes(bytes)
}

pub fn u64() -> u64 {
    let mut bytes = [0; 8];
    fill(&mut bytes);
    u64::from_le_bytes(bytes)
}

#[cfg(not(target_os = "none"))]
mod host {
    use std::fs::File;
    use std::io::Read;

    pub fn fill(buffer: &mut [u8]) {
        File::open("/dev/urandom").and_then(|mut file| file.read_exact(buffer)).expect("no /dev/urandom");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn fills_with_different_bytes() {
        let (mut a, mut b) = ([0u8; 16], [0u8; 16]);
        super::fill(&mut a);
        super::fill(&mut b);
        assert_ne!(a, b);
    }
}
