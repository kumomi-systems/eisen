// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use core::arch::global_asm;
use core::ffi::c_void;

use eisen_common::bootinfo::BootInfo;

global_asm!(concat!(
  r#"
    .section .kernel
    .balign 4096

    .global EMBED_START

    EMBED_START:
      .incbin ""#,
  env!("KERNEL_IMAGE"),
  r#""
    .global EMBED_END
    EMBED_END:
    .balign 4096
  "#
));

unsafe extern "C" {
  static EMBED_START: u8;
  static EMBED_END: u8;
}

pub fn embed_start() -> usize { core::ptr::addr_of!(EMBED_START).addr() }
pub fn embed_end() -> usize { core::ptr::addr_of!(EMBED_END).addr() }

pub unsafe fn bootinfo() -> *const BootInfo {
  core::mem::transmute::<*const c_void, *const BootInfo>(
    embed_start() as *const c_void
  )
}
