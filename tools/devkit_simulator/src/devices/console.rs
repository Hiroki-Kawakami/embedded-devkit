/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::io::Write;
use std::sync::{Arc, Mutex};

use crate::bus::Device;
use crate::part::{Board, Part};
use crate::protocol::CONSOLE_TX;

const TX: u32 = CONSOLE_TX as u32;

/// Where the console's output goes.
pub type Output = Arc<Mutex<dyn Write + Send>>;

#[derive(Clone)]
pub struct Console {
    output: Output,
}

impl Console {
    pub fn new(output: Output) -> Self {
        Self { output }
    }
}

impl Part for Console {
    fn start(&self, _: Board) -> Result<Arc<dyn Device>, String> {
        Ok(Arc::new(self.clone()))
    }
}

impl Device for Console {
    fn read(&self, _: u32) -> Option<u32> {
        None
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        if offset != TX {
            return None;
        }
        let mut output = self.output.lock().unwrap();
        // The program goes on if nobody reads its output.
        let _ = output.write_all(&[value as u8]).and_then(|()| output.flush());
        Some(())
    }
}
