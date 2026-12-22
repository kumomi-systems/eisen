// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

pub mod memory;
mod paging;

pub unsafe fn handoff(
  page_table_roots: memory::PageTablePtrs,
  stack_base: usize,
  kernel_entry: usize,
  kernel_args: usize,
) -> ! {
  // Configure MAIR_EL1 to describe attribute set 0 as normal, inner/outer
  // write-back cachable memory (all pages from the bootloader use this)
  const MAIR_EL1: u64 = 0xff;

  // Configure TCR_EL1 to have the following:
  // - T0SZ = T1SZ = 16
  // - Normal memory
  // - Inner write-back read-allocate write-allocate cacheable
  // - Outer write-back read-allocate write-allocate cacheable
  // - Inner shareable
  // - 4KB granularity
  // - 40-bit intermediate physical address size
  const TCR_EL1: u64 = 0x00000002b5103510;

  core::arch::asm!(
    "msr daifset, #15",     // Mask debug, SError, IRQ, and FIQ

    "mrs x9, sctlr_el1",    // Save current configuration
    "bic x10, x9, #1",      // Disable VMA translation
    "dsb sy",               // Data sync barrier
    "msr sctlr_el1, x10",   // Restore processor configuration
    "isb",                  // Instruction sync barrier

    "msr mair_el1, x1",     // Configure MAIR_EL1
    "msr tcr_el1, x2",      // Configure TCR_EL1
    "msr ttbr0_el1, x3",    // Install lower page tables
    "msr ttbr1_el1, x4",    // Install upper page tables
    "isb",                  // Synchronise installations

    "tlbi vmalle1",         // Flush TLB
    "dsb sy",               // Data synchronise
    "isb",                  // Synchronise flush

    "bic x9, x9, #0x80000", // Clear WXN
    "orr x9, x9, #1",       // Enable EL10 MMU
    "msr sctlr_el1, x9",    // Set processor configuration
    "isb",                  // Instruction sync barrier

    "mov sp, x5",           // Load stack
    "mov fp, xzr",          // Clear frame pointer
    "mov lr, xzr",          // Clear link register

    "br x6",                // Jump to kernel, args already in x0!

    in("x0") kernel_args,
    in("x1") MAIR_EL1,
    in("x2") TCR_EL1,
    in("x3") page_table_roots.lower,
    in("x4") page_table_roots.upper,
    in("x5") stack_base,
    in("x6") kernel_entry,

    options(noreturn)
  );
}
