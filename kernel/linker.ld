## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

ENTRY(_kentry)

SECTIONS
{
  .             = 0;
  INCLUDE       ../bin/bootinfo.ld
  STUB_END      = .;

  .text     ALIGN(4K)     : {
    *(.text)
    *(.text.*)
  }
  .rodata   ALIGN(4K)     : {
    *(.rodata)
    *(.rodata.*)
  }
  .data     ALIGN(4K)     : {
    *(.data)
    *(.data.*)
  }
  .bss      ALIGN(4K)     : {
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