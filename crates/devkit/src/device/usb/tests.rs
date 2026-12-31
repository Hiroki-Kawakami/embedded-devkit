/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::*;

struct NoRole;

impl Driver for NoRole {
    fn info(&self) -> &Info {
        &Info { device: None, host: None }
    }
}

#[test]
fn ports_without_the_role_or_removed_are_refused() {
    crate::device::started();
    let port = UsbPort::register(NoRole);
    assert_eq!(port.device().err(), Some(Error::Unsupported));
    assert_eq!(port.host().err(), Some(Error::Unsupported));
    port.remove();
    assert_eq!(port.device().err(), Some(Error::Removed));
}
