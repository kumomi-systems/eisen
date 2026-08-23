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

  x86_64    = pkgs.pkgsCross.x86_64-embedded;
  aarch64   = pkgs.pkgsCross.aarch64-multiplatform;

  toolchain = pkgs.rust-bin.fromRustupToolchainFile ./toolchain.toml;
in pkgs.mkShell{
  buildInputs = with pkgs; [
    toolchain
    
    llvmPackages.lld
    llvmPackages.bintools

    x86_64.buildPackages.binutils
    aarch64.buildPackages.binutils

    OVMF.fd
    qemu

    gptfdisk
    tinyxxd
    tomlq
    rhash
  ];

  RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";

  shellHook = ''
    export TMPDIR="$PWD/.direnv/tmp"
    mkdir -p "$TMPDIR"

    ./setup/setup-common.sh
  '';
}