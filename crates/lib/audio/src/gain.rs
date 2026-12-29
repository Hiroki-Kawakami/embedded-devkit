/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use core::marker::PhantomData;

use devkit::heap::Caps;
use devkit::math::mulh;

use crate::math::round_even;
use crate::sample::{check_channels, mulh_scale, shift_sat};
use crate::sync::Shared;
use crate::{Error, Result, Sample};

pub const GAIN_MAX: f32 = 127.0;

const GAIN_Q: u32 = 24;
const GAIN_UNITY: i32 = 1 << GAIN_Q;

#[derive(Clone, Copy, Debug)]
pub struct GainConfig {
    pub channels: u8,
    pub sample_rate: u32,
    /// Linear, initial.
    pub gain: f32,
    pub caps: Caps,
}

impl Default for GainConfig {
    fn default() -> Self {
        Self { channels: 2, sample_rate: 48000, gain: 1.0, caps: Caps::DEFAULT }
    }
}

struct Pending {
    target: f32,
    target_q: i32,
    fade_ms: u32,
    jump: Option<i32>,
}

/// Linear gain with a frame-by-frame fade. Changes go through [`GainControl`].
pub struct Gain<S: Sample> {
    shared: Arc<Shared<Pending>, Caps>,
    channels: usize,
    sample_rate: u32,
    current_q: i32,
    target_q: i32,
    step_q: i32,
    fade_remaining: u32,
    scale: (u32, i32),
    _sample: PhantomData<S>,
}

/// Safe from any thread; takes effect at the next process.
#[derive(Clone)]
pub struct GainControl {
    shared: Arc<Shared<Pending>, Caps>,
}

fn clamp_gain(g: f32) -> f32 {
    if g > 0.0 { g.min(GAIN_MAX) } else { 0.0 }
}

fn gain_to_q(g: f32) -> i32 {
    round_even(g * GAIN_UNITY as f32)
}

impl<S: Sample> Gain<S> {
    pub fn new(config: &GainConfig) -> Result<(Self, GainControl)> {
        if config.sample_rate == 0 {
            return Err(Error::InvalidArgument);
        }
        check_channels(config.channels)?;
        let target = clamp_gain(config.gain);
        let q = gain_to_q(target);
        let shared = Shared::new(Pending { target, target_q: q, fade_ms: 0, jump: None }, config.caps)?;
        let gain = Self {
            shared: shared.clone(),
            channels: usize::from(config.channels),
            sample_rate: config.sample_rate,
            current_q: q,
            target_q: q,
            step_q: 0,
            fade_remaining: 0,
            scale: mulh_scale(q, GAIN_Q),
            _sample: PhantomData,
        };
        Ok((gain, GainControl { shared }))
    }

    pub fn channels(&self) -> u8 {
        self.channels as u8
    }

    /// Keeps the gain and any fade.
    pub fn reconfig(&mut self, channels: u8, sample_rate: u32) -> Result<()> {
        if sample_rate == 0 {
            return Err(Error::InvalidArgument);
        }
        check_channels(channels)?;
        self.channels = usize::from(channels);
        self.sample_rate = sample_rate;
        Ok(())
    }

    fn adopt(&mut self) {
        let Some(mut pending) = self.shared.try_adopt() else { return };
        let target_q = pending.target_q;
        let fade_ms = pending.fade_ms;
        if let Some(jump) = pending.jump.take() {
            self.current_q = jump;
        }
        drop(pending);

        self.target_q = target_q;
        let frames = ((u64::from(self.sample_rate) * u64::from(fade_ms) + 500) / 1000) as u32;
        if frames == 0 || self.current_q == target_q {
            self.current_q = target_q;
            self.fade_remaining = 0;
            self.step_q = 0;
        } else {
            self.fade_remaining = frames;
            self.step_q = (target_q - self.current_q) / frames as i32;
        }
        self.scale = mulh_scale(self.current_q.max(target_q), GAIN_Q);
    }

    pub fn process(&mut self, input: &[S], output: &mut [S]) {
        assert_eq!(input.len(), output.len());
        self.adopt();
        if self.current_q == GAIN_UNITY && self.fade_remaining == 0 {
            output.copy_from_slice(input);
            return;
        }
        unsafe { self.run(input.as_ptr(), output.as_mut_ptr(), input.len()) };
    }

    pub fn process_in_place(&mut self, pcm: &mut [S]) {
        self.adopt();
        if self.current_q == GAIN_UNITY && self.fade_remaining == 0 {
            return;
        }
        let p = pcm.as_mut_ptr();
        unsafe { self.run(p, p, pcm.len()) };
    }

    unsafe fn run(&mut self, input: *const S, output: *mut S, samples: usize) {
        let channels = self.channels;
        let (step, target) = (self.step_q, self.target_q);
        let (n, shift) = self.scale;
        let mut g = self.current_q;
        let mut remaining = self.fade_remaining;
        for f in 0..samples / channels {
            if remaining != 0 {
                g += step;
                remaining -= 1;
                if remaining == 0 {
                    g = target;
                }
            }
            let m = g << n;
            for ch in 0..channels {
                let i = f * channels + ch;
                let x = unsafe { *input.add(i) }.load();
                unsafe { *output.add(i) = S::store32(shift_sat(mulh(x, m), shift)) };
            }
        }
        self.current_q = g;
        self.fade_remaining = remaining;
    }
}

impl GainControl {
    /// Linear, clamped to `0..=GAIN_MAX`. `fade_ms = 0` jumps, and a fade
    /// requested before the next process starts from that jump.
    pub fn set(&self, target: f32, fade_ms: u32) {
        let target = clamp_gain(target);
        self.shared.publish(|p| {
            p.target = target;
            p.target_q = gain_to_q(target);
            p.fade_ms = fade_ms;
            if fade_ms == 0 {
                p.jump = Some(p.target_q);
            }
        });
    }

    pub fn get(&self) -> f32 {
        self.shared.read(|p| p.target)
    }
}
