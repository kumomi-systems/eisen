// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

#![no_main]
#![no_std]

mod kernel;

use core::panic::PanicInfo;

use uefi::prelude::*;
use uefi::proto::console::text::Output;

#[entry]
fn main() -> Status {
  // Basic init
  uefi::helpers::init().unwrap();
  let _ = uefi::system::with_stdout(Output::clear);
  uefi::println!("Eisen NativeBoot version {}", env!("CARGO_PKG_VERSION"));

  Status::SUCCESS
}

#[panic_handler]
fn _panic(_panic_info: &PanicInfo) -> ! { loop {} }
