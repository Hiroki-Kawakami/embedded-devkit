/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Section layout for RISC-V. Four files are generated for the target.
 * memory.x defines the CODE, RAM and RAM_CODE regions, those of other places
 * for code, and the sizes of the stacks at the end of RAM and of the smallest
 * heap between them and .bss. code.x lists the input sections for RAM_CODE,
 * places.x has the sections of the other places, and copy.x their entries in
 * the copy table.
 */

INCLUDE memory.x

_interrupt_stack_start = (ORIGIN(RAM) + LENGTH(RAM)) & ~31;
_stack_start = (_interrupt_stack_start - _interrupt_stack_size) & ~31;
_heap_end = (_stack_start - _main_stack_size) & ~31;

ENTRY(Reset);

SECTIONS
{
  .text.reset ORIGIN(CODE) : ALIGN(4)
  {
    KEEP(*(.text.Reset));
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

  INCLUDE places.x

  .text : ALIGN(4)
  {
    *(.text .text.* .code.*);
  } > CODE

  .rodata : ALIGN(4)
  {
    *(.srodata .srodata.* .rodata .rodata.*);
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
    *(.sdata .sdata.* .data .data.*);
    . = ALIGN(4);
    __edata = .;
  } > RAM AT > CODE
  __sidata = LOADADDR(.data);

  /* What `Reset` copies: the start, end and load address of each. */
  .copy_table : ALIGN(4)
  {
    __copy_table = .;
    LONG(__sdata) LONG(__edata) LONG(__sidata)
    LONG(__sram_code) LONG(__eram_code) LONG(__siram_code)
    INCLUDE copy.x
    __ecopy_table = .;
  } > CODE

  .bss (NOLOAD) : ALIGN(4)
  {
    __sbss = .;
    *(.sbss .sbss.* .bss .bss.*);
    *(COMMON);
    . = ALIGN(4);
    __ebss = .;
  } > RAM
  _heap_start = ALIGN(8);

  /* Only in the ELF file, for the host. */
  .devkit_log 0 (INFO) : { *(.devkit_log); }
  .devkit_command 0 (INFO) : { *(.devkit_command); }
  .eh_frame 0 (INFO) : { *(.eh_frame); }

  /DISCARD/ :
  {
    *(.eh_frame_hdr);
  }
}

ASSERT(_heap_start + _min_heap_size <= _heap_end, "no RAM is left for the heap: use less, or reduce main_stack_size or interrupt_stack_size of the program");
