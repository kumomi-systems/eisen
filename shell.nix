## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

let
  # rust-overlay is pinned to the latest version as of 22nd August 2026.
  rust-overlay = import (
    builtins.fetchTarball {
      url = "https://github.com/oxalica/rust-overlay/archive/2cb7cad89f0326df860ca399e209352ba6a19ef9.tar.gz";
      sha256 = "0jgzdah7j5g1i4vqbpabjrvips6nkkm3w6vp994mhc8qr5dxpbc3";
    }
  );

  pkgs = import <nixpkgs> {
    overlays = [ rust-overlay ];
  };

  ebinutils = pkgs.binutils-unwrapped.override {
    withAllTargets = true;
  };
  pei-x86_64    = pkgs.pkgsCross."x86_64-unknown-uefi";
  elf-x86_64    = pkgs.pkgsCross."x86_64-embedded";
  pei-aarch64   = pkgs.pkgsCross."aarch64-unknown-uefi";
  elf-aarch64   = pkgs.pkgsCross."aarch64-embedded";
  toolchain     = pkgs.rust-bin.fromRustupToolchainFile ./toolchain.toml;
in pkgs.mkShell{
  buildInputs = with pkgs; [
    toolchain

    ebinutils
    llvmPackages.lld
    llvmPackages.llvm
    llvmPackages.bintools

    pei-x86_64.buildPackages.bintools
    elf-x86_64.buildPackages.bintools
    pei-aarch64.buildPackages.bintools
    elf-aarch64.buildPackages.bintools

    OVMF.fd
    qemu

    fuse
    fuse3
    libguestfs
    libguestfs-appliance
    parted
    tinyxxd
    tomlq
    rhash
  ];

  RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";
  LIBGUESTFS_PATH = "${pkgs.libguestfs-appliance}";

  shellHook = ''
    export PATH="${pkgs.fuse}/bin:$PATH"

    export TMPDIR="$PWD/.direnv/tmp"
    mkdir -p "$TMPDIR"

    if [ ! -d OVMF ]; then mkdir OVMF; fi
    cp -r ${pkgs.OVMF.fd}/FV/OVMF.fd OVMF/OVMF.4m.fd
    chmod -R 755 OVMF
    chown -R --reference=. OVMF

    ./setup/setup-common.sh
  '';
}