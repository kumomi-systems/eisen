## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

SRC               := $(KERNEL)/src
TARGET            := $(KERNEL)/target

.PHONY: clean

all: kernel

clean:
	@rm -rf $(TARGET)

kernel: kernel-rust

kernel-rust:
	@$(CARGO) $(CARGO_OPTS) --target $(KERNEL_TARGET)
	@bash -c "$(SCRIPTS)/bootinfo.sh $(EISEN_ROOT)/eisen.toml $(BIN)/../bootinfo.ld"
	
	@$(ELF_BINUTIL)ld                 \
		-e _kentry                      \
		-nostdlib                       \
		$$(find $(BIN) -name "*.[oa]")  \
		-Map $(BIN)/linker.map          \
		-o $(BIN)/$(ARTEFACT).elf
	@$(ELF_BINUTIL)objdump -xdsz $(BIN)/$(ARTEFACT).elf > $(BIN)/$(ARTEFACT).elf.dis

	@$(ELF_BINUTIL)ld                 \
		--script=$(KERNEL)/linker.ld    \
		-nostdlib                       \
		$$(find $(BIN) -name "*.[oa]")  \
		-Map $(BIN)/linker.map          \
		-o $(BIN)/$(ARTEFACT).bin

	@bash -c "$(SCRIPTS)/patch-crc.sh $(BIN)/$(ARTEFACT).bin"