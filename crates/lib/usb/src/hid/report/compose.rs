/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Input reports from the keys that are held, wherever the descriptor has them.
 */

use alloc::vec;
use alloc::vec::Vec;

use devkit::device::input::page;

use super::{Field, ReportKind, Reports, Usage};

/// In place of all keys of an array when there are more than it has room for.
const ROLL_OVER: Usage = Usage::new(page::KEYBOARD, 0x01);

/// A key and the field that tells of it. Only that one does, as others of the
/// usage may be in a report that is not sent when the key is released.
pub(in crate::hid) type Held = (usize, Usage);

impl Field {
    /// Of the first value of a usage, in a field that is no array.
    fn index_of(&self, usage: Usage) -> Option<u16> {
        let is_in = usage.page == self.usage.page && (self.usage.id..=self.last).contains(&usage.id);
        is_in.then(|| usage.id - self.usage.id).filter(|&index| index < self.count)
    }

    /// Of an array, what selects a usage.
    fn selector(&self, usage: Usage) -> Option<i32> {
        let is_in = usage.page == self.usage.page && (self.usage.id..=self.last).contains(&usage.id);
        let value = is_in.then(|| self.min.saturating_add((usage.id - self.usage.id).into()))?;
        (value <= self.max).then_some(value)
    }

    fn is_key(&self, usage: Usage) -> bool {
        let has_it = match self.is_array {
            true => self.selector(usage).is_some(),
            false => self.size == 1 && !self.is_relative && self.index_of(usage).is_some(),
        };
        self.kind == ReportKind::Input && has_it
    }

    /// The usages of an array that do not follow each other are several fields.
    fn is_array_of(&self, other: &Field) -> bool {
        self.is_array && other.is_array && (self.kind, self.report, self.offset) == (other.kind, other.report, other.offset)
    }

    fn set(&self, report: &mut [u8], index: u16, value: i32) {
        let start = self.offset as usize + usize::from(index) * usize::from(self.size);
        for bit in 0..usize::from(self.size) {
            let at = start + bit;
            report[at / 8] |= ((value >> bit & 1) as u8) << (at % 8);
        }
    }
}

impl Reports {
    pub(in crate::hid) fn key(&self, usage: Usage) -> Option<Held> {
        self.fields().iter().position(|field| field.is_key(usage)).map(|at| (at, usage))
    }

    /// One that tells how far something went, in both directions.
    pub(in crate::hid) fn relative_axis(&self, usage: Usage) -> Option<&Field> {
        self.fields().iter().find(|field| {
            let is_axis = field.kind == ReportKind::Input && !field.is_array && field.is_relative;
            is_axis && field.min < 0 && field.max > 0 && field.index_of(usage).is_some()
        })
    }

    /// Whether each array of an input report has a value for no key.
    pub(in crate::hid) fn can_release(&self) -> bool {
        self.fields().iter().filter(|f| f.is_array && f.kind == ReportKind::Input).all(|f| self.nothing(f).is_some())
    }

    fn nothing(&self, array: &Field) -> Option<i32> {
        let runs = || self.fields().iter().filter(|field| field.is_array_of(array));
        let selects = |value: i32| {
            runs().any(|run| {
                let id = i64::from(run.usage.id) + i64::from(value) - i64::from(run.min);
                value <= run.max && id != 0 && (i64::from(run.usage.id)..=i64::from(run.last)).contains(&id)
            })
        };
        let largest = if array.min < 0 { (1i64 << (array.size - 1)) - 1 } else { (1i64 << array.size) - 1 };
        let past = i64::from(array.max) + 1;
        if !selects(0) { Some(0) } else { (past <= largest).then(|| past.try_into().ok())? }
    }

    /// The input report `id` with these keys held and axes moved, as far as it
    /// has them.
    pub(in crate::hid) fn compose(&self, id: u8, held: &[Held], axes: &[(Usage, i32)]) -> Vec<u8> {
        let mut bytes = vec![0; self.length(ReportKind::Input, id).unwrap_or(0)];
        let mut body = &mut bytes[..];
        if self.has_ids()
            && let Some((first, rest)) = body.split_first_mut()
        {
            *first = id;
            body = rest;
        }
        let fields = self.fields();
        for (at, field) in fields.iter().enumerate().filter(|(_, f)| (f.kind, f.report) == (ReportKind::Input, id)) {
            if field.is_array {
                if !fields[..at].iter().any(|before| before.is_array_of(field)) {
                    self.fill(field, held, body);
                }
                continue;
            }
            for (_, usage) in held.iter().filter(|(of, _)| *of == at) {
                field.index_of(*usage).into_iter().for_each(|index| field.set(body, index, 1));
            }
            for (usage, by) in axes {
                let index = field.index_of(*usage).filter(|_| field.is_relative);
                index.into_iter().for_each(|index| field.set(body, index, *by));
            }
        }
        bytes
    }

    fn fill(&self, array: &Field, held: &[Held], body: &mut [u8]) {
        let fields = self.fields();
        let selectors = held.iter().filter(|(of, _)| fields[*of].is_array_of(array));
        let mut values: Vec<_> = selectors.filter_map(|(of, usage)| fields[*of].selector(*usage)).collect();
        let count = usize::from(array.count);
        if values.len() > count {
            let roll_over = fields.iter().filter(|f| f.is_array_of(array)).find_map(|f| f.selector(ROLL_OVER));
            if let Some(value) = roll_over {
                values = vec![value; count];
            }
        }
        values.resize(count, self.nothing(array).unwrap_or(0));
        values.iter().zip(0..).for_each(|(value, index)| array.set(body, index, *value));
    }
}
