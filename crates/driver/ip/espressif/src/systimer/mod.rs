/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Time from unit 0 of the SYSTIMER, which counts at 16 MHz, and alarms from its
 * comparators.
 */

pub mod regs;

use devkit::code;

const TICKS_PER_US_SHIFT: u32 = 4;
const MIN_DELAY_TICKS: u64 = 16;
/// The counter has 52 bits, which last for over 8000 years.
const COUNTER_MAX: u64 = (1 << 52) - 1;

#[derive(Clone, Copy)]
pub struct Systimer {
    regs: regs::Systimer,
}

impl Systimer {
    /// # Safety
    /// `address` must be that of the SYSTIMER, which the SoC clocks at 16 MHz.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::Systimer::new(address) } }
    }

    /// Makes unit 0 count.
    pub fn start(self) {
        self.regs.conf().modify(|w| w.set_timer_unit0_work_en(true));
    }

    /// Microseconds since unit 0 started counting.
    #[code(kernel)]
    pub fn now(self) -> u64 {
        self.ticks() >> TICKS_PER_US_SHIFT
    }

    /// Makes comparator `n`, of 0 to 2, compare with unit 0, once, and
    /// interrupt.
    pub fn init_alarm(self, n: usize) {
        self.regs.target_conf(n).write(|w| {
            w.set_target_period_mode(false);
            w.set_target_timer_unit_sel(false);
        });
        // TARGET0_WORK_EN is bit 24, TARGET1 bit 23 and TARGET2 bit 22.
        self.regs.conf().modify(|w| w.0 |= 1 << (24 - n));
        self.regs.int_ena().modify(|w| w.0 |= 1 << n);
    }

    /// Makes comparator `n` interrupt at `time` in microseconds, or as soon as
    /// it can.
    #[code(kernel)]
    pub fn set_alarm(self, n: usize, time: u64) {
        let mut target = time.min(COUNTER_MAX >> TICKS_PER_US_SHIFT) << TICKS_PER_US_SHIFT;
        // The comparator only fires when the count reaches the target, so one that
        // is passed before it is loaded would never fire.
        loop {
            self.regs.target_hi(n).write(|w| w.set_timer_target_hi((target >> 32) as u32));
            self.regs.target_lo(n).write(|w| w.set_timer_target_lo(target as u32));
            self.regs.comp_load(n).write(|w| w.set_timer_comp_load(true));
            let now = self.ticks();
            if target > now || self.regs.int_raw().read().0 & 1 << n != 0 {
                return;
            }
            target = now + MIN_DELAY_TICKS;
        }
    }

    /// Clears the interrupt of comparator `n`.
    #[code(kernel)]
    pub fn clear_alarm(self, n: usize) {
        self.regs.int_clr().write(|w| w.0 = 1 << n);
    }

    #[code(kernel)]
    fn ticks(self) -> u64 {
        // Another context may take a snapshot between reading the halves: the low
        // half is read again until it is the same. Without a new snapshot, as
        // cores that each took one again would keep spoiling each other's.
        self.regs.unit_op(0).write(|w| w.set_timer_unit_update(true));
        while !self.regs.unit_op(0).read().timer_unit_value_valid() {}
        let mut low = self.regs.unit_value_lo(0).read().timer_unit_value_lo();
        loop {
            let high = self.regs.unit_value_hi(0).read().timer_unit_value_hi();
            let again = self.regs.unit_value_lo(0).read().timer_unit_value_lo();
            if again == low {
                return (high as u64) << 32 | low as u64;
            }
            low = again;
        }
    }
}
