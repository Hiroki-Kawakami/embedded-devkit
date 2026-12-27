/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Section layout for ARMv8-M. Two files are generated for the target. memory.x
 * defines the CODE, RAM and RAM_CODE regions, and the sizes of the stacks at
 * the end of RAM and of the smallest heap between them and .bss. code.x lists
 * the input sections for RAM_CODE.
 */

INCLUDE memory.x

/* Multiples of the stack guard. */
_interrupt_stack_start = ORIGIN(RAM) + LENGTH(RAM);
_stack_start = (_interrupt_stack_start - _interrupt_stack_size) & ~31;
_heap_end = (_stack_start - _main_stack_size) & ~31;

ENTRY(Reset);
EXTERN(__RESET_VECTOR);
EXTERN(__EXCEPTIONS);
EXTERN(__INTERRUPTS);

SECTIONS
{
  .vector_table : ALIGN(512)
  {
    __vector_table = .;
    LONG(_stack_start);
    KEEP(*(.vector_table.reset));
    KEEP(*(.vector_table.exceptions));
    KEEP(*(.vector_table.interrupts));
    __evector_table = .;
  } > CODE

  /* Before .text, which takes the other .code sections. */
  .ram_code : ALIGN(4)
  {
    __sram_code = .;
    INCLUDE code.x
    . = ALIGN(4);
    __eram_code = .;
  } > RAM_CODE AT > CODE
  __siram_code = LOADADDR(.ram_code);

  .text : ALIGN(4)
  {
    *(.text .text.* .code.*);
  } > CODE

  .rodata : ALIGN(4)
  {
    *(.rodata .rodata.*);
    . = ALIGN(4);
  } > CODE

  .note.gnu.build-id : ALIGN(4)
  {
    __build_id = .;
    KEEP(*(.note.gnu.build-id));
    __ebuild_id = .;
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

  /* Only in the ELF file, for the host. */
  .devkit_log 0 (INFO) : { *(.devkit_log); }
  .devkit_command 0 (INFO) : { *(.devkit_command); }

  /DISCARD/ :
  {
    *(.ARM.exidx .ARM.exidx.*);
    *(.ARM.extab .ARM.extab.*);
  }
}

/* VTOR takes a table aligned to its size, rounded up to a power of two. */
ASSERT(SIZEOF(.vector_table) <= 512, "the vector table is larger than its alignment");
ASSERT(_heap_start + _min_heap_size <= _heap_end, "no RAM is left for the heap: use less, or reduce main_stack_size or interrupt_stack_size of the program");
