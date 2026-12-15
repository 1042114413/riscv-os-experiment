param(
    [string]$Qemu = 'qemu-system-riscv64',
    [switch]$Offline
)
$ErrorActionPreference = 'Stop'
$target = 'target/riscv64gc-unknown-none-elf/release/os'
$cargoArgs = @('build', '--locked', '--release')
if ($Offline) { $cargoArgs += '--offline' }
$oldBootstrap = $env:RUSTC_BOOTSTRAP
$oldRustFlags = $env:RUSTFLAGS
Push-Location $PSScriptRoot
try {
    # Cargo merges target rustflags from parent directories in the course repository.
    $env:RUSTFLAGS = '-C link-arg=-Tsrc/linker.ld'
    if (-not (Get-Command $Qemu -ErrorAction SilentlyContinue)) {
        $installed = Join-Path $env:ProgramFiles 'qemu/qemu-system-riscv64.exe'
        if (Test-Path -LiteralPath $installed) { $Qemu = $installed }
    }
    Push-Location user
    try {
        & cargo @cargoArgs
        if ($LASTEXITCODE -ne 0) { throw 'User ELF build failed.' }
    } finally { Pop-Location }
    Push-Location os
    try {
        $env:RUSTC_BOOTSTRAP = '1'
        & cargo @cargoArgs
        if ($LASTEXITCODE -ne 0) { throw 'Kernel build failed.' }
        & rust-objcopy --binary-architecture=riscv64 $target --strip-all -O binary "$target.bin"
        if ($LASTEXITCODE -ne 0) { throw 'Kernel binary conversion failed.' }
        & $Qemu -machine virt -smp 1 -nographic -bios ../../bootloader/opensbi.bin `
            -icount shift=3,align=off,sleep=off -device "loader,file=$target.bin,addr=0x80200000"
        if ($LASTEXITCODE -ne 0) { throw 'QEMU failed.' }
    } finally { Pop-Location }
} finally {
    $env:RUSTC_BOOTSTRAP = $oldBootstrap
    $env:RUSTFLAGS = $oldRustFlags
    Pop-Location
}
