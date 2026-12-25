/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Physical memory protection, with Smepmp's rule locking bypass. Harts are
 * always in machine mode, which only locked entries apply to.
 */

pub const ENTRIES: usize = 16;

const READ: u8 = 1 << 0;
const WRITE: u8 = 1 << 1;
const EXECUTE: u8 = 1 << 2;
const MODE: u8 = 3 << 3;
const TOR: u8 = 1 << 3;
const NA4: u8 = 2 << 3;
const NAPOT: u8 = 3 << 3;
const LOCKED: u8 = 1 << 7;
/// `mseccfg.RLB`.
const RULE_LOCKING_BYPASS: u32 = 1 << 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Access {
    Read,
    Write,
    Execute,
}

#[derive(Default)]
pub struct Pmp {
    config: [u8; ENTRIES],
    address: [u32; ENTRIES],
    security: u32,
    /// The first address and the one after the last.
    watched: Option<(u64, u64)>,
    /// From the first address that is watched or that an entry applies to on,
    /// and how many bytes. What is outside needs no check.
    start: u32,
    len: u32,
}

impl Pmp {
    /// Whether `allows` has to be asked about an aligned access to `address`.
    #[inline(always)]
    pub fn applies(&self, address: u32) -> bool {
        address.wrapping_sub(self.start) < self.len
    }

    /// Makes `applies` true for more than the entries need, to have accesses
    /// checked for something else, too.
    pub fn watch(&mut self, range: Option<(u64, u64)>) {
        self.watched = range;
        self.update();
    }

    pub fn config(&self, register: usize) -> u32 {
        u32::from_le_bytes(self.config[register * 4..][..4].try_into().unwrap())
    }

    pub fn set_config(&mut self, register: usize, value: u32) {
        for (i, new) in value.to_le_bytes().into_iter().enumerate() {
            let entry = register * 4 + i;
            // Writing without reading is reserved.
            if !self.is_locked(entry) && new & (READ | WRITE) != WRITE {
                self.config[entry] = new & (LOCKED | MODE | READ | WRITE | EXECUTE);
            }
        }
        self.update();
    }

    pub fn address(&self, entry: usize) -> u32 {
        self.address[entry]
    }

    pub fn set_address(&mut self, entry: usize, value: u32) {
        let bounds_locked = entry + 1 < ENTRIES && self.is_locked(entry + 1) && self.config[entry + 1] & MODE == TOR;
        if !self.is_locked(entry) && !bounds_locked {
            self.address[entry] = value;
            self.update();
        }
    }

    pub fn security(&self) -> u32 {
        self.security
    }

    pub fn set_security(&mut self, value: u32) {
        let bypass = value & RULE_LOCKING_BYPASS;
        // Once it is off, it stays off as long as something is locked.
        if bypass == 0 || self.security & RULE_LOCKING_BYPASS != 0 || self.config.iter().all(|c| c & LOCKED == 0) {
            self.security = bypass;
        }
    }

    fn is_locked(&self, entry: usize) -> bool {
        self.config[entry] & LOCKED != 0 && self.security & RULE_LOCKING_BYPASS == 0
    }

    /// The first address and the one after the last, which may be 2^34.
    fn range(&self, entry: usize) -> Option<(u64, u64)> {
        let address = u64::from(self.address[entry]);
        match self.config[entry] & MODE {
            TOR => {
                let start = if entry == 0 { 0 } else { u64::from(self.address[entry - 1]) };
                (start < address).then_some((start << 2, address << 2))
            }
            NA4 => Some((address << 2, (address << 2) + 4)),
            NAPOT => {
                let ones = address.trailing_ones();
                let start = (address & !((1 << ones) - 1)) << 2;
                Some((start, start + (8 << ones)))
            }
            _ => None,
        }
    }

    fn update(&mut self) {
        let entries = (0..ENTRIES).filter(|&e| self.config[e] & LOCKED != 0);
        let ranges = entries.filter_map(|e| self.range(e)).chain(self.watched);
        let (start, end) = ranges.fold((u64::MAX, 0), |(start, end), r| (start.min(r.0), end.max(r.1)));
        let end = end.min(1 << 32);
        if start < end {
            self.start = start as u32;
            self.len = (end - start).min(u64::from(u32::MAX)) as u32;
        } else {
            (self.start, self.len) = (0, 0);
        }
    }

    /// Of an access of up to 4 bytes that is aligned.
    pub fn allows(&self, address: u32, access: Access) -> bool {
        let address = u64::from(address);
        for entry in 0..ENTRIES {
            if self.range(entry).is_some_and(|(start, end)| start <= address && address < end) {
                let needed = match access {
                    Access::Read => READ,
                    Access::Write => WRITE,
                    Access::Execute => EXECUTE,
                };
                return self.config[entry] & LOCKED == 0 || self.config[entry] & needed != 0;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locked_entry_guards_its_range() {
        let mut pmp = Pmp::default();
        pmp.set_security(RULE_LOCKING_BYPASS);
        pmp.set_address(0, 0x8000_0040 >> 2 | 3);
        pmp.set_config(0, u32::from(LOCKED | NAPOT));
        let hit = |pmp: &Pmp, a| pmp.applies(a) && !pmp.allows(a, Access::Write);
        assert_eq!([0x8000_003c, 0x8000_0040, 0x8000_005c, 0x8000_0060].map(|a| hit(&pmp, a)), [false, true, true, false]);
        // Changes although it is locked.
        pmp.set_config(0, u32::from(LOCKED));
        assert!(!hit(&pmp, 0x8000_0040));
    }

    #[test]
    fn a_lock_holds_without_the_bypass() {
        let mut pmp = Pmp::default();
        pmp.set_config(0, u32::from(LOCKED | READ | NAPOT));
        pmp.set_config(0, 0);
        pmp.set_address(0, 0x1234);
        pmp.set_security(RULE_LOCKING_BYPASS);
        assert_eq!((pmp.config(0), pmp.address(0), pmp.security()), (u32::from(LOCKED | READ | NAPOT), 0, 0));
        assert!(pmp.allows(0, Access::Read) && !pmp.allows(0, Access::Write));
    }

    #[test]
    fn unlocked_entries_do_not_apply() {
        let mut pmp = Pmp::default();
        pmp.set_address(0, !0);
        pmp.set_config(0, u32::from(TOR));
        assert!(!pmp.applies(0x1000) && pmp.allows(0x1000, Access::Write));
    }
}
