/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Report descriptors, of chapter 6.2.2 of the HID 1.11 specification, and the
 * values in the reports they describe.
 */

pub(super) mod compose;

use alloc::vec::Vec;

pub use devkit::device::input::Usage;

const MAIN_INPUT: u8 = 0x80;
const MAIN_OUTPUT: u8 = 0x90;
const MAIN_FEATURE: u8 = 0xb0;
const MAIN_COLLECTION: u8 = 0xa0;
const MAIN_END_COLLECTION: u8 = 0xc0;
const GLOBAL_USAGE_PAGE: u8 = 0x04;
const GLOBAL_LOGICAL_MIN: u8 = 0x14;
const GLOBAL_LOGICAL_MAX: u8 = 0x24;
const GLOBAL_REPORT_SIZE: u8 = 0x74;
const GLOBAL_REPORT_ID: u8 = 0x84;
const GLOBAL_REPORT_COUNT: u8 = 0x94;
const GLOBAL_PUSH: u8 = 0xa4;
const GLOBAL_POP: u8 = 0xb4;
const LOCAL_USAGE: u8 = 0x08;
const LOCAL_USAGE_MIN: u8 = 0x18;
const LOCAL_USAGE_MAX: u8 = 0x28;
const TYPE_MASK: u8 = 0x0c;
const TYPE_MAIN: u8 = 0x00;
const LONG_ITEM: u8 = 0xfe;

const FLAG_CONSTANT: u32 = 1 << 0;
const FLAG_VARIABLE: u32 = 1 << 1;
const FLAG_RELATIVE: u32 = 1 << 2;

const COLLECTION_APPLICATION: u32 = 1;
/// Of the reports, which a wrong descriptor could have without bounds.
const MAX_BITS: u32 = 8 * u16::MAX as u32;
const MAX_PUSHED: usize = 16;

/// The numbers are those of the requests.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportKind {
    Input = 1,
    Output = 2,
    Feature = 3,
}

/// Values of a report that have usages in a row. What pads a report has none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Field {
    pub kind: ReportKind,
    /// The ID of the report, or 0 if the reports of the device have none.
    pub report: u8,
    /// Which of the `applications` it is in.
    pub application: u8,
    /// Each value is one of the usages that are on, by its distance from
    /// `min`. Otherwise each value is that of a usage.
    pub is_array: bool,
    pub is_relative: bool,
    /// Of the first value, in bits, after the ID.
    pub offset: u32,
    /// Of each value, in bits, up to 32.
    pub size: u8,
    pub count: u16,
    /// The logical extent. A value outside is none.
    pub min: i32,
    pub max: i32,
    pub usage: Usage,
    /// The ID of the last one, which any further values have as well.
    pub last: u16,
}

impl Field {
    /// Of the value `index` of a field that is no array.
    pub fn usage_at(&self, index: u16) -> Usage {
        Usage { id: self.usage.id.saturating_add(index).min(self.last), ..self.usage }
    }

    /// The usages that are on, of an array. `report` is what follows the ID.
    pub fn selected<'a>(&'a self, report: &'a [u8]) -> impl Iterator<Item = Usage> + 'a {
        self.values(report).filter_map(|value| {
            let id = u32::from(self.usage.id) + u32::try_from(i64::from(value) - i64::from(self.min)).ok()?;
            let id = u16::try_from(id).ok().filter(|&id| value <= self.max && id <= self.last)?;
            Some(Usage { id, ..self.usage })
        })
    }

    /// `report` is what follows the ID. There are fewer if it is short.
    pub fn values<'a>(&'a self, report: &'a [u8]) -> impl Iterator<Item = i32> + 'a {
        (0..u32::from(self.count)).map_while(|index| self.value(report, self.offset + index * u32::from(self.size)))
    }

    fn value(&self, report: &[u8], offset: u32) -> Option<i32> {
        let (first, shift) = (offset as usize / 8, offset % 8);
        let bytes = report.get(first..(offset + u32::from(self.size)).div_ceil(8) as usize)?;
        let raw = bytes.iter().rev().fold(0, |value, &byte| value << 8 | u64::from(byte)) >> shift;
        let unused = 32 - u32::from(self.size);
        let raw = (raw as u32) << unused;
        Some(if self.min < 0 { raw as i32 >> unused } else { i32::try_from(raw >> unused).unwrap_or(i32::MAX) })
    }
}

