# Minimal RISC-V Bare-Metal OS

本工程实现实验要求的最小化 RISC-V 内核：自定义链接布局、启动栈、清空 `.bss`、SBI 控制台输出和 panic 关机。

## 环境准备

安装 Rust、`riscv64gc-unknown-none-elf` target、`rust-src`、`llvm-tools-preview`、`cargo-binutils` 和 QEMU。将老师提供的 `opensbi.bin` 放入工程同级目录的 `bootloader/opensbi.bin`。

## 构建与运行

```text
make build
make run
```

也可以直接执行 `cargo build --release`，然后用 `rust-objcopy` 将 ELF 转换为 binary。

