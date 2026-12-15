.PHONY: build elf clean

build: elf

elf:
	RUSTFLAGS="-C link-arg=-Tsrc/linker.ld" cargo build --locked --release

clean:
	cargo clean
