## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

OUTPUT_FORMAT(binary)
ENTRY(_kentry)

SECTIONS
{
  .             = 0;
  INCLUDE       ../bin/bootinfo.ld
  STUB_END      = .;

  .text ALIGN(CONSTANT(COMMONPAGESIZE)) :
  {
    *(.text)
    *(.text.*)
  }
  .rodata ALIGN(CONSTANT(COMMONPAGESIZE)) :
  {
    *(.rodata)
    *(.rodata.*)
  }
  .data ALIGN(CONSTANT(COMMONPAGESIZE)) :
  {
    *(.data)
    *(.data.*)
  }
  .bss ALIGN(CONSTANT(COMMONPAGESIZE)) :
  {
    *(.bss)
    *(.bss.*)
    *(COMMON)
  }

  .late_discard : {
    *(.got)
    *(.got.*)
  }

  /DISCARD/ : { *(*) }
}