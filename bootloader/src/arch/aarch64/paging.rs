// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use core::ptr::NonNull;

use eisen_common::{bitfields, size_assert};
use uefi::boot::{self, AllocateType, MemoryType, PAGE_SIZE};

use crate::memory::{MemoryMapping, is_page_aligned};

#[repr(C, align(0x1000))]
pub struct PageTable {
  entries: [u64; 512],
}

size_assert!(PageTable, 0x1000);
bitfields! {
  u64,
  VALID, 0;
  TABLE_OR_PAGE, 1;
  ACCESS, 10;
  NOT_GLOBAL, 11;
  PXN, 53;
  UXN, 54;
}
const INNER_SHARABLE: u64 = 0b11 << 8;
const ADDR_MASK: u64 = 0x0000_ffff_ffff_f000;

pub fn alloc_table() -> Option<NonNull<PageTable>> {
  let page =
    boot::allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, 1)
      .ok()?;
  unsafe {
    page.as_ptr().write_bytes(0, PAGE_SIZE);

    Some(core::mem::transmute::<NonNull<u8>, NonNull<PageTable>>(
      page,
    ))
  }
}

fn next_table(
  mut table: NonNull<PageTable>,
  idx: usize,
) -> Option<NonNull<PageTable>> {
  let entry = unsafe { &mut table.as_mut().entries[idx] };

  if *entry & VALID == 0 {
    let child = alloc_table()?;

    *entry = child.as_ptr() as u64 | VALID | TABLE_OR_PAGE;
    return Some(child);
  }

  if *entry & TABLE_OR_PAGE == 0 {
    return None;
  }

  NonNull::new((*entry & ADDR_MASK) as *mut PageTable)
}

pub unsafe fn map_page(
  root: NonNull<PageTable>,
  mapping: &MemoryMapping,
) -> Option<()> {
  // Ensure everything is page aligned
  if (mapping.page_size != PAGE_SIZE) ||
    !is_page_aligned(mapping.phys_base) ||
    !is_page_aligned(mapping.virt_base)
  {
    return None;
  }

  // Physical address must be within 40-bit space
  if mapping.phys_base >> 40 != 0 {
    return None;
  }

  // Get the page tables
  let l0_idx = (mapping.virt_base >> 39) & 0x1ff;
  let l1_idx = (mapping.virt_base >> 30) & 0x1ff;
  let l2_idx = (mapping.virt_base >> 21) & 0x1ff;
  let l3_idx = (mapping.virt_base >> 12) & 0x1ff;

  let l1 = next_table(root, l0_idx)?;
  let l2 = next_table(l1, l1_idx)?;
  let mut l3 = next_table(l2, l2_idx)?;

  let entry = &mut l3.as_mut().entries[l3_idx];
  if *entry & VALID != 0 {
    return None;
  }
  *entry = mapping.phys_base as u64 |
    VALID |
    TABLE_OR_PAGE |
    ACCESS |
    UXN |
    INNER_SHARABLE;

  Some(())
}
