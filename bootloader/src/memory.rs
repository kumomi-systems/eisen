// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

extern crate alloc;
use alloc::vec::Vec;

use uefi::boot::{self, AllocateType, MemoryType, PAGE_SIZE, ScopedProtocol};
use uefi::proto::loaded_image::LoadedImage;

pub struct MemoryMapping {
  pub page_size: usize,
  pub phys_base: usize,
  pub virt_base: usize,
}

pub fn is_page_aligned(addr: usize) -> bool { addr % PAGE_SIZE == 0 }

pub fn gen_mem_map(
  phys_base: usize,
  virt_base: usize,
  image_size: usize,
) -> Option<Vec<MemoryMapping>> {
  if !is_page_aligned(phys_base) ||
    !is_page_aligned(virt_base) ||
    image_size == 0
  {
    return None;
  }

  phys_base.checked_add(image_size - 1)?;
  virt_base.checked_add(image_size - 1)?;

  let mut mappings = Vec::new();
  for offset in (0..image_size).step_by(PAGE_SIZE) {
    mappings.push(MemoryMapping {
      page_size: PAGE_SIZE,
      phys_base: phys_base + offset,
      virt_base: virt_base + offset,
    });
  }

  Some(mappings)
}

pub fn gen_image_identity_map(
  image: &ScopedProtocol<LoadedImage>,
) -> Option<Vec<MemoryMapping>> {
  let (image_base, image_size) = image.info();
  gen_mem_map(
    image_base as usize,
    image_base as usize,
    image_size as usize,
  )
}

pub fn alloc_stack(
  stack_base: usize,
  stack_limit: usize,
) -> Option<Vec<MemoryMapping>> {
  if !is_page_aligned(stack_base) || !is_page_aligned(stack_limit) {
    return None;
  }

  let stack_size = stack_base - stack_limit;
  let pages = (stack_size + (PAGE_SIZE - 1)) / PAGE_SIZE;

  let phys_base = boot::allocate_pages(
    AllocateType::AnyPages,
    MemoryType::LOADER_DATA,
    pages,
  )
  .ok()?;

  unsafe {
    phys_base.as_ptr().write_bytes(0, stack_size);
  }

  gen_mem_map(phys_base.as_ptr() as usize, stack_limit, stack_size)
}

pub fn construct_page_tables(mappings: &Vec<MemoryMapping>) -> Option<usize> {
  #[cfg(target_arch = "x86_64")]
  {
    crate::arch::x86_64::memory::construct_page_tables(mappings)
  }
  #[cfg(target_arch = "aarch64")]
  {
    crate::arch::aarch64::memory::construct_page_tables(mappings)
  }
}
