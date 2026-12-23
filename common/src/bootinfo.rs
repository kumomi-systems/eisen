// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use core::mem::offset_of;

use crate::{bitfield_ops, bitfields, expose_members, size_assert};

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "alloc")]
use alloc::{format, string::String, vec::Vec};

use crc::{self, CRC_32_ISO_HDLC};

/// Kernel metadata used during boot and kernel initialisation.
///
/// # Layout
///
/// This structure uses `#[repr(C, packed)]` and is 512 bytes in size. Access to
/// its fields should be done by using helper methods.
///
/// # Validation
///
/// This structure can be checked using [`BootInfo::validate`].
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct BootInfo {
  /// A magic number, the string `Eisen\0`.
  ///
  /// See also [`BootInfo::MAGIC_START`].
  magic_start:    [u8; 6],
  /// The size of the `BootInfo` header.
  header_size:    u16,
  /// The version of the `BootInfo` header.
  header_version: u8,
  /// Reserved.
  res_0_0:        [u8; 7],
  /// A UUID unique to this kernel.
  install_uuid:   [u8; 16],
  /// The size of each section in `BootInfo`.
  section_size:   u8,
  /// Reserved.
  res_0_1:        [u8; 3],
  /// The year this kernel was built.
  year_built:     u16,
  /// The month this kernel was built.
  month_built:    u8,
  /// The day this kernel was built.
  day_built:      u8,
  /// The major version of this kernel.
  version_major:  u8,
  /// The minor version of this kernel.
  version_minor:  u8,
  /// The patch version of this kernel.
  version_patch:  u8,
  /// This kernel's version flags.
  version_flags:  VersionFlags,
  /// Reserved.
  res_0_2:        [u8; 4],
  /// This kernel's codename.
  codename:       [u8; 16],
  /// Bytes 1 and 2 of the Eisen UUID, `0x9459`.
  uuid0:          u16,
  /// Reserved.
  res_1_0:        [u8; 6],
  /// The virtual memory address this kernel should be loaded to.
  kernel_vma:     u64,
  /// The size of this kernel in bytes (includes `BootInfo`).
  kernel_size:    u64,
  /// The virtual memory address that the kernel's entry point should appear
  /// at.
  kernel_entry:   u64,
  /// The size of the stack to be used by this kernel, in bytes.
  stack_size:     u32,
  /// Reserved.
  res_1_1:        [u8; 28],
  /// Bytes 3 and 4 of the Eisen UUID, `0x5C96`.
  uuid1:          u16,
  /// Reserved.
  res_2_0:        [u8; 62],
  /// Bytes 5 and 6 of the Eisen UUID, `0xBD12`.
  uuid2:          u16,
  /// Reserved.
  res_3_0:        [u8; 62],
  /// Bytes 7 and 8 of the Eisen UUID, `0x40E1`.
  uuid3:          u16,
  /// Reserved.
  res_4_0:        [u8; 62],
  /// Bytes 9 and 10 of the Eisen UUID, `0xA7FB`.
  uuid4:          u16,
  /// Reserved.
  res_5_0:        [u8; 62],
  /// Bytes 11 and 12 of the Eisen UUID, `0x61C5`.
  uuid5:          u16,
  /// Reserved.
  res_6_0:        [u8; 62],
  /// Bytes 13 and 14 of the Eisen UUID, `0x0F3D`.
  uuid6:          u16,
  /// Reserved.
  res_7_0:        [u8; 46],
  /// Bytes 15 and 16 of the Eisen UUID, `0xCA9A`.
  uuid7:          u16,
  /// Reserved.
  res_8_0:        [u8; 2],
  /// CRC32 checksum of `BootInfo`, uses the CRC-32/ISO-HDLC algorithm.
  ///
  /// When calculating the checksum of this entire header, this field should be
  /// set to zero.
  checksum:       u32,
  /// A magic number, the string `InfoEnd\x1A`.
  ///
  /// See also [`BootInfo::MAGIC_END`].
  magic_end:      [u8; 8],
}
size_assert!(BootInfo, 0x200);

