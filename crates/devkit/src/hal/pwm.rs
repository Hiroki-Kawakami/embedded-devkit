/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;

use super::Result;

/// An output that is high for a share of each period.
pub trait Pwm: Send + 'static {
    /// The duty of an output that is always high.
    fn max_duty(&self) -> u32;

    /// `InvalidArgument` above `max_duty`. Returns once the output has it, or
    /// will from the next period on.
    fn set_duty(&mut self, duty: u32) -> impl Future<Output = Result<()>> + Send;
}
