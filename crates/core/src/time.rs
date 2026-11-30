/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ops::{Add, AddAssign, Sub, SubAssign};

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
        self.0.checked_sub(earlier.0).map(Duration::from_micros)
    }

    /// Rounds `d` up to a microsecond.
    pub fn checked_add(&self, d: Duration) -> Option<Instant> {
        self.0.checked_add(micros(d)?).map(Self)
    }

    pub fn checked_sub(&self, d: Duration) -> Option<Instant> {
        self.0.checked_sub(micros(d)?).map(Self)
    }

    pub fn since_boot(&self) -> Duration {
        Duration::from_micros(self.0)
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
fn micros(d: Duration) -> Option<u64> {
    u64::try_from(d.as_nanos().div_ceil(1000)).ok()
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
    fn spins_for_at_least_the_duration() {
        let start = Instant::now();
        spin(Duration::from_micros(300));
        assert!(start.elapsed() >= Duration::from_micros(300));
    }
}
