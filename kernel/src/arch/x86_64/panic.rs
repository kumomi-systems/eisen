// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use core::panic::PanicInfo;

#[panic_handler]
#[doc(hidden)]
fn _panic(_panic_info: &PanicInfo) -> ! { loop {} }
