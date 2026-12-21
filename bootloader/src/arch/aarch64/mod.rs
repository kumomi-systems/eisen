// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

pub mod memory;

pub fn handoff(
  page_table_root: usize,
  stack_top: usize,
  kernel_entry: usize,
) -> ! {
  todo!();
}
