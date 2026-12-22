// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

#![allow(unsafe_op_in_unsafe_fn)]
#![no_main]
#![no_std]

mod arch;
mod args;
mod kernel;
mod memory;
mod panic;

extern crate alloc;

use eisen_common::kentry::KernelArgs;
use uefi::boot::{MemoryType, image_handle, open_protocol_exclusive};
use uefi::prelude::*;
use uefi::proto::console::text::Output;
use uefi::proto::loaded_image::LoadedImage;

use crate::args::{build_args, load_memory_map};

#[entry]
fn main() -> Status {
  // Splash text
  uefi::helpers::init().unwrap();
  let _ = uefi::system::with_stdout(Output::clear);
  uefi::println!("Eisen NativeBoot");

  let image = open_protocol_exclusive::<LoadedImage>(image_handle()).unwrap();
  let (image_base, _) = image.info();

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

  let (page_mappings, kernel_base, stack_base, kernel_args_base) =
    memory::generate_mappings(&bootinfo, &image);
  build_args(kernel_args_base as *mut KernelArgs, &bootinfo, &image);

  unsafe {
    core::ptr::copy(
      kernel::embed_start() as *const u8,
      kernel_base as *mut u8,
      bootinfo.kernel_size() as usize,
    );

    #[cfg(target_arch = "x86_64")]
    {
      let page_table_root =
        crate::arch::x86_64::memory::construct_page_tables(&page_mappings)
          .unwrap();
      let mmap = uefi::boot::exit_boot_services(Some(MemoryType::LOADER_CODE));
      load_memory_map(kernel_args_base as *mut KernelArgs, mmap);
      crate::arch::x86_64::handoff(
        page_table_root,
        stack_base,
        bootinfo.kernel_entry() as usize,
        kernel_args_base,
      )
    }
    #[cfg(target_arch = "aarch64")]
    {
      let page_table_roots =
        crate::arch::aarch64::memory::construct_page_tables(&page_mappings)
          .unwrap();
      let mmap = uefi::boot::exit_boot_services(Some(MemoryType::LOADER_CODE));
      load_memory_map(kernel_args_base as *mut KernelArgs, mmap);
      crate::arch::aarch64::handoff(
        page_table_roots,
        stack_base,
        bootinfo.kernel_entry() as usize,
        kernel_args_base,
      )
    }
  }
}
