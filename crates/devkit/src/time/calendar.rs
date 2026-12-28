/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The time of day, once something has set it, and its dates.
 */

use core::ops::{Add, AddAssign, Sub, SubAssign};
use core::sync::atomic::{AtomicI32, Ordering};

use super::{Duration, Instant, micros};
use crate::sync::Spinlock;

const SECOND: i64 = 1_000_000;
const DAY: i64 = 86_400;
/// The seconds of the dates that a `DateTime` can have.
const FIRST: i64 = days(0, 1, 1) as i64 * DAY;
const LAST: i64 = days(u16::MAX as i32 + 1, 1, 1) as i64 * DAY - 1;

/// The system time at boot, in microseconds, or `None` until it is set.
static BOOT: Spinlock<Option<i64>> = Spinlock::new(None);
static LOCAL: AtomicI32 = AtomicI32::new(0);

/// A point in time in UTC, in microseconds since 1970. It has no leap seconds.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SystemTime(i64);

impl SystemTime {
    /// `None` until `set`. From any context.
    pub fn now() -> Option<Self> {
        let boot = BOOT.with(|boot| *boot)?;
        Some(Self(boot.saturating_add(Instant::now().micros() as i64)))
    }

    /// From any context. `Instant`, and what waits, do not change.
    pub fn set(time: Self) {
        let boot = time.0.saturating_sub(Instant::now().micros() as i64);
        BOOT.with(|b| *b = Some(boot));
    }

    pub const fn from_unix(seconds: i64) -> Self {
        Self(seconds.saturating_mul(SECOND))
    }

    pub const fn unix_seconds(self) -> i64 {
        self.0.div_euclid(SECOND)
    }

    /// The first or last one there is if the year is not from 0 to 65535.
    pub fn date_time(self, offset: UtcOffset) -> DateTime {
        let seconds = (self.unix_seconds() + offset.seconds()).clamp(FIRST, LAST);
        let (year, month, day) = date(seconds.div_euclid(DAY) as i32);
        let rest = seconds.rem_euclid(DAY) as u32;
        DateTime {
            year,
            month,
            day,
            hour: (rest / 3600) as u8,
            minute: (rest / 60 % 60) as u8,
            second: (rest % 60) as u8,
        }
    }

    /// Rounds `d` up to a microsecond.
    pub fn checked_add(self, d: Duration) -> Option<Self> {
        self.0.checked_add_unsigned(micros(d)?).map(Self)
    }

    pub fn checked_sub(self, d: Duration) -> Option<Self> {
        self.0.checked_sub_unsigned(micros(d)?).map(Self)
    }
}

impl Add<Duration> for SystemTime {
    type Output = SystemTime;

    fn add(self, d: Duration) -> SystemTime {
        self.checked_add(d).expect("overflow when adding duration to system time")
    }
}

impl AddAssign<Duration> for SystemTime {
    fn add_assign(&mut self, d: Duration) {
        *self = *self + d;
    }
}

impl Sub<Duration> for SystemTime {
    type Output = SystemTime;

    fn sub(self, d: Duration) -> SystemTime {
        self.checked_sub(d).expect("overflow when subtracting duration from system time")
    }
}

impl SubAssign<Duration> for SystemTime {
    fn sub_assign(&mut self, d: Duration) {
        *self = *self - d;
    }
}

/// How far the clocks of a place are ahead of UTC.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct UtcOffset(i32);

impl UtcOffset {
    pub const UTC: Self = Self(0);
    const MAX: i32 = 14 * 60;

    /// Positive to the east. `None` if it is more than 14 hours.
    pub const fn from_minutes(minutes: i32) -> Option<Self> {
        if minutes < -Self::MAX || minutes > Self::MAX { None } else { Some(Self(minutes)) }
    }

    pub const fn minutes(self) -> i32 {
        self.0
    }

    /// That of the device's place, UTC until `set_local`. From any context.
    pub fn local() -> Self {
        Self(LOCAL.load(Ordering::Relaxed))
    }

    /// From any context.
    pub fn set_local(offset: Self) {
        LOCAL.store(offset.0, Ordering::Relaxed);
    }

    fn seconds(self) -> i64 {
        i64::from(self.0) * 60
    }
}

