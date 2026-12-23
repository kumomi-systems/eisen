// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use eisen_common::{bitfield_ops, bitfields};

/// Associates physical and virtual addresses and their properties.
pub struct PageMapping {
  /// The physical address of the mapped page.
  pub phys_addr: usize,
  /// The virtual address of the mapped page.
  pub virt_addr: usize,
  /// The properties of the page.
  ///
  /// See also [`PageFlags`]
  pub flags:     PageFlags,
}

/// Properties of a mapped page.
pub struct PageFlags(u64);

impl PageFlags {
  /// Indicates the page size is 4K.
  const SIZE_4K: u64 = (0b11) << 63;

  bitfields!(
    READ, 0;    // Page is readable
    WRITE, 1;   // Page is writable
    EXECUTE, 2; // Page is executable
    USER, 3;    // Page can be accessed in userspace
    GLOBAL, 4;  // Page should be retained in address-space switches
  );

  bitfield_ops!();
}
