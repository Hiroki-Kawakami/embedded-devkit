/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Runs programs for the virtual SoC of crates/soc/sim. See docs/simulator.md.
 */

pub mod bus;
pub mod clock;
pub mod control;
pub mod debugger;
pub mod devices;
pub mod gdb;
pub mod image;
pub mod jpeg;
pub mod machine;
pub mod memory;
pub mod operator;
pub mod part;
pub mod pixels;
pub mod remote;
pub mod riscv;
pub mod saved;
pub mod session;
#[cfg(target_os = "macos")]
pub mod view;

// Shared with the firmware side, which uses parts the simulator does not.
#[allow(dead_code)]
#[path = "../../../crates/soc/sim/src/protocol.rs"]
pub mod protocol;
