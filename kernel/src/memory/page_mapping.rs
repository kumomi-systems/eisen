// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use eisen_common::{bitfield_ops, bitfields};

pub struct PageMapping {
  pub phys_addr: usize,
  pub virt_addr: usize,
  pub flags:     PageFlags,
}

pub struct PageFlags(u64);

impl PageFlags {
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
