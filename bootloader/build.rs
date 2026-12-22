// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use std::env;

fn main() {
  let kernel = env::var("KERNEL_IMAGE").expect("KERNEL_IMAGE must be set");

  println!("cargo::rerun-if-env-changed=KERNEL_IMAGE");
  println!("cargo::rerun-if-changed={kernel}");
}
