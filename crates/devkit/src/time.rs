/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

mod calendar;

use core::ops::{Add, AddAssign, Sub, SubAssign};

pub use calendar::{DateTime, SystemTime, UtcOffset};
pub use core::time::Duration;

use crate::platform;

/// A point in time since boot, in microseconds.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Instant(u64);

impl Instant {
    pub fn now() -> Self {
        Self(platform::now())
    }

    pub fn elapsed(&self) -> Duration {
        Self::now().duration_since(*self)
    }

    /// Zero if `earlier` is later.
    pub fn duration_since(&self, earlier: Instant) -> Duration {
        self.checked_duration_since(earlier).unwrap_or(Duration::ZERO)
    }

    pub fn checked_duration_since(&self, earlier: Instant) -> Option<Duration> {
        self.0.checked_sub(earlier.0).map(duration)
    }

    /// Rounds `d` up to a microsecond.
    pub fn checked_add(&self, d: Duration) -> Option<Instant> {
        self.0.checked_add(micros(d)?).map(Self)
    }

    pub fn checked_sub(&self, d: Duration) -> Option<Instant> {
        self.0.checked_sub(micros(d)?).map(Self)
    }

    pub fn since_boot(&self) -> Duration {
        duration(self.0)
    }

    pub(crate) fn micros(&self) -> u64 {
        self.0
    }

    pub(crate) fn from_micros(micros: u64) -> Self {
        Self(micros)
    }
}

impl Add<Duration> for Instant {
    type Output = Instant;

    fn add(self, d: Duration) -> Instant {
        self.checked_add(d).expect("overflow when adding duration to instant")
    }
}

impl AddAssign<Duration> for Instant {
    fn add_assign(&mut self, d: Duration) {
        *self = *self + d;
    }
}

impl Sub<Duration> for Instant {
    type Output = Instant;

    fn sub(self, d: Duration) -> Instant {
        self.checked_sub(d).expect("overflow when subtracting duration from instant")
    }
}

impl SubAssign<Duration> for Instant {
    fn sub_assign(&mut self, d: Duration) {
        *self = *self - d;
    }
}

impl Sub for Instant {
    type Output = Duration;

    fn sub(self, earlier: Instant) -> Duration {
        self.duration_since(earlier)
    }
}

/// Rounded up, so that no wait is too short.
// Not with `as_nanos`: dividing 128 bits is slow, and inlined everywhere.
pub(crate) fn micros(d: Duration) -> Option<u64> {
    let part = d.subsec_nanos().div_ceil(1000);
    match d.as_secs() {
        // Fits into 32 bits.
        secs @ ..4_294 => Some((secs as u32 * 1_000_000 + part) as u64),
        secs => secs.checked_mul(1_000_000)?.checked_add(part as u64),
    }
}

/// `Duration::from_micros`, but faster for what fits into 32 bits.
fn duration(micros: u64) -> Duration {
    match u32::try_from(micros) {
        Ok(micros) => Duration::new((micros / 1_000_000) as u64, micros % 1_000_000 * 1000),
        Err(_) => Duration::from_micros(micros),
    }
}

/// `d` from now for the scheduler, for which the maximum is never.
pub(crate) fn deadline(d: Duration) -> u64 {
    Instant::now().checked_add(d).map_or(u64::MAX, |time| time.0)
}

/// Spins for at least `d`, from any context.
pub fn spin(d: Duration) {
    let start = Instant::now();
    while start.elapsed() <= d {
        core::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        let t = Instant(1_000);
        assert_eq!(t + Duration::from_nanos(1), Instant(1_001));
        assert_eq!(t + Duration::from_micros(5) - t, Duration::from_micros(5));
        assert_eq!(t - (t + Duration::from_micros(5)), Duration::ZERO);
        assert_eq!(t.checked_sub(Duration::from_millis(2)), None);
        assert_eq!(t.checked_add(Duration::MAX), None);
    }

    #[test]
    fn converts_durations() {
        let most = u64::MAX / 1_000_000;
        for secs in [0, 1, 4_292, 4_293, 4_294, 4_295, 1 << 32, most, most + 1, u64::MAX] {
            for nanos in [0, 1, 999, 1_000, 1_001, 967_295_000, 967_295_001, 999_999_000, 999_999_001, 999_999_999] {
                let d = Duration::new(secs, nanos);
                assert_eq!(micros(d), u64::try_from(d.as_nanos().div_ceil(1000)).ok(), "{d:?}");
            }
        }
        let max = u32::MAX as u64;
        for us in [0, 1, 999_999, 1_000_000, 1_000_001, max - 1, max, max + 1, u64::MAX] {
            assert_eq!(duration(us), Duration::from_micros(us));
        }
    }

    #[test]
    fn spins_for_at_least_the_duration() {
        let start = Instant::now();
        spin(Duration::from_micros(300));
        assert!(start.elapsed() >= Duration::from_micros(300));
    }
}
