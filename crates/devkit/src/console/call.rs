/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the code of `devkit_macros::command` uses: the schema of a command in the
 * ELF file, and what reads the arguments of a call.
 */

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::future::Future;
use core::pin::Pin;

use super::command::Answer;
use super::protocol;

/// The arguments, as docs/console.md tells.
pub type Bytes = Vec<u8>;
pub type Running = Pin<Box<dyn Future<Output = Result<Answer, String>> + Send>>;

pub fn start(run: impl Future<Output = Result<Answer, String>> + Send + 'static) -> Running {
    Box::pin(run)
}

/// What a command has in the ELF file, but not in the program: see
/// `protocol::SCHEMAS`.
#[repr(C)]
pub struct Schema<const LEN: usize> {
    len: [u8; 2],
    text: [u8; LEN],
}

impl<const LEN: usize> Schema<LEN> {
    pub const fn new(text: &str) -> Self {
        assert!(LEN <= u16::MAX as usize, "the documentation of the command is too long");
        Self { len: (LEN as u16).to_le_bytes(), text: *text.as_bytes().first_chunk().unwrap() }
    }
}

#[diagnostic::on_unimplemented(message = "a command returns an `Answer` if it has `data`, and a `String` if not")]
pub trait Returned<const HAS_DATA: bool> {
    fn answer(self) -> Answer;
}

impl Returned<false> for String {
    fn answer(self) -> Answer {
        self.into()
    }
}

impl Returned<true> for Answer {
    fn answer(self) -> Answer {
        self
    }
}

type Read<T> = Result<T, String>;

/// Reads one argument after another. The host has checked them, so that errors
/// only tell that they were damaged.
pub struct Arguments<'a> {
    left: &'a [u8],
}

impl<'a> Arguments<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { left: bytes }
    }

    pub fn is_over(&self) -> bool {
        self.left.is_empty()
    }

    fn byte(&mut self) -> Read<u8> {
        self.left.split_off_first().copied().ok_or_else(damaged)
    }

    fn varint(&mut self) -> Read<u64> {
        let mut value = 0;
        for shift in (0..u64::BITS).step_by(7) {
            let byte = self.byte()?;
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(damaged())
    }

    pub fn integer<T: TryFrom<u64> + TryFrom<i64>>(&mut self) -> Read<T> {
        let value = match self.byte()? {
            protocol::ARG_UNSIGNED => self.varint()?.try_into().ok(),
            protocol::ARG_I64 => protocol::unzigzag(self.varint()?).try_into().ok(),
            _ => None,
        };
        value.ok_or_else(damaged)
    }

    pub fn number(&mut self) -> Read<f64> {
        match (self.byte()?, self.left.split_off(..8).and_then(|bytes| bytes.first_chunk())) {
            (protocol::ARG_F64, Some(bytes)) => Ok(f64::from_le_bytes(*bytes)),
            _ => Err(damaged()),
        }
    }

    pub fn flag(&mut self) -> Read<bool> {
        match self.byte()? {
            protocol::ARG_FALSE => Ok(false),
            protocol::ARG_TRUE => Ok(true),
            _ => Err(damaged()),
        }
    }

    pub fn choice(&mut self, choices: &[&'static str]) -> Read<&'static str> {
        let text = self.str()?;
        choices.iter().find(|choice| **choice == text).copied().ok_or_else(damaged)
    }

    pub fn text(&mut self) -> Read<String> {
        self.str().map(String::from)
    }

    fn str(&mut self) -> Read<&'a str> {
        let is_text = self.byte()? == protocol::ARG_STR;
        let end = self.left.iter().position(|&byte| byte == protocol::ARG_END).filter(|_| is_text);
        let bytes = self.left.split_off(..end.ok_or_else(damaged)?).ok_or_else(damaged)?;
        self.byte()?;
        str::from_utf8(bytes).map_err(|_| damaged())
    }

    pub fn end(self) -> Read<()> {
        if self.is_over() { Ok(()) } else { Err(damaged()) }
    }
}

pub(super) fn damaged() -> String {
    "the request is damaged".into()
}
