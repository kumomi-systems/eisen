// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) Kumomi Systems 2026

use core::mem::offset_of;

use crate::{expose_members, size_assert};

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "alloc")]
use alloc::{format, string::String, vec::Vec};

use crc::{self, CRC_32_ISO_HDLC};

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct BootInfo {
  magic_start:    [u8; 6],
  header_size:    u16,
  header_version: u8,
  res_0_0:        [u8; 7],
  install_uuid:   [u8; 16],
  section_size:   u8,
  res_0_1:        [u8; 3],
  year_built:     u16,
  month_built:    u8,
  day_built:      u8,
  version_major:  u8,
  version_minor:  u8,
  version_patch:  u8,
  version_flags:  u8,
  res_0_2:        [u8; 4],
  codename:       [u8; 16],
  uuid0:          u16,
  res_1_0:        [u8; 6],
  kernel_vma:     u64,
  kernel_size:    u64,
  kernel_entry:   u64,
  stack_top:      u64,
  stack_bottom:   u64,
  res_1_1:        [u8; 16],
  uuid1:          u16,
  res_2_0:        [u8; 62],
  uuid2:          u16,
  res_3_0:        [u8; 62],
  uuid3:          u16,
  res_4_0:        [u8; 62],
  uuid4:          u16,
  res_5_0:        [u8; 62],
  uuid5:          u16,
  res_6_0:        [u8; 62],
  uuid6:          u16,
  res_7_0:        [u8; 46],
  uuid7:          u16,
  res_8_0:        [u8; 2],
  checksum:       u32,
  magic_end:      [u8; 8],
}
size_assert!(BootInfo, 0x200);

#[derive(Debug)]
pub enum BootInfoInvalidError {
  MagicStart,
  MagicEnd,
  Unsigned,
  EisenUUID,
  Hash,
}

impl BootInfo {
  pub const CRC32_HASHER: crc::Crc<u32> =
    crc::Crc::<u32>::new(&CRC_32_ISO_HDLC);
  const EISEN_UUID: [u8; 16] = // 94595c96-bd12-40e1-a7fb-61c50f3dca9a
    [
      0x94, 0x59, 0x5c, 0x96, // 94595c96
      0xbd, 0x12, // bd12
      0x40, 0xe1, // 40e1
      0xa7, 0xfb, // a7fb
      0x61, 0xc5, 0x0f, 0x3d, 0xca, 0x9a, // 61c50f3dca9a
    ];
  const MAGIC_END: [u8; 8] = *b"InfoEnd\x1A";
  const MAGIC_START: [u8; 6] = *b"Eisen\0";
  pub const VERSION_FLAG_ALPHA: u8 = 0b00000001;
  pub const VERSION_FLAG_BETA: u8 = 0b00000010;
  pub const VERSION_FLAG_RC: u8 = 0b00000100;
  pub const VERSION_FLAG_XPER: u8 = 0b00001000;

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
    version_flags,  u8;
    codename,       [u8; 16];
    kernel_vma,     u64;
    kernel_size,    u64;
    kernel_entry,   u64;
    stack_top,      u64;
    stack_bottom,   u64;
    checksum,       u32;
  );

  pub fn kernel_entry_addr_offset() -> usize {
    offset_of!(BootInfo, kernel_entry)
  }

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

  #[cfg(feature = "alloc")]
  pub fn version_info(&self) -> String {
    let mut version_labels: Vec<&str> = Vec::new();

    if self.version_flags & BootInfo::VERSION_FLAG_ALPHA != 0 {
      version_labels.push("alpha");
    }
    if self.version_flags & BootInfo::VERSION_FLAG_BETA != 0 {
      version_labels.push("beta");
    }
    if self.version_flags & BootInfo::VERSION_FLAG_RC != 0 {
      version_labels.push("rc");
    }
    if self.version_flags & BootInfo::VERSION_FLAG_XPER != 0 {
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
      String::from_utf8(self.codename.into())
        .unwrap()
        .trim_end_matches('\0'),
      version_labels_pretty
    )
  }

  #[cfg(feature = "alloc")]
  pub fn date(&self) -> String {
    let year = self.year_built;
    let month = self.month_built;
    let day = self.day_built;
    format!("{:#04}-{:#02}-{:#02}", year, month, day)
  }

  #[cfg(feature = "alloc")]
  pub fn uuid_pretty(&self) -> String {
    format!(
      "{:X}{:X}{:X}{:X}-{:X}{:X}-{:X}{:X}-{:X}{:X}-{:X}{:X}{:X}{:X}{:X}{:X}",
      self.install_uuid.get(0x0).unwrap(),
      self.install_uuid.get(0x1).unwrap(),
      self.install_uuid.get(0x2).unwrap(),
      self.install_uuid.get(0x3).unwrap(),
      self.install_uuid.get(0x4).unwrap(),
      self.install_uuid.get(0x5).unwrap(),
      self.install_uuid.get(0x6).unwrap(),
      self.install_uuid.get(0x7).unwrap(),
      self.install_uuid.get(0x8).unwrap(),
      self.install_uuid.get(0x9).unwrap(),
      self.install_uuid.get(0xa).unwrap(),
      self.install_uuid.get(0xb).unwrap(),
      self.install_uuid.get(0xc).unwrap(),
      self.install_uuid.get(0xd).unwrap(),
      self.install_uuid.get(0xe).unwrap(),
      self.install_uuid.get(0xf).unwrap()
    )
  }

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
