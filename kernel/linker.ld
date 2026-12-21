## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

ENTRY(_kentry)

KERNEL_LMA = 0x0;
KERNEL_VMA = 0xffffffff80000000;

STACK_SIZE = 16 * 0x1000;

SECTIONS
{
  . = KERNEL_VMA;

  _KERNEL_START = .;
  INCLUDE ../bin/bootinfo.ld

  .kentry ALIGN(CONSTANT(COMMONPAGESIZE)) :
    AT(KERNEL_LMA + (ADDR(.kentry) - KERNEL_VMA))
  {
    *(.kentry)
  }

  .text ALIGN(CONSTANT(COMMONPAGESIZE)) :
    AT(KERNEL_LMA + (ADDR(.text) - KERNEL_VMA))
  {
    *(.text)
    *(.text.*)
  }

  .rodata ALIGN(CONSTANT(COMMONPAGESIZE)) :
    AT(KERNEL_LMA + (ADDR(.rodata) - KERNEL_VMA))
  {
    *(.rodata)
    *(.rodata.*)
  }

  .data ALIGN(CONSTANT(COMMONPAGESIZE)) :
    AT(KERNEL_LMA + (ADDR(.data) - KERNEL_VMA))
  {
    *(.data)
    *(.data.*)
    *(.got)
    *(.got.*)
  }

  .bss ALIGN(CONSTANT(COMMONPAGESIZE)) (NOLOAD) :
    AT(KERNEL_LMA + (ADDR(.bss) - KERNEL_VMA))
  {
    *(.bss)
    *(.bss.*)
    *(COMMON)
  }
  /* Force the flat binary to include zero-filled storage for .bss. */
  .image_end : AT(KERNEL_LMA + (ADDR(.image_end) - KERNEL_VMA))
  {
    BYTE(0)
  }
  _KERNEL_END = .;

  KERNEL_SIZE = _KERNEL_END - _KERNEL_START;

  . = ALIGN(0x1000);
  . += 1M;
  STACK_TOP = .;
  . += STACK_SIZE;
  STACK_BOTTOM = .;

  /DISCARD/ : { *(*) }
}