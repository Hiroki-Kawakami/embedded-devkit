/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The host's side of the console: what a program sends, and sharing it between
 * processes. See docs/console.md.
 */

pub mod call;
pub mod client;
pub mod decoder;
pub mod elf;
pub mod elf_file;
mod format;
pub mod hub;
pub mod line;
pub mod link;
pub mod printer;
pub mod reader;
mod report;
pub mod schema;
pub mod splitter;
pub mod symbols;
mod unwind;
pub mod wire;

// Shared with the firmware side, which uses parts that this does not.
#[allow(dead_code)]
#[path = "../../../../crates/devkit/src/console/protocol.rs"]
pub mod packet;
