/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::*;

#[test]
fn formats_are_sets() {
    let range = FormatRange {
        rates: 44_100..=48_000,
        samples: Samples::S16 | Samples::S32,
        channels: Channels::STEREO | Channels::of(6),
    };
    let has = |rate, sample, channels| range.contains(&Format { rate, sample, channels });
    assert!(has(44_100, Sample::S16, 2) && has(48_000, Sample::S32, 6));
    assert!(!has(48_001, Sample::S16, 2) && !has(48_000, Sample::S24, 2));
    assert!(!has(48_000, Sample::S16, 1) && !has(48_000, Sample::S16, 0) && !has(48_000, Sample::S16, 9));
}
