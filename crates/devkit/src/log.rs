/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Logging, from anywhere: interrupt handlers, and code that the kernel runs on.
 * The console sends the logs.
 */

use core::fmt::Arguments;
use core::sync::atomic::{AtomicU8, Ordering};

#[doc(hidden)]
pub use devkit_macros::log_record;

use crate::console;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Level {
    Error = 1,
    Warn,
    Info,
    Debug,
    Trace,
}

impl Level {
    const fn name(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
            Self::Trace => "TRACE",
        }
    }
}

static MAX_LEVEL: AtomicU8 = AtomicU8::new(Level::Info as u8);

/// Drops logs less severe than `level`. The default is `Info`.
pub fn set_max_level(level: Level) {
    MAX_LEVEL.store(level as u8, Ordering::Relaxed);
}

#[doc(hidden)]
#[inline]
pub fn is_on(level: Level) -> bool {
    level as u8 <= MAX_LEVEL.load(Ordering::Relaxed)
}

#[doc(hidden)]
pub fn log(level: Level, module: &str, message: Arguments) {
    console::write_text(format_args!("{} {module}: {message}\n", level.name()));
}

// Tests on the host have no ELF file that anything reads the records of.
#[cfg(all(target_os = "none", devkit_console_format = "packet"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __log {
    ($level:ident, $format:literal $(, $arg:expr)* $(,)?) => {
        $crate::log::log_record!($crate, $level, $format $(, $arg)*)
    };
}

#[cfg(not(all(target_os = "none", devkit_console_format = "packet")))]
#[doc(hidden)]
#[macro_export]
macro_rules! __log {
    ($level:ident, $($arg:tt)+) => {
        if $crate::log::is_on($crate::log::Level::$level) {
            $crate::log::log($crate::log::Level::$level, module_path!(), format_args!($($arg)+))
        }
    };
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)+) => { $crate::__log!(Error, $($arg)+) };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)+) => { $crate::__log!(Warn, $($arg)+) };
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)+) => { $crate::__log!(Info, $($arg)+) };
}

#[macro_export]
macro_rules! debug {
    ($($arg:tt)+) => { $crate::__log!(Debug, $($arg)+) };
}

#[macro_export]
macro_rules! trace {
    ($($arg:tt)+) => { $crate::__log!(Trace, $($arg)+) };
}

#[cfg(all(test, devkit_console_format = "packet"))]
mod tests;
