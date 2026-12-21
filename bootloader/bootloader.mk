## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

SRC               := $(BOOTLOADER)/src
TARGET            := $(BOOTLOADER)/target

.PHONY: clean

all: bootloader

clean:
	@rm -rf $(TARGET)

bootloader:
	@KERNEL_IMAGE=$(BIN)/$(ARTEFACT).bin $(CARGO) $(CARGO_OPTS) --target $(BOOT_TARGET)
	@-mv -f $(BIN)/eisen-bootloader.efi $(BIN)/$(ARTEFACT).uki
	@$(PEI_BINUTIL)objdump -xdsz $(BIN)/$(ARTEFACT).uki > $(BIN)/$(ARTEFACT).uki.dis