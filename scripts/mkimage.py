#!/usr/bin/env python3
"""Turn the linked kernel ELF into a BIOS-bootable disk image.

The image is sector 0 (the 512-byte boot sector, linked at 0x7C00) followed by
the rest of the kernel, which the boot sector loads at 0x7E00. The image is
padded to the 60 sectors the boot sector reads.
"""

import struct
import sys

SECTORS = 60
SECTOR = 512
BASE = 0x7C00
PT_LOAD = 1


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: mkimage.py <kernel.elf> <image>", file=sys.stderr)
        return 2
    elf_path, image_path = sys.argv[1], sys.argv[2]
    elf = open(elf_path, "rb").read()
    if elf[:4] != b"\x7fELF" or elf[4] != 2:
        print(f"{elf_path}: not a 64-bit ELF", file=sys.stderr)
        return 1

    entry = struct.unpack_from("<Q", elf, 0x18)[0]
    phoff = struct.unpack_from("<Q", elf, 0x20)[0]
    phentsize = struct.unpack_from("<H", elf, 0x36)[0]
    phnum = struct.unpack_from("<H", elf, 0x38)[0]

    segments = []
    for index in range(phnum):
        offset = phoff + index * phentsize
        p_type, _flags, p_offset, _vaddr, p_paddr, p_filesz, _memsz, _align = struct.unpack_from(
            "<IIQQQQQQ", elf, offset
        )
        if p_type == PT_LOAD and p_filesz and p_paddr >= BASE:
            segments.append((p_paddr, p_offset, p_filesz))
    if not segments:
        print("no loadable segment at or above 0x7C00", file=sys.stderr)
        return 1

    image = bytearray()
    for paddr, offset, filesz in sorted(segments):
        start = paddr - BASE
        if len(image) < start:
            image.extend(b"\0" * (start - len(image)))
        end = start + filesz
        if len(image) < end:
            image.extend(b"\0" * (end - len(image)))
        image[start:end] = elf[offset : offset + filesz]

    if len(image) < SECTOR:
        print("kernel is shorter than the boot sector", file=sys.stderr)
        return 1
    if image[510:512] != b"\x55\xaa":
        print("boot sector does not end in 0xAA55", file=sys.stderr)
        return 1
    if len(image) > SECTORS * SECTOR:
        print(
            f"kernel is {len(image)} bytes, the boot sector loads only {SECTORS * SECTOR}",
            file=sys.stderr,
        )
        return 1

    # The boot sector reads SECTORS sectors starting at sector 2, so the file
    # has to hold the boot sector plus those sectors.
    total = (SECTORS + 1) * SECTOR
    image.extend(b"\0" * (total - len(image)))
    with open(image_path, "wb") as handle:
        handle.write(image)
    print(
        f"{image_path}: {len(image)} bytes, entry 0x{entry:04x}, "
        f"{len(segments)} segments, boot sector {image[510:512].hex()}, "
        f"image {len(image) // SECTOR} sectors"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
