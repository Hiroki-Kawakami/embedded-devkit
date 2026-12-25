/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::vec::Vec;

use super::*;
use crate::console::output::tests::{own_console, sent};

#[test]
fn text_has_a_level_and_a_module() {
    let _own = own_console();
    let module = module_path!();
    let sent = sent(|| {
        crate::info!("count {}", 1);
        crate::debug!("dropped");
        set_max_level(Level::Debug);
        crate::debug!("shown");
        crate::trace!("dropped");
        set_max_level(Level::Error);
        crate::warn!("dropped");
        set_max_level(Level::Info);
    });
    let own: Vec<_> = sent.text.lines().filter(|line| line.contains(&std::format!(" {module}: "))).collect();
    assert_eq!(own, [std::format!("INFO {module}: count 1"), std::format!("DEBUG {module}: shown")]);
}
