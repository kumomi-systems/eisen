// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use alloc::vec::Vec;

use uefi::Status;

use crate::memory::MemoryMapping;

pub fn construct_page_tables(mappings: &Vec<MemoryMapping>) -> Option<usize> {
  todo!();
}
