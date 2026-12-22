## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

#!/usr/bin/env bash

DISK=$1
OVMF=$2

QEMU_OPTIONS=""
add_qemu_opt() {
  QEMU_OPTIONS="$QEMU_OPTIONS $1"
}

# add_qemu_opt "-cpu host"
# add_qemu_opt "-d int"

add_qemu_opt "-m 4G"
add_qemu_opt "-nic none"
add_qemu_opt "-no-shutdown"
add_qemu_opt "-no-reboot"

case $ARCH in
  x86_64)
    add_qemu_opt "-M pc"
    add_qemu_opt "-vga std"
    add_qemu_opt "-enable-kvm"
    add_qemu_opt "-debugcon file:debugcon"

    add_qemu_opt "-L $(dirname $OVMF)"
    add_qemu_opt "-drive file=$OVMF,format=raw,if=pflash"
    add_qemu_opt "-drive file="$DISK",format=raw"

    qemu-system-x86_64 $QEMU_OPTIONS
    ;;

  aarch64)
    add_qemu_opt "-M virt"
    add_qemu_opt "-accel tcg"
    add_qemu_opt "-cpu max"
    add_qemu_opt "-device virtio-gpu-pci"
    add_qemu_opt "-display gtk"
    add_qemu_opt "-chardev file,id=debug,path=debugcon"
    add_qemu_opt "-semihosting-config enable=on,target=native,chardev=debug"
    
    add_qemu_opt "-bios edk2-aarch64-code.fd"
    add_qemu_opt "-drive file="$DISK",format=raw,if=virtio"

    qemu-system-aarch64 $QEMU_OPTIONS
    ;;

  *)
    echo "Unknown architecture: $ARCH" >&2
    ;;
esac                      