/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * boot2: copies the bootloader, stored right after it, to SRAM and starts it.
 * The boot ROM enters at the first byte (RP2040 datasheet, 2.8.1).
 */

use devkit_config::target::layout::flash::BOOTLOADER;

// The bootloader does not run in place, because it reconfigures the flash
// interface. The boot ROM has no XIP enabled here; its flash_enter_cmd_xip
// ("CX") enables the 03h read every flash has.
core::arch::global_asm!(
    ".section .boot2, \"ax\"",
    ".thumb_func",
    "ldr r1, ={enter_cmd_xip}",
    "movs r0, #{rom_func_table}",
    "ldrh r0, [r0]",
    "movs r2, #{rom_table_lookup}",
    "ldrh r2, [r2]",
    "blx r2",
    "blx r0",
    "ldr r0, ={image}",
    "ldr r1, =__vector_table",
    "ldr r2, =__edata",
    "1:",
    "ldmia r0!, {{r3}}",
    "stmia r1!, {{r3}}",
    "cmp r1, r2",
    "blo 1b",
    "ldr r0, =Reset",
    "bx r0",
    ".ltorg",
    rom_func_table = const 0x14,
    rom_table_lookup = const 0x18,
    enter_cmd_xip = const u16::from_le_bytes(*b"CX"),
    image = const BOOTLOADER.start + 256,
);
