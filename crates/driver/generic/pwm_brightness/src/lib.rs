/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * How bright a display is, by the duty of a PWM, as a backlight.
 */

#![cfg_attr(not(test), no_std)]

use devkit_core::device::display::Brightness;
use devkit_core::device::{Error, Result};
use devkit_core::hal::pwm::Pwm;
use devkit_core::sync::Mutex;

const TOP: u64 = 99;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    /// At level 1, the dimmest that is on.
    pub min_duty: u32,
    /// At level 100. The PWM's maximum if `None`.
    pub max_duty: Option<u32>,
}

/// Levels from 1 to 100 go from `min_duty` to `max_duty` on a square curve,
/// each a duty higher than the one below. Level 0 is a duty of 0.
pub struct PwmBrightness<P> {
    pwm: Mutex<P>,
    min: u32,
    max: u32,
}

impl<P: Pwm> PwmBrightness<P> {
    /// Leaves the PWM as it is until the first level. `InvalidArgument` if the
    /// duties are out of order or beyond the PWM's maximum.
    pub fn new(pwm: P, config: &Config) -> Result<Self> {
        let max = config.max_duty.unwrap_or(pwm.max_duty());
        if config.min_duty > max || max > pwm.max_duty() {
            return Err(Error::InvalidArgument);
        }
        Ok(Self { pwm: Mutex::new(pwm), min: config.min_duty, max })
    }

    fn duty(&self, level: u8) -> u32 {
        if level == 0 {
            return 0;
        }
        let step = u64::from(level - 1);
        let span = u64::from(self.max - self.min);
        let curve = (span * step * step + TOP * TOP / 2) / (TOP * TOP);
        (u64::from(self.min) + curve).max(u64::from(self.min) + step).min(u64::from(self.max)) as u32
    }
}

impl<P: Pwm> Brightness for PwmBrightness<P> {
    async fn set(&self, level: u8) -> Result<()> {
        let duty = self.duty(level.min(100));
        self.pwm.lock_async().await.set_duty(duty).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex as StdMutex};

    use devkit_core::executor::block_on;
    use devkit_core::hal;

    use super::*;

    struct Fake(Arc<StdMutex<Vec<u32>>>);

    impl Pwm for Fake {
        fn max_duty(&self) -> u32 {
            4096
        }

        async fn set_duty(&mut self, duty: u32) -> hal::Result<()> {
            self.0.lock().unwrap().push(duty);
            Ok(())
        }
    }

    fn duties(config: &Config, levels: impl Iterator<Item = u8>) -> Vec<u32> {
        let set = Arc::default();
        let brightness = PwmBrightness::new(Fake(Arc::clone(&set)), config).unwrap();
        for level in levels {
            block_on(brightness.set(level)).unwrap();
        }
        set.lock().unwrap().clone()
    }

    #[test]
    fn levels_rise_on_a_square_curve_from_the_dimmest() {
        let config = Config { min_duty: 1300, max_duty: None };
        assert_eq!(duties(&config, [0, 1, 50, 100].into_iter()), [0, 1300, 1300 + 2796 * 49 * 49 / (99 * 99) + 1, 4096]);
        let all = duties(&config, 1..=100);
        assert!(all.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn each_level_is_brighter_even_in_a_narrow_range() {
        let all = duties(&Config { min_duty: 0, max_duty: Some(150) }, 1..=100);
        assert!(all.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(all[99], 150);
    }

    #[test]
    fn duties_beyond_the_pwm_are_refused() {
        let set = Arc::default();
        let config = Config { min_duty: 10, max_duty: Some(5000) };
        assert!(PwmBrightness::new(Fake(Arc::clone(&set)), &config).is_err());
        let config = Config { min_duty: 100, max_duty: Some(50) };
        assert!(PwmBrightness::new(Fake(set), &config).is_err());
    }
}
