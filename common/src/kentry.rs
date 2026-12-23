// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use crate::{bitfield_ops, bitfields};

pub const MAX_MEMORY_REGIONS: usize = 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KernelArgs {
  pub bootinfo:   crate::bootinfo::BootInfo,
  pub memory_map: [MemoryRegion; MAX_MEMORY_REGIONS],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegion {
  pub base:  u64,
  pub size:  u64,
  pub kind:  MemoryRegionKind,
  pub attrs: MemoryRegionAttrs,
}

impl MemoryRegion {
  pub const fn blank() -> Self {
    Self {
      base:  0,
      size:  0,
      kind:  MemoryRegionKind::Reserved,
      attrs: MemoryRegionAttrs::NONE,
    }
  }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug)]
pub enum MemoryRegionKind {
  Reserved,
  Usable,
  Unusable,
  Bootloader,
  Kernel,
  KernelStack,
  KernelArgs,
  PageTables,
  FirmwareRuntime,
  ACPIReclaim,
  ACPINonVolatile,
  MMIO,
  MMIOPort,
  Framebuffer,
  Persistent,
}

#[derive(Clone, Copy, Debug)]
pub struct MemoryRegionAttrs(u16);
impl MemoryRegionAttrs {
  pub const NONE: Self = Self(0);

  bitfields!(
    UNCACHEABLE, 0;
    WRITE_COMBINE, 1;
    WRITE_THROUGH, 2;
    WRITE_BACK, 3;
    UNCACHABLE_EXPORTED, 4;
    WRITE_PROTECT, 5;
    READ_PROTECT, 6;
    EXECUTE_PROTECT, 7;
    NON_VOLATILE, 8;
    MORE_RELIABLE, 9;
    READ_ONLY, 10;
    SPECIAL_PURPOSE, 11;
    CPU_CRYPTO, 12;
    RUNTIME, 13;
    ISA_VALID, 14;
  );

  bitfield_ops!();
}
