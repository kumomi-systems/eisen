## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

# === User Options	===

# The following options must be set by the user before building. Each option
# should have a default value that fails an assertion if it is unchanged.

# Architecture to build for. The options are:
# - x86_64
# - aarch64
export ARCH ?= UNDEFINED
# Profile to build. The options are:
# - DEBUG
# - RELEASE
export PROFILE ?= UNDEFINED

ifeq ($(MAKECMDGOALS),clean)
	DO_ASSERTIONS := 0
else
	DO_ASSERTIONS := 1
endif

# === Generated Options ===

# The following options are generated at runtime. They must never be set by
# the user.

# Paths
export EISEN_ROOT    := $(shell dirname $(realpath $(firstword $(MAKEFILE_LIST))))
export BIN_TOP       := $(EISEN_ROOT)/bin
export BIN           := $(BIN_TOP)/$(ARCH)-$(PROFILE)
export TARGET        := $(EISEN_ROOT)/target
export SCRIPTS       := $(EISEN_ROOT)/scripts
export OVMF          := $(EISEN_ROOT)/OVMF
export BOOTLOADER    := $(EISEN_ROOT)/bootloader
export BOOTLOADER_MK := $(BOOTLOADER)/bootloader.mk
export KERNEL        := $(EISEN_ROOT)/kernel
export KERNEL_MK     := $(KERNEL)/kernel.mk

ifeq ($(DO_ASSERTIONS),1)

# Toolchains
ifeq ($(ARCH),x86_64)
	export KERNEL_TARGET := x86_64-unknown-none
	export BOOT_TARGET   := x86_64-unknown-uefi
	export PEI_BINUTIL   := x86_64-unknown-uefi-
	export ELF_BINUTIL   := x86_64-elf-
else ifeq ($(ARCH),aarch64)
	export KERNEL_TARGET := aarch64-unknown-none
	export BOOT_TARGET   := aarch64-unknown-uefi
	export PEI_BINUTIL   := aarch64-unknown-uefi-
	export ELF_BINUTIL   := aarch64-none-elf-
else
  $(error Unsupported ARCH '$(ARCH)')
endif # ARCH

# Profiles
ifeq ($(PROFILE),debug)
  export CARGO_PROFILE :=
else ifeq ($(PROFILE),release)
  export CARGO_PROFILE := --release
else
  $(error Unsupported PROFILE '$(PROFILE)')
endif # PROFILE

# Compiler options
export CARGO      := cargo build
export CARGO_STD  = --artifact-dir $(BIN) -Zunstable-options

export CARGO_OPTS	:= $(CARGO_STD)
export CARGO_OPTS += $(CARGO_PROFILE)

# Assembler options
export AS         := $(ELF_BINUTIL)as
export AS_STD     := 
export AS_OPTS    := $(AS_STD)

# === Misc ===
export ARTEFACT   := eisen-$(ARCH)-$(PROFILE)

endif # DO_ASSERTIONS

# === Recipies ===

.PHONY: clean kernel

from-clean: clean build

clean:
	@rm -rf $(BIN_TOP)
	@rm -rf $(TARGET)
	@make -C $(BOOTLOADER) -f $(BOOTLOADER_MK) clean
	@make -C $(KERNEL) -f $(KERNEL_MK) clean

build: kernel
	@make -C $(BOOTLOADER) -f $(BOOTLOADER_MK)

kernel:
	@make -C $(KERNEL) -f $(KERNEL_MK)

disk: build
	@bash -c "$(SCRIPTS)/mkdisk.sh $(BIN)/$(ARTEFACT).img $(BIN)/$(ARTEFACT).uki /dev/null"

run-disk: disk
	@bash -c "$(SCRIPTS)/rundisk.sh $(BIN)/$(ARTEFACT).img $(OVMF)/OVMF.4m.fd"