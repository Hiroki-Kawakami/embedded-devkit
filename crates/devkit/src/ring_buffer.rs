/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use core::alloc::AllocError;

use crate::heap::{Caps, zeroed_slice};

pub struct RingBuffer {
    bytes: Box<[u8], Caps>,
    first: usize,
    len: usize,
}

impl RingBuffer {
    /// Panics if `capacity` is 0.
    pub fn new(capacity: usize) -> Result<Self, AllocError> {
        assert!(capacity > 0);
        Ok(Self { bytes: zeroed_slice(capacity, Caps::DEFAULT)?, first: 0, len: 0 })
    }

    pub fn capacity(&self) -> usize {
        self.bytes.len()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn is_full(&self) -> bool {
        self.len == self.capacity()
    }

    /// Where the bytes start, and how many there are.
    pub fn position(&self) -> (usize, usize) {
        (self.first, self.len)
    }

    /// False if a write or read was cut off in the middle, as by a fault,
    /// after which the others would go beyond the bytes.
    pub fn is_consistent(&self) -> bool {
        self.first < self.capacity() && self.len <= self.capacity()
    }

    fn wrap(&self, index: usize) -> usize {
        if index < self.capacity() { index } else { index - self.capacity() }
    }

    /// Returns false if it is full.
    #[inline(always)]
    pub fn push(&mut self, byte: u8) -> bool {
        if self.is_full() {
            return false;
        }
        let end = self.wrap(self.first + self.len);
        self.bytes[end] = byte;
        self.len += 1;
        true
    }

    #[inline(always)]
    pub fn pop(&mut self) -> Option<u8> {
        if self.is_empty() {
            return None;
        }
        let byte = self.bytes[self.first];
        self.first = self.wrap(self.first + 1);
        self.len -= 1;
        Some(byte)
    }

    /// Adds as much of `data` as there is space for, and returns how much.
    pub fn write(&mut self, data: &[u8]) -> usize {
        let len = data.len().min(self.capacity() - self.len);
        let start = self.wrap(self.first + self.len);
        let (before, after) = data[..len].split_at(len.min(self.capacity() - start));
        self.bytes[start..][..before.len()].copy_from_slice(before);
        self.bytes[..after.len()].copy_from_slice(after);
        self.len += len;
        len
    }

    /// Adds all of `data`, or nothing if there is not enough space for it.
    pub fn try_write_all(&mut self, data: &[u8]) -> bool {
        data.len() <= self.capacity() - self.len && self.write(data) == data.len()
    }

    /// Removes as much as there is, or `buffer` has space for, and returns how
    /// much.
    pub fn read(&mut self, buffer: &mut [u8]) -> usize {
        let len = buffer.len().min(self.len);
        let (before, after) = buffer[..len].split_at_mut(len.min(self.capacity() - self.first));
        before.copy_from_slice(&self.bytes[self.first..][..before.len()]);
        after.copy_from_slice(&self.bytes[..after.len()]);
        self.first = self.wrap(self.first + len);
        self.len -= len;
        len
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heap::tests::{Random, use_global_heap};
    use std::collections::VecDeque;

    #[test]
    fn keeps_the_order_of_bytes() {
        let _heap = use_global_heap();
        for capacity in [1, 2, 7, 64] {
            let mut random = Random(capacity as u64);
            let mut ring = RingBuffer::new(capacity).unwrap();
            let mut expected = VecDeque::new();
            let mut next = 0u8;
            for _ in 0..5_000 {
                let len = random.below(2 * capacity + 1);
                match random.below(4) {
                    0 => {
                        let data: Vec<u8> = (0..len).map(|i| next.wrapping_add(i as u8)).collect();
                        let written = ring.write(&data);
                        assert_eq!(written, len.min(capacity - expected.len()));
                        expected.extend(&data[..written]);
                        next = next.wrapping_add(written as u8);
                    }
                    1 => {
                        let mut buffer = vec![0; len];
                        let read = ring.read(&mut buffer);
                        assert_eq!(read, len.min(expected.len()));
                        assert!(buffer[..read].iter().copied().eq(expected.drain(..read)));
                    }
                    2 => {
                        let pushed = ring.push(next);
                        assert_eq!(pushed, expected.len() < capacity);
                        if pushed {
                            expected.push_back(next);
                            next = next.wrapping_add(1);
                        }
                    }
                    _ => assert_eq!(ring.pop(), expected.pop_front()),
                }
                assert_eq!((ring.len(), ring.capacity()), (expected.len(), capacity));
                assert_eq!((ring.is_empty(), ring.is_full()), (expected.is_empty(), expected.len() == capacity));
            }
        }
        assert!(RingBuffer::new(1 << 30).is_err());
    }
}