/// Kernel version flags.
#[derive(Clone, Copy)]
pub struct VersionFlags(u8);
impl VersionFlags {
  bitfields!(
    // Bitflag indicating this kernel is an alpha version.
    ALPHA, 0;
    // Bitflag indicating this kernel is an beta version.
    BETA, 1;
    // Bitflag indicating this kernel is release candidate.
    RC, 2;
    // Bitflag indicating this kernel is experimental.
    EXPERIMENTAL, 3;
  );

  bitfield_ops!();
}

/// An error was encountered when validating a `BootInfo` header.
#[derive(Debug)]
pub enum BootInfoInvalidError {
  /// The opening magic number does not match `Eisen\0`.
  MagicStart,
  /// The closing magic number does not match `InfoEnd\x1A`.
  MagicEnd,
  /// No installation UUID has been supplied.
  Unsigned,
  /// The embedded Eisen UUID does not match the expected UUID.
  EisenUUID,
  /// CRC-32 checksum failed.
  Hash,
}

impl BootInfo {
  /// The hashing algorithm used by `BootInfo`, CRC-32/ISO-HLDC.
  pub const CRC32_HASHER: crc::Crc<u32> =
    crc::Crc::<u32>::new(&CRC_32_ISO_HDLC);
  /// The Eisen UUID, `94595c96-bd12-40e1-a7fb-61c50f3dca9a`
  const EISEN_UUID: [u8; 16] = [
    0x94, 0x59, 0x5c, 0x96, // 94595c96
    0xbd, 0x12, // bd12
    0x40, 0xe1, // 40e1
    0xa7, 0xfb, // a7fb
    0x61, 0xc5, 0x0f, 0x3d, 0xca, 0x9a, // 61c50f3dca9a
  ];
  /// The end magic number, `InfoEnd\x1A`.
  const MAGIC_END: [u8; 8] = *b"InfoEnd\x1A";
  /// The start magic number, `Eisen\0`.
  const MAGIC_START: [u8; 6] = *b"Eisen\0";

  // Exposes `BootInfo` fields.
  expose_members!(
    header_size,    u16;
    header_version, u8;
    section_size,   u8;
    year_built,     u16;
    month_built,    u8;
    day_built,      u8;
    version_major,  u8;
    version_minor,  u8;
    version_patch,  u8;
    version_flags,  VersionFlags;
    codename,       [u8; 16];
    kernel_vma,     u64;
    kernel_size,    u64;
    kernel_entry,   u64;
    stack_size,     u32;
    checksum,       u32;
  );

  /// Computes the offset of [`BootInfo.kernel_entry`] relative to the start of
  /// the struct.
  pub fn kernel_entry_addr_offset() -> usize {
    offset_of!(BootInfo, kernel_entry)
  }

  /// Validates a `BootInfo` struct.
  ///
  /// It is essential that `BootInfo` be well-formed before loading the kernel.
  /// This method will ensure this by checking magic numbers, the installation
  /// UUID, and the checksum of the struct.
  ///
  /// See also [`BootInfoInvalidError`]
  pub fn validate(&self) -> Option<BootInfoInvalidError> {
    let mut patient = self.clone();

    // Check start magic number
    if patient.magic_start != Self::MAGIC_START {
      return Some(BootInfoInvalidError::MagicStart);
    }

    // Check end magic number
    if patient.magic_end != Self::MAGIC_END {
      return Some(BootInfoInvalidError::MagicEnd);
    }

    // Check signature
    if patient.install_uuid == [0; 16] {
      return Some(BootInfoInvalidError::Unsigned);
    }

    // Check Eisen UUID
    let mut uuid_buffer: [u8; 16] = [0; 16];
    unsafe {
      *(uuid_buffer.as_mut_ptr().add(0x00) as *mut u16) = self.uuid0.to_be();
      *(uuid_buffer.as_mut_ptr().add(0x02) as *mut u16) = self.uuid1.to_be();
      *(uuid_buffer.as_mut_ptr().add(0x04) as *mut u16) = self.uuid2.to_be();
      *(uuid_buffer.as_mut_ptr().add(0x06) as *mut u16) = self.uuid3.to_be();
      *(uuid_buffer.as_mut_ptr().add(0x08) as *mut u16) = self.uuid4.to_be();
      *(uuid_buffer.as_mut_ptr().add(0x0a) as *mut u16) = self.uuid5.to_be();
      *(uuid_buffer.as_mut_ptr().add(0x0c) as *mut u16) = self.uuid6.to_be();
      *(uuid_buffer.as_mut_ptr().add(0x0e) as *mut u16) = self.uuid7.to_be();
    }
    if uuid_buffer != Self::EISEN_UUID {
      return Some(BootInfoInvalidError::EisenUUID);
    }

    // Compare CRC32 checksums
    patient.checksum = 0;
    if Self::CRC32_HASHER.checksum(&unsafe {
      core::mem::transmute::<Self, [u8; size_of::<BootInfo>()]>(patient)
    }) != self.checksum
    {
      return Some(BootInfoInvalidError::Hash);
    }

    None
  }

