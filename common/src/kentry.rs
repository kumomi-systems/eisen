// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

#[repr(C)]
pub struct KernelArgs {
  pub bootinfo_addr: *const crate::bootinfo::BootInfo,
}