/// What a report descriptor says.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Reports {
    applications: Vec<Usage>,
    fields: Vec<Field>,
    lengths: Vec<(ReportKind, u8, u32)>,
    has_ids: bool,
}

impl Reports {
    /// `None` if it is malformed.
    pub fn parse(descriptor: &[u8]) -> Option<Self> {
        Parser::default().parse(descriptor)
    }

    /// What the device is, by the usages of its outermost collections: more
    /// than one if it is several devices at once.
    pub fn applications(&self) -> &[Usage] {
        &self.applications
    }

    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    /// Whether each report starts with its ID.
    pub fn has_ids(&self) -> bool {
        self.has_ids
    }

    /// In bytes, with the ID if there are any. `None` if there is no such
    /// report.
    pub fn length(&self, kind: ReportKind, id: u8) -> Option<usize> {
        self.lengths.iter().find(|(k, i, _)| (*k, *i) == (kind, id)).map(|(_, _, bits)| self.bytes(*bits))
    }

    /// Of the longest report, or 0 if there is none.
    pub fn max_length(&self, kind: ReportKind) -> usize {
        self.lengths.iter().filter(|(k, ..)| *k == kind).map(|(_, _, bits)| self.bytes(*bits)).max().unwrap_or(0)
    }

    fn bytes(&self, bits: u32) -> usize {
        bits.div_ceil(8) as usize + usize::from(self.has_ids)
    }

    /// The ID of a report, which is 0 if they have none, and what follows it.
    pub fn split<'a>(&self, report: &'a [u8]) -> Option<(u8, &'a [u8])> {
        if self.has_ids { report.split_first().map(|(id, rest)| (*id, rest)) } else { Some((0, report)) }
    }
}

#[derive(Clone, Copy, Default)]
struct Globals {
    page: u16,
    min: i32,
    /// As it is and as unsigned, since that depends on `min`.
    max: (i32, i32),
    size: u32,
    count: u32,
    report: u8,
}

/// The page is that of the main item, unless the usage has its own.
#[derive(Clone, Copy)]
struct Local {
    page: Option<u16>,
    first: u16,
    last: u16,
}

#[derive(Default)]
struct Parser {
    reports: Reports,
    globals: Globals,
    pushed: Vec<Globals>,
    usages: Vec<Local>,
    usage_min: Option<(Option<u16>, u16)>,
    depth: u32,
    application: Option<u8>,
}

impl Parser {
    fn parse(mut self, mut rest: &[u8]) -> Option<Reports> {
        while let [prefix, after @ ..] = rest {
            if *prefix == LONG_ITEM {
                rest = after.get(2 + usize::from(*after.first()?)..)?;
                continue;
            }
            let len = [0, 1, 2, 4][usize::from(prefix & 3)];
            let (data, after) = after.split_at_checked(len)?;
            self.item(prefix & !3, data)?;
            rest = after;
        }
        (self.depth == 0).then_some(self.reports)
    }

