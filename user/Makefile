TARGET := riscv64gc-unknown-none-elf
MODE := release
APP_DIR := src/bin
TARGET_DIR := target/$(TARGET)/$(MODE)
APPS := $(wildcard $(APP_DIR)/*.rs)
ELFS := $(patsubst $(APP_DIR)/%.rs, $(TARGET_DIR)/%, $(APPS))
BINS := $(patsubst $(APP_DIR)/%.rs, $(TARGET_DIR)/%.bin, $(APPS))

OBJDUMP := rust-objdump --arch-name=riscv64
OBJCOPY := rust-objcopy --binary-architecture=riscv64

elf:
	@cargo build --release
	@echo $(APPS)
	@echo $(ELFS)
	@echo $(BINS)

binary: elf
	$(OBJCOPY) $(TARGET_DIR)/00hello_world --strip-all -O binary $(TARGET_DIR)/00hello_world.bin
	$(OBJCOPY) $(TARGET_DIR)/01store_fault --strip-all -O binary $(TARGET_DIR)/01store_fault.bin
	$(OBJCOPY) $(TARGET_DIR)/02power --strip-all -O binary $(TARGET_DIR)/02power.bin

build: binary

.PHONY: elf binary build
