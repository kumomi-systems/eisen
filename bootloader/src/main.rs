// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

#![allow(unsafe_op_in_unsafe_fn)]
#![no_main]
#![no_std]

mod arch;
mod kernel;
mod memory;
mod panic;

extern crate alloc;

use alloc::vec::Vec;

use uefi::boot::{image_handle, open_protocol_exclusive};
use uefi::prelude::*;
use uefi::proto::console::text::Output;
use uefi::proto::loaded_image::LoadedImage;

use crate::memory::alloc_stack;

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

  let mut page_mappings = Vec::new();
  page_mappings.append(&mut memory::gen_image_identity_map(&image).unwrap());
  page_mappings.append(
    &mut memory::gen_mem_map(
      kernel::embed_start(),
      bootinfo.kernel_vma() as usize,
      bootinfo.kernel_size() as usize,
    )
    .unwrap(),
  );
  page_mappings.append(
    &mut alloc_stack(
      bootinfo.stack_base() as usize,
      bootinfo.stack_limit() as usize,
    )
    .unwrap(),
  );

  unsafe {
    #[cfg(target_arch = "x86_64")]
    {
      let page_table_root =
        crate::arch::x86_64::memory::construct_page_tables(&page_mappings)
          .unwrap();
      let _ = uefi::boot::exit_boot_services(None);
      crate::arch::x86_64::handoff(
        page_table_root,
        bootinfo.stack_base() as usize,
        bootinfo.kernel_entry() as usize,
      )
    }
    #[cfg(target_arch = "aarch64")]
    {
      let page_table_roots =
        crate::arch::aarch64::memory::construct_page_tables(&page_mappings)
          .unwrap();
      let _ = uefi::boot::exit_boot_services(None);
      crate::arch::aarch64::handoff(
        page_table_roots,
        bootinfo.stack_base() as usize,
        bootinfo.kernel_entry() as usize,
      )
    }
  }
}
