// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use alloc::vec::Vec;

use crate::arch::aarch64::paging;
use crate::memory::MemoryMapping;

pub struct PageTablePtrs {
  pub lower: usize, // TTBR0_EL1
  pub upper: usize, // TTBR1_EL1
}

pub fn construct_page_tables(
  mappings: &Vec<MemoryMapping>,
) -> Option<PageTablePtrs> {
  let lower = paging::alloc_table()?;
  let upper = paging::alloc_table()?;

  for mapping in mappings {
    let region = match mapping.virt_base >> 48 {
      0x0000 => lower,
      0xffff => upper,
      _ => return None,
    };

    unsafe {
      paging::map_page(region, mapping)?;
    }
  }

  Some(PageTablePtrs {
    lower: lower.as_ptr() as usize,
    upper: upper.as_ptr() as usize,
  })
}
