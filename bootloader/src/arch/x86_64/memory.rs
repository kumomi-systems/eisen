// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use alloc::vec::Vec;

use crate::arch::x86_64::paging;
use crate::memory::MemoryMapping;

pub fn construct_page_tables(mappings: &Vec<MemoryMapping>) -> Option<usize> {
  let root = paging::alloc_table()?;

  for mapping in mappings {
    unsafe {
      paging::map_page(root, mapping)?;
    }
  }

  Some(root.as_ptr() as usize)
}
