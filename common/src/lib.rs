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
  ($name:ident, $offset:expr) => {
    pub const $name: Self = Self(1 << $offset);
  };
}

#[macro_export]
macro_rules! bitfields {
  ($($name:ident, $offset:expr);+ $(;)?) => {
    $($crate::bitfield!($name, $offset);)+
  };
}

#[macro_export]
macro_rules! bitfield_ops {
  () => {
    pub const fn test(&self, flag: Self) -> bool { self.0 & flag.0 == flag.0 }
    pub const fn set(&self, flag: Self) -> Self { Self(self.0 | flag.0) }
    pub const fn clear(&self, flag: Self) -> Self { Self(self.0 & !flag.0) }
    pub const fn mask(&self, flag: Self) -> Self { Self(self.0 & flag.0) }
  };
}

#[macro_export]
macro_rules! size_assert {
  ($struct:ty, $size:literal) => {
    const _: () = assert!(core::mem::size_of::<$struct>() == $size);
  };
}
