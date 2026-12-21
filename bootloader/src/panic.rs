// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
  match info.location() {
    Some(location) => {
      uefi::println!(
        "[PANIC] @ {}:{} - {}",
        location.file(),
        location.line(),
        info.message()
      );
    },
    None => {
      uefi::println!("[PANIC] - {}", info.message());
    },
  }
  loop {}
}
