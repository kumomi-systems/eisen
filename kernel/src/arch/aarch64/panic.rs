// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use core::panic::PanicInfo;

#[panic_handler]
fn _panic(_panic_info: &PanicInfo) -> ! { loop {} }
