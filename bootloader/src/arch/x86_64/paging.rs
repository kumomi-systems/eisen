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
  const ADDR_MASK: Self = Self(0x000f_ffff_ffff_f000);

  bitfields! {
    PRESENT, 0;
    WRITABLE, 1;
    USERMODE, 2;
    WRITE_THROUGH, 3;
    CACHE_DISABLE, 4;
    ACCESSED, 4;
    DIRTY, 6;
    PAT, 7;
    GLOBAL, 8;
    EXEC_DISABLE, 63;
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

  if !entry.test(PageTableEntry::PRESENT) {
    let child = alloc_table()?;

    *entry = PageTableEntry(child.as_ptr() as u64)
      .set(PageTableEntry::PRESENT)
      .set(PageTableEntry::WRITABLE);
    return Some(child);
  }

  if entry.test(PageTableEntry::PAT) {
    todo!("Handle huge pages")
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

  // Ensure that the virt address is 48 bits
  if ((mapping.virt_base as i64) << 16 >> 16) as usize != mapping.virt_base {
    return None;
  }

  // Ensure the physical base is a valid address
  if mapping.phys_base & !PageTableEntry::ADDR_MASK.0 as usize != 0 {
    return None;
  }

  // Get the page tables
  let pml4_idx = (mapping.virt_base >> 39) & 0x1ff;
  let pdpt_idx = (mapping.virt_base >> 30) & 0x1ff;
  let pd_idx = (mapping.virt_base >> 21) & 0x1ff;
  let pt_idx = (mapping.virt_base >> 12) & 0x1ff;

  let pdpt = next_table(root, pml4_idx)?;
  let pd = next_table(pdpt, pdpt_idx)?;
  let mut pt = next_table(pd, pd_idx)?;

  let entry = &mut pt.as_mut().entries[pt_idx];
  if entry.test(PageTableEntry::PRESENT) {
    return None;
  }
  *entry = PageTableEntry(mapping.phys_base as u64)
    .set(PageTableEntry::PRESENT)
    .set(PageTableEntry::WRITABLE);

  Some(())
}
