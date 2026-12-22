// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use eisen_common::bootinfo::BootInfo;
use eisen_common::kentry::{
  KernelArgs,
  MAX_MEMORY_REGIONS,
  MemoryRegion,
  MemoryRegionAttrs,
  MemoryRegionKind,
};
use uefi::boot::{MemoryAttribute, MemoryType, PAGE_SIZE, ScopedProtocol};
use uefi::mem::memory_map::{MemoryMap, MemoryMapOwned};
use uefi::proto::loaded_image::LoadedImage;

use crate::memory::{
  MEMORY_TYPE_KERNEL,
  MEMORY_TYPE_KERNELARGS,
  MEMORY_TYPE_KERNELSTACK,
  MEMORY_TYPE_PAGETABLES,
};

pub fn build_args(
  kernel_args_base: *mut KernelArgs,
  bootinfo: &BootInfo,
  image: &ScopedProtocol<LoadedImage>,
) {
  let args = KernelArgs {
    bootinfo:   *bootinfo,
    memory_map: [MemoryRegion::blank(); MAX_MEMORY_REGIONS],
  };

  unsafe {
    *kernel_args_base = args;
  }
}

pub fn load_memory_map(
  kernel_args_base: *mut KernelArgs,
  mmap: MemoryMapOwned,
) {
  let args = unsafe { &mut *kernel_args_base };
  for (idx, mmap_entry) in mmap.entries().enumerate() {
    args.memory_map[idx] = MemoryRegion {
      base:  mmap_entry.phys_start,
      size:  mmap_entry.page_count * PAGE_SIZE as u64,
      kind:  translate_memory_type(&mmap_entry.ty),
      attrs: translate_memory_attrs(&mmap_entry.att),
    }
  }
}

fn translate_memory_type(ty: &MemoryType) -> MemoryRegionKind {
  match *ty {
    MemoryType::RESERVED => MemoryRegionKind::Reserved,
    MemoryType::LOADER_CODE => MemoryRegionKind::Bootloader,
    MemoryType::LOADER_DATA => MemoryRegionKind::Bootloader,
    MemoryType::BOOT_SERVICES_CODE => MemoryRegionKind::Usable,
    MemoryType::BOOT_SERVICES_DATA => MemoryRegionKind::Usable,
    MemoryType::RUNTIME_SERVICES_CODE => MemoryRegionKind::FirmwareRuntime,
    MemoryType::RUNTIME_SERVICES_DATA => MemoryRegionKind::FirmwareRuntime,
    MemoryType::CONVENTIONAL => MemoryRegionKind::Usable,
    MemoryType::UNUSABLE => MemoryRegionKind::Unusable,
    MemoryType::ACPI_RECLAIM => MemoryRegionKind::ACPIReclaim,
    MemoryType::ACPI_NON_VOLATILE => MemoryRegionKind::ACPINonVolatile,
    MemoryType::MMIO => MemoryRegionKind::MMIO,
    MemoryType::MMIO_PORT_SPACE => MemoryRegionKind::MMIOPort,
    MemoryType::PERSISTENT_MEMORY => MemoryRegionKind::Persistent,
    MemoryType::UNACCEPTED => MemoryRegionKind::Unusable,
    MEMORY_TYPE_KERNEL => MemoryRegionKind::Kernel,
    MEMORY_TYPE_KERNELARGS => MemoryRegionKind::KernelArgs,
    MEMORY_TYPE_KERNELSTACK => MemoryRegionKind::KernelStack,
    MEMORY_TYPE_PAGETABLES => MemoryRegionKind::PageTables,
    _ => MemoryRegionKind::Reserved,
  }
}

fn translate_memory_attrs(attrs: &MemoryAttribute) -> MemoryRegionAttrs {
  let mut ret = MemoryRegionAttrs::NONE;

  macro_rules! map_attr {
    ($prop:ident) => {
      if attrs.contains(MemoryAttribute::$prop) {
        ret = ret.set(MemoryRegionAttrs::$prop);
      }
    };
  }

  map_attr!(UNCACHEABLE);
  map_attr!(WRITE_COMBINE);
  map_attr!(WRITE_THROUGH);
  map_attr!(WRITE_BACK);
  map_attr!(UNCACHABLE_EXPORTED);
  map_attr!(WRITE_PROTECT);
  map_attr!(READ_PROTECT);
  map_attr!(EXECUTE_PROTECT);
  map_attr!(NON_VOLATILE);
  map_attr!(MORE_RELIABLE);
  map_attr!(READ_ONLY);
  map_attr!(SPECIAL_PURPOSE);
  map_attr!(CPU_CRYPTO);
  map_attr!(RUNTIME);
  map_attr!(ISA_VALID);

  ret
}
