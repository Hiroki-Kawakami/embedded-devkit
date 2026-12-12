/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the chip revisions, those of the target's re-exported.
 */

#[cfg(esp32p4_revision = "v1")]
pub mod v1;
#[cfg(esp32p4_revision = "v1")]
pub use v1::*;