  /// Produces a string that describes the kernel's version.
  ///
  /// The resulting string is of the form:
  ///
  /// `<maj>.<min>.<patch> "<codename>" [<flags>]`
  ///
  /// # Panics
  ///
  /// This method will panic if the codename is not UTF-8.
  #[cfg(feature = "alloc")]
  pub fn version_info(&self) -> String {
    let mut version_labels: Vec<&str> = Vec::new();

    if self.version_flags.test(VersionFlags::ALPHA) {
      version_labels.push("alpha");
    }
    if self.version_flags.test(VersionFlags::BETA) {
      version_labels.push("beta");
    }
    if self.version_flags.test(VersionFlags::RC) {
      version_labels.push("rc");
    }
    if self.version_flags.test(VersionFlags::EXPERIMENTAL) {
      version_labels.push("experimental");
    }

    let version_labels_pretty = if version_labels.is_empty() {
      ""
    }
    else {
      &format!("[ {} ]", version_labels.join(" "))
    };

    format!(
      "{}.{}.{} \"{}\" {}",
      self.version_major,
      self.version_minor,
      self.version_patch,
      String::from_utf8_lossy(&self.codename).trim_end_matches('\0'),
      version_labels_pretty
    )
  }

  /// Produces the date this kernel was built in ISO-8601 format.
  #[cfg(feature = "alloc")]
  pub fn date(&self) -> String {
    let year = self.year_built;
    let month = self.month_built;
    let day = self.day_built;
    format!("{:#04}-{:#02}-{:#02}", year, month, day)
  }

  /// Produces the installation UUID of this kernel in standard format.
  #[cfg(feature = "alloc")]
  pub fn uuid_pretty(&self) -> String {
    let u = self.install_uuid;

    format!(
      "{:02X}{:02X}{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:\
       02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
      u[0x0],
      u[0x1],
      u[0x2],
      u[0x3],
      u[0x4],
      u[0x5],
      u[0x6],
      u[0x7],
      u[0x8],
      u[0x9],
      u[0xa],
      u[0xb],
      u[0xc],
      u[0xd],
      u[0xe],
      u[0xf]
    )
  }

  /// Produces a string giving the size of the kernel in human-readable format.
  #[cfg(feature = "alloc")]
  pub fn kernel_size_pretty(&self) -> String {
    let kernel_size = self.kernel_size;
    let kernel_size_adjusted: u64;
    let kernel_size_unit: char;

    match kernel_size {
      0..0x400 => {
        kernel_size_adjusted = kernel_size;
        kernel_size_unit = 'B';
      },
      0x400..0x100000 => {
        kernel_size_adjusted = kernel_size / 0x400;
        kernel_size_unit = 'K';
      },
      0x100000..0x40000000 => {
        kernel_size_adjusted = kernel_size / 0x100000;
        kernel_size_unit = 'M';
      },
      0x40000000..=u64::MAX => {
        kernel_size_adjusted = kernel_size / 0x40000000;
        kernel_size_unit = 'G';
      },
    }

    format!("{}{}", kernel_size_adjusted, kernel_size_unit)
  }
}
