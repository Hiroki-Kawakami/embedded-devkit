/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What of each PIO is taken: state machines, instruction memory, IRQ flags
 * and interrupt lines.
 */

use super::program::{Body, MAX_LEN, NONE};

pub(crate) const MAX_PIOS: usize = 3;
pub(crate) const SMS: usize = 4;
const FLAGS: usize = 8;
/// Each name has a flag of its own.
const MAX_NAMES: usize = FLAGS;

#[derive(Clone, Copy)]
pub(crate) struct Loaded {
    pub users: u8,
    pub offset: u8,
    len: u8,
    origin: u8,
    names: u8,
    public: u8,
    rel: u8,
    /// The flag of each name.
    pub map: [u8; FLAGS],
    fixed: u8,
}

const FREE: Loaded = Loaded { users: 0, offset: 0, len: 0, origin: NONE, names: 0, public: 0, rel: 0, map: [0; FLAGS], fixed: 0 };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Line {
    pub users: u8,
    pub core: u32,
    pub priority: u32,
}

/// The flags that the programs of a group, which share their names, have
/// been given so far.
pub(crate) struct GroupNames {
    names: [(&'static str, u8, bool); MAX_NAMES],
    count: usize,
}

impl GroupNames {
    pub const fn new() -> Self {
        Self { names: [("", 0, false); MAX_NAMES], count: 0 }
    }

    fn get(&self, name: &str) -> Option<(u8, bool)> {
        self.names[..self.count].iter().find(|(n, _, _)| *n == name).map(|&(_, flag, rel)| (flag, rel))
    }

    fn add(&mut self, name: &'static str, flag: u8, rel: bool) {
        if self.get(name).is_none() && self.count < MAX_NAMES {
            self.names[self.count] = (name, flag, rel);
            self.count += 1;
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct BlockState {
    /// Out of reset since the first claim.
    pub ready: bool,
    pub sms: u8,
    pub memory: u32,
    /// The instructions of the programs, as assembled.
    shadow: [u16; MAX_LEN],
    shadow_names: [u8; MAX_LEN],
    pub loaded: [Loaded; MAX_LEN],
    /// Flags that names have.
    names: u8,
    /// The programs that use each flag by number.
    fixed: [u8; FLAGS],
    pub gpiobase: u8,
    pub lines: [Line; 2],
}

impl BlockState {
    pub const NEW: Self = Self {
        ready: false,
        sms: 0,
        memory: 0,
        shadow: [0; MAX_LEN],
        shadow_names: [NONE; MAX_LEN],
        loaded: [FREE; MAX_LEN],
        names: 0,
        fixed: [0; FLAGS],
        gpiobase: 0,
        lines: [Line { users: 0, core: 0, priority: 0 }; 2],
    };

    pub fn free_sms(&self) -> usize {
        SMS - self.sms.count_ones() as usize
    }

    pub fn take_sm(&mut self) -> Option<u8> {
        let sm = (0..SMS as u8).find(|sm| self.sms & 1 << sm == 0)?;
        self.sms |= 1 << sm;
        Some(sm)
    }

    pub fn free_sm(&mut self, sm: u8) {
        self.sms &= !(1 << sm);
    }

    /// The line that interrupts `core` at `priority`, shared with others that
    /// do, or a free one.
    pub fn take_line(&mut self, core: u32, priority: u32) -> Option<u8> {
        let same = |l: &Line| l.users > 0 && l.core == core && l.priority == priority;
        let line = (0..2).find(|&l| same(&self.lines[l])).or_else(|| (0..2).find(|&l| self.lines[l].users == 0))?;
        self.lines[line] = Line { users: self.lines[line].users + 1, core, priority };
        Some(line as u8)
    }

    /// Whether nothing uses it any more.
    pub fn free_line(&mut self, line: u8) -> bool {
        let line = &mut self.lines[line as usize];
        line.users -= 1;
        line.users == 0
    }

    /// Loads `body`, or shares a copy of it that gives its names the flags
    /// that `group` has for them. `public_flags` are those that the system
    /// can be interrupted by. Returns the entry in `loaded`.
    pub fn load(&mut self, body: &Body, group: &mut GroupNames, public_flags: u8) -> Option<usize> {
        if let Some(i) = self.find(body, group) {
            self.loaded[i].users += 1;
            for (k, name) in body.irqs.iter().enumerate() {
                group.add(name.name, self.loaded[i].map[k], name.rel);
            }
            return Some(i);
        }
        let entry = self.loaded.iter().position(|l| l.users == 0)?;
        let len = body.len;
        let offset = self.place(len, body.origin)?;
        let mut map = [0; FLAGS];
        let mut names = self.names;
        let taken_by_numbers = self.fixed.iter().enumerate().fold(body.fixed_irqs, |m, (f, &n)| if n > 0 { m | 1 << f } else { m });
        for (k, name) in body.irqs.iter().enumerate() {
            let flag = match group.get(name.name) {
                Some((flag, rel)) if rel == name.rel => flag,
                Some(_) => return None,
                None => {
                    let flag = assign(names | taken_by_numbers, name.rel, name.public, public_flags)?;
                    names |= if name.rel { 0xf << flag } else { 1 << flag };
                    flag
                }
            };
            map[k] = flag;
        }
        for (k, name) in body.irqs.iter().enumerate() {
            group.add(name.name, map[k], name.rel);
        }
        self.names = names;
        for (flag, users) in self.fixed.iter_mut().enumerate() {
            if body.fixed_irqs & 1 << flag != 0 {
                *users += 1;
            }
        }
        let mask = span(len, offset);
        self.memory |= mask;
        for i in 0..len as usize {
            self.shadow[offset as usize + i] = body.code[i];
            self.shadow_names[offset as usize + i] = body.irq_names[i];
        }
        let bits = |f: fn(&super::program::IrqName) -> bool| {
            body.irqs.iter().enumerate().fold(0u8, |m, (k, n)| if f(n) { m | 1 << k } else { m })
        };
        self.loaded[entry] = Loaded {
            users: 1,
            offset,
            len,
            origin: body.origin,
            names: body.irqs.len() as u8,
            public: bits(|n| n.public),
            rel: bits(|n| n.rel),
            map,
            fixed: body.fixed_irqs,
        };
        Some(entry)
    }

    pub fn unload(&mut self, entry: usize) {
        let loaded = &mut self.loaded[entry];
        loaded.users -= 1;
        if loaded.users > 0 {
            return;
        }
        self.memory &= !span(loaded.len, loaded.offset);
        for k in 0..loaded.names as usize {
            let flag = loaded.map[k];
            self.names &= !if loaded.rel & 1 << k != 0 { 0xf << flag } else { 1 << flag };
        }
        for (flag, users) in self.fixed.iter_mut().enumerate() {
            if loaded.fixed & 1 << flag != 0 {
                *users -= 1;
            }
        }
    }

    fn find(&self, body: &Body, group: &GroupNames) -> Option<usize> {
        let len = body.len as usize;
        self.loaded.iter().position(|l| {
            let at = l.offset as usize;
            l.users > 0
                && l.len as usize == len
                && l.origin == body.origin
                && self.shadow[at..at + len] == body.code[..len]
                && self.shadow_names[at..at + len] == body.irq_names[..len]
                && l.names as usize == body.irqs.len()
                && body.irqs.iter().enumerate().all(|(k, n)| (l.public & 1 << k != 0) == n.public)
                && body.irqs.iter().enumerate().all(|(k, n)| (l.rel & 1 << k != 0) == n.rel)
                && body.irqs.iter().enumerate().all(|(k, n)| group.get(n.name).is_none_or(|(flag, _)| flag == l.map[k]))
        })
    }

    /// At `origin`, or in the smallest gap that fits, at its end; of gaps of
    /// the same size, the highest.
    fn place(&self, len: u8, origin: u8) -> Option<u8> {
        if origin != NONE {
            let fits = origin as usize + len as usize <= MAX_LEN && self.memory & span(len, origin) == 0;
            return fits.then_some(origin);
        }
        let mut best: Option<(u8, u8)> = None;
        let mut start = 0;
        while start < MAX_LEN {
            if self.memory & 1 << start != 0 {
                start += 1;
                continue;
            }
            let mut end = start;
            while end < MAX_LEN && self.memory & 1 << end == 0 {
                end += 1;
            }
            let size = (end - start) as u8;
            if size >= len && best.is_none_or(|(_, s)| size <= s) {
                best = Some((end as u8 - len, size));
            }
            start = end;
        }
        best.map(|(offset, _)| offset)
    }
}

const fn span(len: u8, offset: u8) -> u32 {
    (((1u64 << len) - 1) << offset) as u32
}

/// A flag that `taken` leaves, or the first of four for `rel`. Public ones
/// are from the lowest of `public_flags`, others from the highest flags.
fn assign(taken: u8, rel: bool, public: bool, public_flags: u8) -> Option<u8> {
    let allowed = if public { public_flags } else { 0xff };
    if rel {
        let quads: [u8; 2] = if public { [0, 4] } else { [4, 0] };
        return quads.into_iter().find(|&q| (taken >> q) & 0xf == 0 && (allowed >> q) & 0xf == 0xf);
    }
    let free = |f: &u8| taken & 1 << f == 0 && allowed & 1 << f != 0;
    if public { (0..FLAGS as u8).find(free) } else { (0..FLAGS as u8).rev().find(free) }
}
