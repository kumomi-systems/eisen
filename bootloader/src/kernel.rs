// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use core::arch::global_asm;

global_asm!(concat!(
  r#"
    .section .kernel
    .balign 4096

    .global _kernel_start
    .global _kernel_end

    _kernel_start:
      .incbin ""#,
  env!("KERNEL_IMAGE"),
  r#""
    _kernel_end:
    .balign 4096
  "#
));
