OUTPUT_ARCH(riscv)
ENTRY(_start)

PHDRS {
    text PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
}

SECTIONS {
    . = 0x0;
    .text : {
        KEEP(*(.text.entry))
        *(.text .text.*)
    } :text
    . = ALIGN(4K);
    .rodata : {
        *(.rodata .rodata.*)
        *(.srodata .srodata.*)
    } :rodata
    . = ALIGN(4K);
    .data : {
        *(.data .data.*)
        *(.sdata .sdata.*)
    } :data
    .bss (NOLOAD) : {
        *(.bss .bss.*)
        *(.sbss .sbss.*)
    } :data
    /DISCARD/ : { *(.eh_frame) *(.debug*) }
}
