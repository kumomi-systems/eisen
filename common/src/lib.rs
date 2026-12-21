// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

#![no_std]

pub mod bootinfo;
pub mod kentry;

#[macro_export]
macro_rules! expose_member {
  ($member:ident, $type:ty) => {
    pub fn $member(&self) -> $type { self.$member }
  };
}

#[macro_export]
macro_rules! expose_members {
  ($($member:ident, $type:ty);+ $(;)?) => {
    $($crate::expose_member!($member, $type);)+
  };
}

#[macro_export]
macro_rules! bitfield {
  ($name:ident, $offset:literal, $backing_type:ty) => {
    const $name: $backing_type = 1 << $offset;
  };
}

#[macro_export]
macro_rules! bitfields {
  ($backing_type:ty, $($name:ident, $offset:literal);+ $(;)?) => {
    $($crate::bitfield!($name, $offset, $backing_type);)+
  };
}

#[macro_export]
macro_rules! size_assert {
  ($struct:ty, $size:literal) => {
    const _: () = assert!(core::mem::size_of::<$struct>() == $size);
  };
}
