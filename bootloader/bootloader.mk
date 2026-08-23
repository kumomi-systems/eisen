## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

SRC               := $(BOOTLOADER)/src
TARGET            := $(BOOTLOADER)/target

.PHONY: clean

all: bootloader

clean:
	@rm -rf $(TARGET)

bootloader:
	@$(CARGO) $(CARGO_OPTS) --target $(KERNEL_TARGET)
	