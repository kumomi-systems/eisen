## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

# This script will calculate the CRC32 checksum of the bootinfo header and
# inject it into the kernel's temporary ELF image

#!/usr/bin/env bash

KERNEL_IMG=$1
CRC_OFFSET=500

BI=$(mktemp)
head -c512 $KERNEL_IMG > $BI
CHECKSUM=$(rhash --crc32 $BI | tail -n1 | awk '{print $2}')

CHECKSUM_LE=$(
  printf '%s' "$CHECKSUM" |
  sed -E 's/(..)(..)(..)(..)/\4\3\2\1/'
)

echo $CHECKSUM
echo $CHECKSUM_LE
echo $BI

printf '%s' "$CHECKSUM_LE" |
  xxd -r -p |
  dd of="$KERNEL_IMG" bs=1 seek="$CRC_OFFSET" conv=notrunc status=none