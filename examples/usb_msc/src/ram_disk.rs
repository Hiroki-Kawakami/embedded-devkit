/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A disk in RAM, with a FAT12 volume of one file: the boot sector, the table, the
 * root directory, and clusters of one sector each.
 */

use core::alloc::AllocError;

use devkit::device::Result;
use devkit::device::block::MediaInfo;
use devkit::sync::Mutex;
use devkit::{IoBuffer, IoSlice, IoSliceMut};
use devkit_usb::msc::device::Disk;

const SECTOR: usize = 512;
const SECTORS: usize = 128;
const TEXT: &[u8] = b"This file is in the RAM of the device.\r\n";

/// Up to the signature of the volume.
#[rustfmt::skip]
const BOOT: [u8; 62] = [
    0xeb, 0x3c, 0x90, b'M', b'S', b'D', b'O', b'S', b'5', b'.', b'0',
    0, 2, 1, 1, 0, 1, 16, 0, SECTORS as u8, 0, 0xf8, 1, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0x80, 0, 0x29, 1, 0, 0, 0,
    b'D', b'E', b'V', b'K', b'I', b'T', b' ', b' ', b' ', b' ', b' ',
    b'F', b'A', b'T', b'1', b'2', b' ', b' ', b' ',
];

/// The first two entries, and that of the file.
const TABLE: [u8; 5] = [0xf8, 0xff, 0xff, 0xff, 0x0f];

pub struct RamDisk(Mutex<IoBuffer>);

impl RamDisk {
    pub fn new() -> core::result::Result<Self, AllocError> {
        let mut bytes = IoBuffer::new(SECTORS * SECTOR)?;
        bytes[..BOOT.len()].copy_from_slice(&BOOT);
        bytes[SECTOR - 2..SECTOR].copy_from_slice(&[0x55, 0xaa]);
        bytes[SECTOR..SECTOR + TABLE.len()].copy_from_slice(&TABLE);
        let root = &mut bytes[2 * SECTOR..3 * SECTOR];
        root[..12].copy_from_slice(b"DEVKIT     \x08");
        root[32..44].copy_from_slice(b"README  TXT\x20");
        // On 1980-01-01, in cluster 2.
        root[56..60].copy_from_slice(&[0x21, 0, 2, 0]);
        root[60..64].copy_from_slice(&(TEXT.len() as u32).to_le_bytes());
        bytes[3 * SECTOR..3 * SECTOR + TEXT.len()].copy_from_slice(TEXT);
        Ok(Self(Mutex::new(bytes)))
    }
}

impl Disk for RamDisk {
    fn media(&self) -> Option<MediaInfo> {
        Some(MediaInfo { block_size: SECTOR, blocks: SECTORS as u64, read_only: false })
    }

    async fn read(&self, lba: u64, mut out: IoSliceMut<'_>) -> Result<()> {
        let start = lba as usize * SECTOR;
        let len = out.len();
        out.copy_from_slice(&self.0.lock()[start..start + len]);
        Ok(())
    }

    async fn write(&self, lba: u64, data: IoSlice<'_>) -> Result<()> {
        let start = lba as usize * SECTOR;
        self.0.lock()[start..start + data.len()].copy_from_slice(&data);
        Ok(())
    }
}
