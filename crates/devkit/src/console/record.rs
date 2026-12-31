/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Logs in packets: a record in the ELF file, and the arguments that are sent.
 * `devkit_macros::log_record` makes the code that uses this.
 */

use core::fmt::{self, Arguments, Write};
use core::sync::atomic::{AtomicU8, Ordering};

use super::output;
use super::protocol::{self, Frame, MAX_VARINT, varint, zigzag};
use crate::platform;

static NEXT_LINE: AtomicU8 = AtomicU8::new(0);

/// What a log has in the ELF file, but not in the program: see
/// `protocol::RECORDS`.
#[repr(C)]
pub struct Record<const MODULE: usize, const FORMAT: usize> {
    line: [u8; 4],
    level: u8,
    module_len: [u8; 2],
    format_len: [u8; 2],
    module: [u8; MODULE],
    format: [u8; FORMAT],
}

impl<const MODULE: usize, const FORMAT: usize> Record<MODULE, FORMAT> {
    pub const fn new(level: u8, line: u32, module: &str, format: &str) -> Self {
        assert!(MODULE <= u16::MAX as usize && FORMAT <= u16::MAX as usize, "the text of the log is too long");
        Self {
            line: line.to_le_bytes(),
            level,
            module_len: (MODULE as u16).to_le_bytes(),
            format_len: (FORMAT as u16).to_le_bytes(),
            module: *module.as_bytes().first_chunk().unwrap(),
            format: *format.as_bytes().first_chunk().unwrap(),
        }
    }
}

pub struct Line {
    frame: Frame,
    number: u8,
    /// Of the next packet.
    part: u8,
    dropped: bool,
}

/// `Frame::room` that is left for the number of the line, should it go on.
const RESERVED: usize = 1;

/// Sends a log with what `put` adds. Inlined, the packet would take stack from
/// what logs for as long as that runs, and not only while it logs.
#[inline(never)]
pub fn send(record: usize, put: impl FnOnce(&mut Line)) {
    let mut line = Line { frame: Frame::new(protocol::LOG), number: 0, part: 0, dropped: !output::has_records() };
    line.start(record);
    put(&mut line);
    line.send();
}

impl Line {
    fn start(&mut self, record: usize) {
        self.push_varint(record as u64);
        self.push_varint(platform::now());
    }

    fn push(&mut self, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            let room = self.frame.room() - RESERVED;
            if room == 0 {
                self.go_on();
                continue;
            }
            let taken = self.frame.push(&bytes[..bytes.len().min(room)]);
            bytes = &bytes[taken..];
        }
    }

    fn push_varint(&mut self, value: u64) {
        let mut bytes = [0; MAX_VARINT];
        let len = varint(value, &mut bytes);
        self.push(&bytes[..len]);
    }

    #[cold]
    #[inline(never)]
    fn go_on(&mut self) {
        if self.part == 0 {
            self.number = NEXT_LINE.fetch_add(1, Ordering::Relaxed);
            self.frame.push(&[self.number]);
            self.frame.set_kind(protocol::LOG_BEGIN);
        }
        self.part = self.part.wrapping_add(1).max(1);
        self.send_frame();
        self.frame = Frame::new(protocol::LOG_PART);
        self.frame.push(&[self.number, self.part]);
    }

    /// The rest of a line is of no use without a part of it.
    fn send_frame(&mut self) {
        self.dropped = self.dropped || !output::send(&mut self.frame);
    }

    /// The line cannot be used after this.
    fn send(&mut self) {
        if self.part != 0 {
            self.frame.set_kind(protocol::LOG_END);
        }
        self.send_frame();
    }

    fn push_number(&mut self, kind: u8, value: u64) {
        let mut bytes = [0; 1 + MAX_VARINT];
        bytes[0] = kind;
        let len = varint(value, bytes[1..].as_mut_array().unwrap());
        self.push(&bytes[..=len]);
    }
}

