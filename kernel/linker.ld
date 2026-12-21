/* The BIOS loads sector 0 of the image at 0x7C00. Everything after it is
   loaded by that sector at 0x7E00. */
ENTRY(_start)
SECTIONS
{
    . = 0x7C00;
    .boot16 : {
        KEEP(*(.boot16))
    }

    . = 0x7E00;
    .stage2 : {
        KEEP(*(.stage2))
    }

    .text : {
        *(.text .text.*)
    }

    .rodata : {
        *(.rodata .rodata.*)
    }

    .data : {
        *(.data .data.*)
    }

    /* Calls to memcpy and memset go through these two slots, so they have to
       be in the image and the linker has to fill them. */
    .got : {
        *(.got .got.plt)
    }

    /* Everything a program can touch lives at 0x400000..0xC00000, so the
       kernel's own zeroed memory and its stack go above that range: in a
       process's address space those addresses are still the kernel's. */
    . = 0x00C00000;
    __bss_start = ALIGN(16);
    .bss (NOLOAD) : {
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(16);
    }
    __bss_end = .;

    . = ALIGN(4096);
    __stack_bottom = .;
    . += 0x10000;
    __stack_top = .;

    /DISCARD/ : {
        *(.comment)
        *(.note .note.*)
        *(.eh_frame .eh_frame_hdr)
    }
}