/// What a calendar and a clock show, wherever they are.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct DateTime {
    pub year: u16,
    /// From 1.
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl DateTime {
    /// When clocks that are `offset` ahead of UTC show it. `None` if there is
    /// no such date or time.
    pub fn to_system_time(self, offset: UtcOffset) -> Option<SystemTime> {
        if !self.exists() {
            return None;
        }
        let time = u32::from(self.hour) * 3600 + u32::from(self.minute) * 60 + u32::from(self.second);
        Some(SystemTime::from_unix(i64::from(self.days()) * DAY + i64::from(time) - offset.seconds()))
    }

    /// From 0 for Sunday to 6 for Saturday.
    pub fn weekday(self) -> u8 {
        (self.days() + 4).rem_euclid(7) as u8
    }

    fn exists(self) -> bool {
        (1..=12).contains(&self.month)
            && (1..=days_in_month(self.year, self.month)).contains(&self.day)
            && self.hour < 24
            && self.minute < 60
            && self.second < 60
    }

    fn days(self) -> i32 {
        days(self.year.into(), self.month.into(), self.day.into())
    }
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

const DAYS_IN_400_YEARS: i32 = 146_097;
/// From March 1 of the year 0 to 1970.
const DAYS_TO_1970: i32 = 719_468;

/// Since 1970. The years within begin in March, so that the leap day is the
/// last of one.
const fn days(year: i32, month: i32, day: i32) -> i32 {
    let year = if month <= 2 { year - 1 } else { year };
    let (era, year) = (year.div_euclid(400), year.rem_euclid(400));
    let day = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * DAYS_IN_400_YEARS + year * 365 + year / 4 - year / 100 + day - DAYS_TO_1970
}

/// The year, month and day of `days`, from `FIRST` to `LAST`.
fn date(days: i32) -> (u16, u8, u8) {
    let days = days + DAYS_TO_1970;
    let (era, day) = (days.div_euclid(DAYS_IN_400_YEARS), days.rem_euclid(DAYS_IN_400_YEARS));
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = era * 400 + year + if month <= 2 { 1 } else { 0 };
    (year as u16, month as u8, day as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> DateTime {
        DateTime { year, month, day, hour, minute, second }
    }

    fn offset(minutes: i32) -> UtcOffset {
        UtcOffset::from_minutes(minutes).unwrap()
    }

    #[test]
    fn known_dates() {
        for (seconds, expected, weekday) in [
            (0, at(1970, 1, 1, 0, 0, 0), 4),
            (-1, at(1969, 12, 31, 23, 59, 59), 3),
            (951_782_400, at(2000, 2, 29, 0, 0, 0), 2),
            (2_147_483_648, at(2038, 1, 19, 3, 14, 8), 2),
            (4_107_542_399, at(2100, 2, 28, 23, 59, 59), 0),
            (4_107_542_400, at(2100, 3, 1, 0, 0, 0), 1),
        ] {
            let time = SystemTime::from_unix(seconds);
            assert_eq!(time.date_time(UtcOffset::UTC), expected);
            assert_eq!(expected.to_system_time(UtcOffset::UTC), Some(time));
            assert_eq!(expected.weekday(), weekday, "{expected:?}");
        }
    }

    #[test]
    fn every_day_follows_the_one_before() {
        let mut days = (FIRST / DAY) as i32;
        for year in (0..=2500).chain(65_000..=65_535) {
            if year == 65_000 {
                days = super::days(65_000, 1, 1);
            }
            for month in 1..=12 {
                for day in 1..=days_in_month(year, month) {
                    assert_eq!(date(days), (year, month, day));
                    assert_eq!(super::days(year.into(), month.into(), day.into()), days);
                    days += 1;
                }
            }
        }
        assert_eq!(i64::from(days) * DAY, LAST + 1);
    }

    #[test]
    fn offsets_shift_what_clocks_show() {
        let time = SystemTime::from_unix(951_782_400);
        assert_eq!(time.date_time(offset(9 * 60)), at(2000, 2, 29, 9, 0, 0));
        assert_eq!(time.date_time(offset(-3 * 60 - 30)), at(2000, 2, 28, 20, 30, 0));
        for minutes in [-840, -210, 0, 345, 840] {
            assert_eq!(time.date_time(offset(minutes)).to_system_time(offset(minutes)), Some(time));
        }
        assert_eq!(UtcOffset::from_minutes(841), None);
        assert_eq!(UtcOffset::from_minutes(-841), None);
    }

    #[test]
    fn dates_that_do_not_exist() {
        for date in [
            at(2026, 0, 1, 0, 0, 0),
            at(2026, 13, 1, 0, 0, 0),
            at(2026, 1, 0, 0, 0, 0),
            at(2026, 4, 31, 0, 0, 0),
            at(2026, 2, 29, 0, 0, 0),
            at(2100, 2, 29, 0, 0, 0),
            at(2026, 1, 1, 24, 0, 0),
            at(2026, 1, 1, 0, 60, 0),
            at(2026, 1, 1, 0, 0, 60),
        ] {
            assert_eq!(date.to_system_time(UtcOffset::UTC), None, "{date:?}");
        }
    }

    #[test]
    fn times_beyond_the_calendar_are_its_ends() {
        let (first, last) = (at(0, 1, 1, 0, 0, 0), at(65_535, 12, 31, 23, 59, 59));
        assert_eq!(SystemTime::from_unix(i64::MIN).date_time(offset(-840)), first);
        assert_eq!(SystemTime::from_unix(i64::MAX).date_time(offset(840)), last);
        for (end, minutes) in [(first, 840), (last, -840)] {
            let time = end.to_system_time(offset(minutes)).unwrap();
            assert_eq!(time.date_time(offset(minutes)), end);
            assert_eq!(time.date_time(UtcOffset::UTC), end);
        }
    }

    #[test]
    fn arithmetic() {
        let time = SystemTime::from_unix(-1);
        assert_eq!((time + Duration::from_millis(999)).unix_seconds(), -1);
        assert_eq!((time + Duration::from_millis(1000)).unix_seconds(), 0);
        assert_eq!(time + Duration::from_nanos(1) - Duration::from_micros(1), time);
        assert_eq!(SystemTime(i64::MAX).checked_add(Duration::from_micros(1)), None);
        assert_eq!(SystemTime(i64::MIN).checked_sub(Duration::from_micros(1)), None);
        assert_eq!(time.checked_add(Duration::MAX), None);
    }

    /// The only test that sets them, as all share them.
    #[test]
    fn it_runs_once_it_is_set() {
        assert_eq!(SystemTime::now(), None);
        for seconds in [1_800_000_000, 1_000_000_000, -5] {
            let time = SystemTime::from_unix(seconds);
            let before = Instant::now();
            SystemTime::set(time);
            crate::thread::sleep(Duration::from_millis(5));
            let now = SystemTime::now().unwrap();
            assert!(now >= time + Duration::from_millis(5));
            assert!(now <= time + before.elapsed());
        }

        assert_eq!(UtcOffset::local(), UtcOffset::UTC);
        UtcOffset::set_local(offset(-210));
        assert_eq!(UtcOffset::local().minutes(), -210);
    }
}
