// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

#[unsafe(no_mangle)]
#[unsafe(link_section = ".kentry")]
fn _kentry() -> ! { loop {} }
