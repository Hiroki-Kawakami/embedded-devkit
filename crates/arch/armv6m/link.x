/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Section layout for ARMv6-M. memory.x, generated for the target, defines the
 * CODE and RAM regions, and the sizes of the stacks at the end of RAM and of
 * the smallest heap between them and .bss.
 */

INCLUDE memory.x

/* Multiples of the size of the MPU's subregions, which guard the stacks. */
_interrupt_stack_start = ORIGIN(RAM) + LENGTH(RAM);
_stack_start = (_interrupt_stack_start - _interrupt_stack_size) & ~31;
_heap_end = (_stack_start - _main_stack_size) & ~31;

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
  _heap_start = ALIGN(8);

  /DISCARD/ :
  {
    *(.ARM.exidx .ARM.exidx.*);
    *(.ARM.extab .ARM.extab.*);
  }
}

ASSERT(_heap_start + _min_heap_size <= _heap_end, "no RAM is left for the heap: use less, or reduce main-stack-size or interrupt-stack-size");
