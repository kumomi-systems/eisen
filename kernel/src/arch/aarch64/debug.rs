// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

// For use in QEMU only!

/// An empty struct that attaches to the debug console. This is only designed to
/// operate on virtualised QEMU hardware.
pub struct DebugConsole;

#[cfg(debug_assertions)]
impl core::fmt::Write for DebugConsole {
  fn write_str(&mut self, s: &str) -> core::fmt::Result {
    for c in s.as_bytes() {
      unsafe {
        core::arch::asm!(
          "hlt #0xf000",
          inout("x0") 0x03usize => _,
          in("x1") c as *const u8,
          options(nostack)
        );
      }
    }
    Ok(())
  }
}

#[cfg(debug_assertions)]
/// Prints a string to the debug console.
///
/// If built in `release` mode, this will not be compiled.
#[macro_export]
macro_rules! debug {
  ($($arg:tt)*) => {{
    use core::fmt::Write as _;
    core::write!($crate::arch::debug::DebugConsole, $($arg)*).unwrap()
  }};
}

#[cfg(debug_assertions)]
/// Prints a string to the debug console, followed by a newline.
///
/// If built in `release` mode, this will not be compiled.
#[macro_export]
macro_rules! debugln {
  ($($arg:tt)*) => {{
    use core::fmt::Write as _;
    core::writeln!($crate::arch::debug::DebugConsole, $($arg)*).unwrap()
  }};
}

#[cfg(not(debug_assertions))]
/// Prints a string to the debug console.
///
/// If built in `release` mode, this will not be compiled.
#[macro_export]
macro_rules! debug {
  ($($arg:tt)*) => {{}};
}

#[cfg(not(debug_assertions))]
/// Prints a string to the debug console, followed by a newline.
///
/// If built in `release` mode, this will not be compiled.
#[macro_export]
macro_rules! debugln {
  ($($arg:tt)*) => {{}};
}
