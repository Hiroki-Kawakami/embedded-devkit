/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * RP2040 memory map: the whole image in SRAM, loaded over SWD.
 */

MEMORY
{
  RAM : ORIGIN = 0x20000000, LENGTH = 264K
}

REGION_ALIAS("CODE", RAM);

_stack_start = ORIGIN(RAM) + LENGTH(RAM);
