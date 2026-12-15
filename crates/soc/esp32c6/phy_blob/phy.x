/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where libphy's code meant for RAM goes: the flash does, as nothing writes
 * the flash while the radio runs.
 */

SECTIONS
{
  .phy_text : ALIGN(4)
  {
    *(.iram1 .iram1.*)
  } > CODE
}
INSERT AFTER .text;
