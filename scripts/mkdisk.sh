## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

#!/usr/bin/env bash

IMAGE="$1"
KERNEL="$2"
ROOT="$3"

IMAGE_SIZE=1G
EFI_SIZE=64M

WORKSPACE=$(mktemp -d)
EFI_MOUNT="$WORKSPACE"/efi
ROOT_MOUNT="$WORKSPACE"/root

case "$ARCH" in
  x86_64)
    EFI_FILENAME="BOOTX64.EFI"
    ;;
  aarch64)
    EFI_FILENAME="BOOTAA64.EFI"
    ;;
  *)
    echo "Unknown architecture: $ARCH" >&2
    exit 1
    ;;
esac

mkdir -p "$EFI_MOUNT" "$ROOT_MOUNT"
rm -f "$IMAGE"
truncate -s "$IMAGE_SIZE" "$IMAGE"

# Build a basic disk image
parted "$IMAGE" --script --align optimal \
  mklabel gpt \
  mkpart EFI fat32 1M "$EFI_SIZE" \
  set 1 esp on \
  name 1 EFI \
  mkpart ROOT ext4 "$EFI_SIZE" 100% \
  name 2 ROOT

# Build file systems
guestfish --rw --format=raw -a "$IMAGE" <<EOF
  run

  # Format file systems
  mkfs vfat /dev/sda1
  set-label /dev/sda1 EFI
  mkfs ext4 /dev/sda2
  set-label /dev/sda2 ROOT

  # Mount file systems
  mount /dev/sda2 /
  mkdir-p /efi
  mount /dev/sda1 /efi

  # Populate EFI partition
  mkdir-p /efi/EFI
  mkdir-p /efi/EFI/BOOT
  upload "$KERNEL" /efi/EFI/BOOT/$EFI_FILENAME

  # Populate root partition
  copy-in "$ROOT" /
  
  # Unmount file systems
  unmount /efi
  unmount /
EOF