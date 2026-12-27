/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the code of `devkit_macros::command` uses: the schema of a command in the
 * ELF file, and what reads the arguments of a call.
 */

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use core::future::Future;
use core::pin::Pin;
use core::str::FromStr;

use super::command::Answer;

pub type Line = String;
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

/// Reads one argument after another. `None` is for one that is not there.
pub struct Arguments<'a> {
    left: &'a str,
}

impl<'a> Arguments<'a> {
    pub fn new(line: &'a str) -> Self {
        let mut arguments = Self { left: line };
        arguments.word();
        arguments
    }

    fn word(&mut self) -> Option<&'a str> {
        let left = self.left.trim_start();
        let (word, left) = left.split_at(left.find(char::is_whitespace).unwrap_or(left.len()));
        self.left = left;
        (!word.is_empty()).then_some(word)
    }

    pub fn number<T: FromStr + PartialOrd>(
        &mut self,
        name: &str,
        range: Option<(T, T)>,
    ) -> Result<Option<T>, String> {
        let Some(word) = self.word() else { return Ok(None) };
        let is_inside = |value: &T| range.is_none_or(|(least, greatest)| (least..=greatest).contains(value));
        word.parse().ok().filter(is_inside).map(Some).ok_or_else(|| wrong(name, word))
    }

    pub fn flag(&mut self, name: &str) -> Result<Option<bool>, String> {
        self.word().map(|word| word.parse().map_err(|_| wrong(name, word))).transpose()
    }

    pub fn choice(&mut self, name: &str, choices: &[&'static str]) -> Result<Option<&'static str>, String> {
        let Some(word) = self.word() else { return Ok(None) };
        match choices.iter().find(|choice| **choice == word) {
            Some(choice) => Ok(Some(*choice)),
            None => Err(format!("{name} is one of {}, not `{word}`", choices.join(", "))),
        }
    }

    pub fn text(&mut self) -> Option<String> {
        self.word().map(String::from)
    }

    /// All that is left, with the spaces inside.
    pub fn rest(&mut self) -> Option<String> {
        let rest = core::mem::take(&mut self.left).trim();
        (!rest.is_empty()).then(|| rest.into())
    }

    pub fn end(self) -> Result<(), String> {
        match self.left.trim() {
            "" => Ok(()),
            more => Err(format!("`{more}` is more than the command takes")),
        }
    }
}

fn wrong(name: &str, word: &str) -> String {
    format!("`{word}` is no value for {name}")
}

pub fn required<T>(name: &str, value: Option<T>) -> Result<T, String> {
    value.ok_or_else(|| format!("{name} is missing"))
}