impl Write for Line {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.push(text.as_bytes());
        Ok(())
    }
}

/// An argument that the host formats.
pub trait Value {
    fn encode(&self, line: &mut Line);
}

macro_rules! values {
    ($($t:ty: |$value:ident, $line:ident| $encode:expr;)+) => {
        $(impl Value for $t {
            fn encode(&self, $line: &mut Line) {
                let $value = *self;
                $encode
            }
        })+
    };
}

values! {
    u8: |value, line| line.push_number(protocol::ARG_UNSIGNED, value.into());
    u16: |value, line| line.push_number(protocol::ARG_UNSIGNED, value.into());
    u32: |value, line| line.push_number(protocol::ARG_UNSIGNED, value.into());
    u64: |value, line| line.push_number(protocol::ARG_UNSIGNED, value);
    usize: |value, line| line.push_number(protocol::ARG_UNSIGNED, value as u64);
    i8: |value, line| line.push_number(protocol::ARG_I8, zigzag(value.into()));
    i16: |value, line| line.push_number(protocol::ARG_I16, zigzag(value.into()));
    i32: |value, line| line.push_number(protocol::ARG_I32, zigzag(value.into()));
    i64: |value, line| line.push_number(protocol::ARG_I64, zigzag(value));
    char: |value, line| line.push_number(protocol::ARG_CHAR, u32::from(value).into());
    bool: |value, line| line.push(&[if value { protocol::ARG_TRUE } else { protocol::ARG_FALSE }]);
    f32: |value, line| {
        line.push(&[protocol::ARG_F32]);
        line.push(&value.to_le_bytes());
    };
    f64: |value, line| {
        line.push(&[protocol::ARG_F64]);
        line.push(&value.to_le_bytes());
    };
}

impl Value for isize {
    fn encode(&self, line: &mut Line) {
        let kind = if size_of::<isize>() == 4 { protocol::ARG_I32 } else { protocol::ARG_I64 };
        line.push_number(kind, zigzag(*self as i64));
    }
}

impl Value for str {
    fn encode(&self, line: &mut Line) {
        line.push(&[protocol::ARG_STR]);
        line.push(self.as_bytes());
        line.push(&[protocol::ARG_END]);
    }
}

impl Value for alloc::string::String {
    fn encode(&self, line: &mut Line) {
        self.as_str().encode(line);
    }
}

impl<T: Value + ?Sized> Value for &T {
    fn encode(&self, line: &mut Line) {
        (**self).encode(line);
    }
}

impl<T: Value + ?Sized> Value for &mut T {
    fn encode(&self, line: &mut Line) {
        (**self).encode(line);
    }
}

/// `(&Arg(&x)).put(..)` is that of `ByValue` if `x` is a `Value`, and else that
/// of `ByText`, which takes one more reference. `sizes` are the width and the
/// precision that are arguments, too, which `text` has already.
pub struct Arg<'a, T: ?Sized>(pub &'a T);

pub trait ByValue {
    fn put(&self, line: &mut Line, sizes: &[usize], text: Arguments);
}

impl<T: Value + ?Sized> ByValue for Arg<'_, T> {
    #[inline(always)]
    fn put(&self, line: &mut Line, sizes: &[usize], _: Arguments) {
        for size in sizes {
            size.encode(line);
        }
        self.0.encode(line);
    }
}

pub trait ByText {
    fn put(&self, line: &mut Line, sizes: &[usize], text: Arguments);
}

impl<T: ?Sized> ByText for &Arg<'_, T> {
    #[inline(always)]
    fn put(&self, line: &mut Line, _: &[usize], text: Arguments) {
        put_text(line, text);
    }
}

pub fn put_text(line: &mut Line, text: Arguments) {
    line.push(&[protocol::ARG_TEXT]);
    // Fails only if formatting an argument does.
    let _ = line.write_fmt(text);
    line.push(&[protocol::ARG_END]);
}

#[cfg(test)]
mod tests;