    fn item(&mut self, item: u8, data: &[u8]) -> Option<()> {
        let unsigned = data.iter().rev().fold(0, |value, &byte| value << 8 | u32::from(byte));
        let unused = 32 - 8 * data.len() as u32;
        let signed = unsigned.checked_shl(unused).map_or(0, |value| value as i32 >> unused);
        let own_page = (data.len() == 4).then_some((unsigned >> 16) as u16);
        let globals = &mut self.globals;
        match item {
            MAIN_INPUT => self.field(ReportKind::Input, unsigned)?,
            MAIN_OUTPUT => self.field(ReportKind::Output, unsigned)?,
            MAIN_FEATURE => self.field(ReportKind::Feature, unsigned)?,
            MAIN_COLLECTION => {
                if self.depth == 0 && unsigned == COLLECTION_APPLICATION {
                    let usage = self.usages.first().map_or(Usage::new(0, 0), |usage| self.usage(usage));
                    self.application = Some(self.reports.applications.len().try_into().ok()?);
                    self.reports.applications.push(usage);
                }
                self.depth += 1;
            }
            MAIN_END_COLLECTION => {
                self.depth = self.depth.checked_sub(1)?;
                if self.depth == 0 {
                    self.application = None;
                }
            }
            GLOBAL_USAGE_PAGE => globals.page = unsigned as u16,
            GLOBAL_LOGICAL_MIN => globals.min = signed,
            GLOBAL_LOGICAL_MAX => globals.max = (signed, unsigned.try_into().unwrap_or(i32::MAX)),
            GLOBAL_REPORT_SIZE => globals.size = unsigned,
            GLOBAL_REPORT_COUNT => globals.count = unsigned,
            GLOBAL_REPORT_ID => {
                globals.report = u8::try_from(unsigned).ok().filter(|&id| id != 0)?;
                self.reports.has_ids = true;
            }
            GLOBAL_PUSH => {
                if self.pushed.len() == MAX_PUSHED {
                    return None;
                }
                self.pushed.push(*globals);
            }
            GLOBAL_POP => *globals = self.pushed.pop()?,
            LOCAL_USAGE => self.usages.push(Local { page: own_page, first: unsigned as u16, last: unsigned as u16 }),
            LOCAL_USAGE_MIN => self.usage_min = Some((own_page, unsigned as u16)),
            LOCAL_USAGE_MAX => {
                let (page, first) = self.usage_min.take()?;
                let last = unsigned as u16;
                if first > last {
                    return None;
                }
                self.usages.push(Local { page: page.or(own_page), first, last });
            }
            _ => {}
        }
        if item & TYPE_MASK == TYPE_MAIN {
            self.usages.clear();
            self.usage_min = None;
        }
        Some(())
    }

    fn usage(&self, usage: &Local) -> Usage {
        Usage::new(usage.page.unwrap_or(self.globals.page), usage.first)
    }

    fn field(&mut self, kind: ReportKind, flags: u32) -> Option<()> {
        let Globals { size, count, report, min, .. } = self.globals;
        let max = if min < 0 { self.globals.max.0 } else { self.globals.max.1 };
        let bits = size.checked_mul(count)?;
        let lengths = &mut self.reports.lengths;
        let at = lengths.iter().position(|(k, id, _)| (*k, *id) == (kind, report)).unwrap_or_else(|| {
            lengths.push((kind, report, 0));
            lengths.len() - 1
        });
        let offset = lengths[at].2;
        let end = offset.checked_add(bits).filter(|&end| end <= MAX_BITS)?;
        lengths[at].2 = end;

        let Some(application) = self.application else { return Some(()) };
        if flags & FLAG_CONSTANT != 0 || !(1..=32).contains(&size) || count == 0 {
            return Some(());
        }
        let mut field = Field {
            kind,
            report,
            application,
            is_array: flags & FLAG_VARIABLE == 0,
            is_relative: flags & FLAG_RELATIVE != 0,
            offset,
            size: size as u8,
            count: count.try_into().ok()?,
            min,
            max,
            usage: Usage::new(0, 0),
            last: 0,
        };
        let mut left = count;
        let mut runs = self.runs().into_iter().peekable();
        while let Some(run) = runs.next() {
            field.usage = self.usage(&run);
            field.last = run.last;
            let usages = u32::from(run.last - run.first) + 1;
            if field.is_array {
                self.reports.fields.push(field);
                field.min = field.min.saturating_add_unsigned(usages);
                continue;
            }
            let values = if runs.peek().is_some() { usages.min(left) } else { left };
            if values == 0 {
                break;
            }
            field.count = values as u16;
            self.reports.fields.push(field);
            field.offset += values * size;
            left -= values;
        }
        Some(())
    }

    /// The usages, those that follow each other as one.
    fn runs(&self) -> Vec<Local> {
        let mut runs: Vec<Local> = Vec::new();
        for usage in &self.usages {
            match runs.last_mut() {
                Some(run) if run.page == usage.page && run.last.checked_add(1) == Some(usage.first) => {
                    run.last = usage.last;
                }
                _ => runs.push(*usage),
            }
        }
        runs
    }
}

#[cfg(test)]
mod tests;
