## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

let
  # rust-overlay is pinned to the latest version as of 21st December 2026.
  rust-overlay = import (
    builtins.fetchTarball {
      url = "https://github.com/oxalica/rust-overlay/archive/eb3ba250edb172dd250eb0665c8e46b39f6a7e8d.tar.gz";
      sha256 = "1ji82gfvf1zh1l010ivgsc71wwqrid5zkpzb8hxi4r725879qwgj";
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