// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
extern "C" fn _kentry() -> ! { loop {} }

#[panic_handler]
fn _panic(_panic_info: &PanicInfo) -> ! { loop {} }
