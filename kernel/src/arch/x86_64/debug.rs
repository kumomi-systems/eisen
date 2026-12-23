// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

// For use in QEMU only!

pub struct DebugConsole;

#[cfg(debug_assertions)]
impl core::fmt::Write for DebugConsole {
  fn write_str(&mut self, s: &str) -> core::fmt::Result {
    for c in s.bytes() {
      unsafe {
        core::arch::asm!(
          "out 0xe9, al",
          in("al") c,
          options(nomem, nostack, preserves_flags)
        );
      }
    }
    Ok(())
  }
}

#[cfg(debug_assertions)]
#[macro_export]
macro_rules! debug {
  ($($arg:tt)*) => {{
    use core::fmt::Write as _;
    core::write!($crate::arch::debug::DebugConsole, $($arg)*).unwrap()
  }};
}

#[cfg(debug_assertions)]
#[macro_export]
macro_rules! debugln {
  ($($arg:tt)*) => {{
    use core::fmt::Write as _;
    core::writeln!($crate::arch::debug::DebugConsole, $($arg)*).unwrap()
  }};
}

#[cfg(not(debug_assertions))]
#[macro_export]
macro_rules! debug {
  ($($arg:tt)*) => {{}};
}

#[cfg(not(debug_assertions))]
#[macro_export]
macro_rules! debugln {
  ($($arg:tt)*) => {{}};
}
