/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Section layout for ARMv6-M. memory.x, generated for the target, defines the
 * CODE and RAM regions and _stack_start.
 */

INCLUDE memory.x

ENTRY(Reset);
EXTERN(__RESET_VECTOR);
EXTERN(__EXCEPTIONS);
EXTERN(__INTERRUPTS);

SECTIONS
{
  /* probe-rs boots an image from RAM only when this section is named .vector_table. */
  .vector_table ORIGIN(CODE) : ALIGN(256)
  {
    __vector_table = .;
    LONG(_stack_start);
    KEEP(*(.vector_table.reset));
    KEEP(*(.vector_table.exceptions));
    KEEP(*(.vector_table.interrupts));
  } > CODE

  .text : ALIGN(4)
  {
    *(.text .text.*);
  } > CODE

  .rodata : ALIGN(4)
  {
    *(.rodata .rodata.*);
    . = ALIGN(4);
  } > CODE

  .data : ALIGN(4)
  {
    __sdata = .;
    *(.data .data.*);
    . = ALIGN(4);
    __edata = .;
  } > RAM AT > CODE
  __sidata = LOADADDR(.data);

  .bss (NOLOAD) : ALIGN(4)
  {
    __sbss = .;
    *(.bss .bss.*);
    *(COMMON);
    . = ALIGN(4);
    __ebss = .;
  } > RAM

  /DISCARD/ :
  {
    *(.ARM.exidx .ARM.exidx.*);
    *(.ARM.extab .ARM.extab.*);
  }
}
