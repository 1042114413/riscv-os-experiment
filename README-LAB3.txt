实验三增量包（Windows）
目录：os 与 user、bootloader 同级。先备份原工程。
将 os 内文件合并进原 Cargo.toml 所在目录，保留原 .cargo/config.toml、
src/entry.asm、linker.ld、console.rs、sbi.rs、lang_items.rs。
如果原工程根目录就是 Cargo.toml 所在位置，将 user 放在它的上一级。
PowerShell：在 user 中执行 cargo build --release，再逐个 rust-objcopy；
在 os 中执行 cargo build --release、rust-objcopy，沿用实验二 QEMU 命令。
若使用 make，则在 os 中 make run 即可（自动先构建 user）。
本版本保留 lazy_static，CSR 直接用 asm 实现，不依赖旧 git riscv 库；
用户程序入口采用 extern Rust main，不需要 nightly linkage。
未经 Rust/RISC-V/QEMU 实机编译验证。实验三指导书结尾截断，main.rs 按模块关系补全。
