## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

SRC               := $(KERNEL)/src
TARGET            := $(KERNEL)/target
SCRIPTS           := $(KERNEL)/scripts

KERNEL_BIN        := $(BIN)/kernel

KERNEL_LD_OPTS    := $(LD_OPTS)
KERNEL_LD_OPTS    += --script=$(KERNEL)/linker.ld
KERNEL_LD_OPTS    += -Bsymbolic
KERNEL_LD_OPTS    += -no-pie
KERNEL_LD_OPTS    += -static
KERNEL_LD_OPTS    += -nostdlib
KERNEL_LD_OPTS    += --output binary
KERNEL_LD_OPTS    += -Map $(BIN)/linker-map 

.PHONY: clean

all: kernel

clean:
	@rm -rf $(TARGET)

kernel: kernel-rust
	@bash -c "$(SCRIPTS)/bootinfo.sh $(KERNEL)/config.toml $(BIN)/../bootinfo.ld"
	@$(LD) $(KERNEL_LD_OPTS) $$(find $(BIN) -name "*.[oa]") -o $(KERNEL_BIN)

	@$(BINUTIL)objdump -xdsZ $(KERNEL_BIN) > $(KERNEL_BIN).dis
	@bash -c "$(SCRIPTS)/patch-crc.sh $(KERNEL_BIN)"

	@$(BINUTIL)objcopy \
		-R .late_discard \
		-O binary $(KERNEL_BIN) $(KERNEL_BIN)

kernel-rust:
	@$(CARGO) $(CARGO_OPTS) --target $(KERNEL_TARGET)