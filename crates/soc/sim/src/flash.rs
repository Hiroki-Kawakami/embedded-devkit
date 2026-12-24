/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The boot flash, which the simulator keeps in a file.
 */

use core::ptr::with_exposed_provenance;

use devkit::hal::flash::{self, Flash, MappedFlash, SharedFlash};
use devkit::hal::{Error, Result};
use devkit::partition::{Kind, Table};
use devkit_config::target;

use crate::cores::barrier;
use crate::protocol::{FLASH_ERASE, FLASH_PAGE, FLASH_PROGRAM, FLASH_SECTOR};
use crate::regs::{FLASH_ADDRESS, FLASH_COMMAND, FLASH_OFFSET, FLASH_STATUS};

struct SimFlash;

impl SimFlash {
    /// One at a time, which `SharedFlash` sees to.
    fn run(&self, command: u32, offset: usize, data: usize) -> Result<()> {
        FLASH_OFFSET.write_value(offset as u32);
        FLASH_ADDRESS.write_value(data as u32);
        barrier();
        FLASH_COMMAND.write_value(command);
        if FLASH_STATUS.read() == 0 {
            devkit::error!("the flash failed at {offset:#x}");
            return Err(Error::Bus);
        }
        Ok(())
    }
}

impl Flash for SimFlash {
    fn size(&self) -> usize {
        target::FLASH.len()
    }

    fn erase_size(&self) -> usize {
        FLASH_SECTOR
    }

    fn page_size(&self) -> usize {
        FLASH_PAGE
    }

    async fn read(&self, offset: usize, buf: &mut [u8]) -> Result<()> {
        let src = with_exposed_provenance::<u8>(target::FLASH.start + offset);
        unsafe { buf.as_mut_ptr().copy_from_nonoverlapping(src, buf.len()) };
        Ok(())
    }

    async fn program(&self, offset: usize, data: &[u8]) -> Result<()> {
        self.run(FLASH_PROGRAM, offset, data.as_ptr().expose_provenance())
    }

    async fn erase(&self, offset: usize) -> Result<()> {
        self.run(FLASH_ERASE, offset, 0)
    }
}

impl MappedFlash for SimFlash {
    fn map(&self, offset: usize, _len: usize) -> Result<*const u8> {
        Ok(with_exposed_provenance(target::FLASH.start + offset))
    }

    fn unmap(&self, _offset: usize, _len: usize) {}
}

/// Makes it the boot flash, and keeps the application's partition from being
/// written.
pub(crate) fn init() {
    let mut shared = SharedFlash::mapped(SimFlash);
    if let Some(app) = Table::stored().and_then(|table| table.iter().find(|p| p.kind() == Kind::App)) {
        shared = shared.keep(app.offset()..app.offset() + app.size());
    }
    flash::set_boot(shared);
}
