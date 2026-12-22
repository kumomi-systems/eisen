// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use core::ptr::NonNull;

use eisen_common::{bitfield_ops, bitfields, size_assert};
use uefi::boot::{self, AllocateType, PAGE_SIZE};

use crate::memory::{MEMORY_TYPE_PAGETABLES, MemoryMapping, is_page_aligned};

#[repr(C, align(0x1000))]
pub struct PageTable {
  entries: [PageTableEntry; 512],
}
size_assert!(PageTable, 0x1000);

struct PageTableEntry(u64);
impl PageTableEntry {
  const ADDR_MASK: Self = Self(0x0000_ffff_ffff_f000);
  const INNER_SHARABLE: Self = Self(0b11 << 8);

  bitfields! {
    VALID, 0;
    TABLE_OR_PAGE, 1;
    ACCESS, 10;
    NOT_GLOBAL, 11;
    PXN, 53;
    UXN, 54;
  }

  bitfield_ops!();
}

pub fn alloc_table() -> Option<NonNull<PageTable>> {
  let page =
    boot::allocate_pages(AllocateType::AnyPages, MEMORY_TYPE_PAGETABLES, 1)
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

  if !entry.test(PageTableEntry::VALID) {
    let child = alloc_table()?;

    *entry = PageTableEntry(child.as_ptr() as u64)
      .set(PageTableEntry::VALID)
      .set(PageTableEntry::TABLE_OR_PAGE);
    return Some(child);
  }

  if !entry.test(PageTableEntry::TABLE_OR_PAGE) {
    return None;
  }

  NonNull::new(entry.mask(PageTableEntry::ADDR_MASK).0 as *mut PageTable)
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
  if entry.test(PageTableEntry::VALID) {
    return None;
  }
  *entry = PageTableEntry(mapping.phys_base as u64)
    .set(PageTableEntry::VALID)
    .set(PageTableEntry::TABLE_OR_PAGE)
    .set(PageTableEntry::ACCESS)
    .set(PageTableEntry::UXN)
    .set(PageTableEntry::INNER_SHARABLE);

  Some(())
}
