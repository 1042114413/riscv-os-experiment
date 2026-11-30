TARGET := riscv64gc-unknown-none-elf
MODE := release
KERNEL_ELF := target/$(TARGET)/$(MODE)/os
KERNEL_BIN := $(KERNEL_ELF).bin
SBI ?= opensbi
BOOTLOADER := ../bootloader/$(SBI).bin
KERNEL_ENTRY_PA := 0x80200000
OBJCOPY := rust-objcopy --binary-architecture=riscv64

.PHONY: build kernel run clean env
build: $(KERNEL_BIN)

kernel:
	$(MAKE) -C ../user build
	cargo build --release

$(KERNEL_BIN): kernel
	$(OBJCOPY) $(KERNEL_ELF) --strip-all -O binary $@

run: build
	qemu-system-riscv64 -machine virt -nographic -bios $(BOOTLOADER) \
		-device loader,file=$(KERNEL_BIN),addr=$(KERNEL_ENTRY_PA)

env:
	rustup target add $(TARGET)
	rustup component add rust-src llvm-tools-preview
	cargo install cargo-binutils

clean:
	cargo clean

