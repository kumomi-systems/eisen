// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

#[cfg(target_arch = "aarch64")]
/// Architecture-specific code for `aarch64`.
pub mod aarch64;
#[cfg(target_arch = "x86_64")]
/// Architecture-specific code for `x86_64`.
pub mod x86_64;

#[cfg(target_arch = "aarch64")]
pub use aarch64::*;
#[cfg(target_arch = "x86_64")]
pub use x86_64::*;
