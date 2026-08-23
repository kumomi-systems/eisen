## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

# This script will calculate the CRC32 checksum of the bootinfo header and
# inject it into the kernel's temporary ELF image

#!/usr/bin/env bash

KERNEL_ELF=$1
CRC_OFFSET=500

BI=$(mktemp)
${BINUTIL}objcopy --dump-section .bootinfo=$BI $KERNEL_ELF
CHECKSUM=$(rhash --crc32 $BI | tail -n1 | awk '{print $2}')

CHECKSUM_LE=$(
  printf '%s' "$CHECKSUM" |
  sed -E 's/(..)(..)(..)(..)/\4\3\2\1/'
)

printf '%s' "$CHECKSUM_LE" |
  xxd -r -p |
  dd of="$BI" bs=1 seek="$CRC_OFFSET" conv=notrunc status=none

${BINUTIL}objcopy --update-section .bootinfo=$BI $KERNEL_ELF $KERNEL_ELF