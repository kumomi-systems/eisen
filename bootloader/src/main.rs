// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

#![allow(unsafe_op_in_unsafe_fn)]
#![no_main]
#![no_std]

mod kernel;
mod panic;

use eisen_common::bootinfo::BootInfo;
use eisen_common::kentry::KernelArgs;
use uefi::boot::{PAGE_SIZE, image_handle, open_protocol_exclusive};
use uefi::prelude::*;
use uefi::proto::console::text::Output;
use uefi::proto::loaded_image::LoadedImage;

#[entry]
fn main() -> Status {
  // Splash text
  uefi::helpers::init().unwrap();
  let _ = uefi::system::with_stdout(Output::clear);
  uefi::println!("Eisen NativeBoot");

  let image = open_protocol_exclusive::<LoadedImage>(image_handle()).unwrap();
  let (image_base, image_size) = image.info();

  // Get boot info and validate
  let bootinfo = unsafe { *kernel::bootinfo() };
  let valid_status = bootinfo.validate();
  if valid_status.is_some() {
    uefi::println!("Invalid BootInfo: {:?}", valid_status.unwrap());
    return Status::ABORTED;
  }

  // Print select bootinfo
  uefi::println!(
    r#"--- Product Information ---
  Version:      {}
  UUID:         {}
  Date Built:   {}
  Checksum:     {:08x}
"#,
    bootinfo.version_info(),
    bootinfo.uuid_pretty(),
    bootinfo.date(),
    bootinfo.checksum()
  );
  uefi::println!(
    r#"--- Kernel Information ---
  Image Base:   {:#018x}
  Kernel Size:  {}
  VMA:          {:#018x}
  Entry Point:  {:#018x}
"#,
    image_base as usize,
    bootinfo.kernel_size_pretty(),
    bootinfo.kernel_vma(),
    bootinfo.kernel_entry() as usize
  );

  unsafe {
    uefi::boot::exit_boot_services(None);
  }
  loop {}

  Status::SUCCESS
}
