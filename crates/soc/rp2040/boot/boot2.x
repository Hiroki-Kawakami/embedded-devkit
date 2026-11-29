/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * boot2, where the boot ROM loads it: 256 bytes less the CRC.
 */

MEMORY
{
  BOOT2 : ORIGIN = 0x20041f00, LENGTH = 252
}

SECTIONS
{
  .boot2 ORIGIN(BOOT2) :
  {
    KEEP(*(.boot2));
  } > BOOT2
} INSERT AFTER .bss;
