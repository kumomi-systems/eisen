// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

pub mod memory;
mod paging;

pub unsafe fn handoff(
  page_table_root: usize,
  stack_base: usize,
  kernel_entry: usize,
  kernel_args: usize,
) -> ! {
  core::arch::asm!(
    "cli",                  // Clear interrupts
    "cld",                  // Clear direction flag

    "mov cr3, {pt_ptr}",    // Load page tables
    "mov rsp, {stack_ptr}", // Load stack
    "xor rbp, rbp",         // Clear previous stack ptr

    "call {entry_ptr}",     // Jump to kernel, args already in rdi!
    "ud2",                  // Trigger invalid opcode if we ever return

    pt_ptr = in(reg) page_table_root,
    stack_ptr = in(reg) stack_base,
    entry_ptr = in(reg) kernel_entry,
    in("rdi") kernel_args,

    options(noreturn)
  );
}
