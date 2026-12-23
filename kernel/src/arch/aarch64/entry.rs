// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use eisen_common::kentry::KernelArgs;

use crate::debugln;

/// The entry point for the aarch64 kernel.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".kentry")]
unsafe extern "C" fn _kentry(args: *const KernelArgs) -> ! {
  let args = unsafe { *args };
  debugln!("Entered aarch64 _kentry");
  debugln!("Bootinfo checksum: {}", args.bootinfo.checksum());

  for e in args.memory_map.iter() {
    debugln!(
      "{:#018x}: {:#018x} bytes of {:?}, attrs {:x?}",
      e.base,
      e.size,
      e.kind,
      e.attrs
    );
  }
  loop {}
}
