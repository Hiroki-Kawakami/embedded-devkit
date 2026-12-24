/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::fs::File;
use std::io::Read;
use std::sync::Arc;

use crate::bus::Device;
use crate::part::{Board, Part};
use crate::protocol::RANDOM_DATA;

const DATA: u32 = RANDOM_DATA as u32;

/// Random numbers from the OS.
#[derive(Clone)]
pub struct Random {
    source: Arc<File>,
}

impl Random {
    pub fn new() -> Result<Self, String> {
        let source = File::open("/dev/urandom").map_err(|e| format!("/dev/urandom: {e}"))?;
        Ok(Self { source: Arc::new(source) })
    }
}

impl Part for Random {
    fn start(&self, _: Board) -> Result<Arc<dyn Device>, String> {
        Ok(Arc::new(self.clone()))
    }
}

impl Device for Random {
    fn read(&self, offset: u32) -> Option<u32> {
        let mut bytes = [0; 4];
        if offset != DATA {
            return None;
        }
        (&*self.source).read_exact(&mut bytes).expect("cannot read /dev/urandom");
        Some(u32::from_le_bytes(bytes))
    }

    fn write(&self, _: u32, _: u32) -> Option<()> {
        None
    }
}
