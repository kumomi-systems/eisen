// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use crate::{bitfield_ops, bitfields};

/// The maximum number of memory regions that the kernel can map.
pub const MAX_MEMORY_REGIONS: usize = 1024;

/// The arguments that are passed into the kernel.
///
/// This structure should be totally owned and contain no virtual pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KernelArgs {
  /// The `BootInfo` of the current kernel.
  ///
  /// See also [`BootInfo`](crate::bootinfo::BootInfo).
  pub bootinfo:   crate::bootinfo::BootInfo,
  /// The memory regions mapped by firmware.
  pub memory_map: [MemoryRegion; MAX_MEMORY_REGIONS],
}

/// A Firmware-reported memory region.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegion {
  /// The base physical address of the region.
  pub base:  u64,
  /// The size of the region in bytes.
  pub size:  u64,
  /// The type of memory that this region is.
  pub kind:  MemoryRegionKind,
  /// The attributes that this region holds.
  pub attrs: MemoryRegionAttrs,
}

impl MemoryRegion {
  /// Produces a blank memory region, indicating a non-existent section.
  pub const fn blank() -> Self {
    Self {
      base:  0,
      size:  0,
      kind:  MemoryRegionKind::Reserved,
      attrs: MemoryRegionAttrs::NONE,
    }
  }
}

/// The types of memory that the kernel maps.
#[repr(u8)]
#[derive(Clone, Copy, Debug)]
pub enum MemoryRegionKind {
  /// Memory reserved by firmware or otherwise unknown.
  Reserved,
  /// Memory available for use.
  Usable,
  /// Memory unavailable for use.
  Unusable,
  /// Memory occupied by the bootloader.
  ///
  /// This can be freed upon kernel entry.
  Bootloader,
  /// Memory occupied by the kernel.
  Kernel,
  /// Memory occupied by the kernel's boot stack.
  KernelStack,
  /// Memory occupied by the kernel's arguments.
  KernelArgs,
  /// Memory occupied by the kernel's boot page tables.
  PageTables,
  /// Memory occupied by the firmware runtime.
  FirmwareRuntime,
  /// Memory occupied by ACPI configuration tables.
  ///
  /// This can be freed upon being read.
  ACPIReclaim,
  /// Memory occupied by ACPI to preserve state across sleep and wake cycles.
  ACPINonVolatile,
  /// Memory occupied by MMIO devices.
  MMIO,
  /// Memory occupied by MMIO ports.
  MMIOPort,
  /// Memory occupied by the framebuffer.
  Framebuffer,
  /// Memory that is both usable and non-volatile.
  Persistent,
}

/// Attributes for memory regions.
///
/// This is backed by a `u16`.
#[derive(Clone, Copy, Debug)]
pub struct MemoryRegionAttrs(u16);
impl MemoryRegionAttrs {
  /// Default options.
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
