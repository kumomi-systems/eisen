// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

extern crate alloc;
use alloc::vec::Vec;

use eisen_common::bootinfo::BootInfo;
use eisen_common::kentry::KernelArgs;
use uefi::boot::{
  AllocateType,
  MemoryType,
  PAGE_SIZE,
  ScopedProtocol,
  allocate_pages,
};
use uefi::proto::loaded_image::LoadedImage;

pub const MEMORY_TYPE_KERNEL: MemoryType = MemoryType::custom(0xe105_0001);
pub const MEMORY_TYPE_KERNELSTACK: MemoryType = MemoryType::custom(0xe105_0002);
pub const MEMORY_TYPE_KERNELARGS: MemoryType = MemoryType::custom(0xe105_0003);
pub const MEMORY_TYPE_PAGETABLES: MemoryType = MemoryType::custom(0xe105_0011);

pub struct MemoryMapping {
  pub page_size: usize,
  pub phys_base: usize,
  pub virt_base: usize,
}

pub fn is_page_aligned(addr: usize) -> bool { addr % PAGE_SIZE == 0 }

pub fn gen_mem_map(
  phys_base: usize,
  virt_base: usize,
  size: usize,
) -> Option<Vec<MemoryMapping>> {
  if !is_page_aligned(phys_base) || !is_page_aligned(virt_base) || size == 0 {
    return None;
  }

  phys_base.checked_add(size - 1)?;
  virt_base.checked_add(size - 1)?;

  let mut mappings = Vec::new();
  for offset in (0..size).step_by(PAGE_SIZE) {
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

pub fn generate_mappings(
  bootinfo: &BootInfo,
  image: &ScopedProtocol<LoadedImage>,
) -> (Vec<MemoryMapping>, usize, usize, usize) {
  let kernel_base = allocate_pages(
    AllocateType::AnyPages,
    MEMORY_TYPE_KERNEL,
    (bootinfo.kernel_size() as usize + (PAGE_SIZE - 1)) / PAGE_SIZE,
  )
  .unwrap()
  .as_ptr() as usize;

  const STACK_PAGES: usize =
    4 + ((size_of::<KernelArgs>() + PAGE_SIZE - 1) / PAGE_SIZE);
  let stack_limit = allocate_pages(
    AllocateType::AnyPages,
    MEMORY_TYPE_KERNELSTACK,
    STACK_PAGES,
  )
  .unwrap()
  .as_ptr() as usize;
  unsafe {
    (stack_limit as *mut u8).write_bytes(0, STACK_PAGES * PAGE_SIZE);
  }

  const KERNEL_ARGS_PAGES: usize =
    (size_of::<KernelArgs>() + (PAGE_SIZE - 1)) / PAGE_SIZE;
  let kernel_args_base = allocate_pages(
    AllocateType::AnyPages,
    MEMORY_TYPE_KERNELARGS,
    KERNEL_ARGS_PAGES,
  )
  .unwrap()
  .as_ptr() as usize;

  let mut page_mappings = Vec::new();
  page_mappings.append(&mut gen_image_identity_map(&image).unwrap());
  page_mappings.append(
    &mut gen_mem_map(
      kernel_base,
      bootinfo.kernel_vma() as usize,
      bootinfo.kernel_size() as usize,
    )
    .unwrap(),
  );
  page_mappings.append(
    &mut gen_mem_map(stack_limit, stack_limit, STACK_PAGES * PAGE_SIZE)
      .unwrap(),
  );
  page_mappings.append(
    &mut gen_mem_map(
      kernel_args_base,
      kernel_args_base,
      KERNEL_ARGS_PAGES * PAGE_SIZE,
    )
    .unwrap(),
  );

  (
    page_mappings,
    kernel_base,
    stack_limit + (STACK_PAGES * PAGE_SIZE),
    kernel_args_base,
  )
}
