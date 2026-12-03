/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Logging. Depends on no other crate, so that any of them can log.
 */

#![cfg_attr(not(test), no_std)]

use core::fmt::Arguments;
use core::ptr::null_mut;
use core::sync::atomic::{AtomicPtr, AtomicU8, Ordering};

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

/// Takes all of the text, whose lines end with `\n`, before returning, and may
/// send it later. It is also called on a panic.
pub type Output = fn(Arguments);

static OUTPUT: AtomicPtr<()> = AtomicPtr::new(null_mut());
static MAX_LEVEL: AtomicU8 = AtomicU8::new(Level::Info as u8);

/// Until this is called, logs are dropped.
pub fn set_output(output: Output) {
    OUTPUT.store(output as *mut (), Ordering::Release);
}

/// Drops logs less severe than `level`. The default is `Info`.
pub fn set_max_level(level: Level) {
    MAX_LEVEL.store(level as u8, Ordering::Relaxed);
}

/// Outputs the text as it is, whatever the level.
pub fn write(text: Arguments) {
    let output = OUTPUT.load(Ordering::Acquire);
    if !output.is_null() {
        let output: Output = unsafe { core::mem::transmute(output) };
        output(text);
    }
}

#[doc(hidden)]
pub fn log(level: Level, module: &str, message: Arguments) {
    if level as u8 <= MAX_LEVEL.load(Ordering::Relaxed) {
        write(format_args!("{} {module}: {message}\n", level.name()));
    }
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)+) => { $crate::log($crate::Level::Error, module_path!(), format_args!($($arg)+)) };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)+) => { $crate::log($crate::Level::Warn, module_path!(), format_args!($($arg)+)) };
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)+) => { $crate::log($crate::Level::Info, module_path!(), format_args!($($arg)+)) };
}

#[macro_export]
macro_rules! debug {
    ($($arg:tt)+) => { $crate::log($crate::Level::Debug, module_path!(), format_args!($($arg)+)) };
}

#[macro_export]
macro_rules! trace {
    ($($arg:tt)+) => { $crate::log($crate::Level::Trace, module_path!(), format_args!($($arg)+)) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static WRITTEN: Mutex<String> = Mutex::new(String::new());

    // One test, because the output and the level are global.
    #[test]
    fn output_and_level() {
        crate::error!("dropped");
        set_output(|text| WRITTEN.lock().unwrap().push_str(&text.to_string()));
        crate::info!("count {}", 1);
        crate::debug!("dropped");
        set_max_level(Level::Debug);
        crate::debug!("shown");
        crate::trace!("dropped");
        set_max_level(Level::Error);
        crate::warn!("dropped");
        let module = module_path!();
        assert_eq!(*WRITTEN.lock().unwrap(), format!("INFO {module}: count 1\nDEBUG {module}: shown\n"));
    }
}
