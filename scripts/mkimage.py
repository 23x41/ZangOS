#!/usr/bin/env python3
"""Turn the linked kernel ELF into a BIOS-bootable disk image.

The image is sector 0 (the 512-byte boot sector, linked at 0x7C00) followed by
the rest of the kernel, which the boot sector loads at 0x7E00. The image is
padded to the sectors the boot sector reads.
"""

import os
import struct
import sys

SECTORS = 200
SECTOR = 512
BASE = 0x7C00
PT_LOAD = 1

# The filesystem sits after the sectors the boot sector loads, so the kernel has
# to read it off the disk with its own driver.
FS_LBA = 201
FS_MAGIC = b"ZFS1"
NAME = 16
ENTRY = 28  # name, first sector, size, parent directory
FILES = [
    ("hello.txt", b"hello from ZangOS\n"),
    ("motd.txt", b"ZangOS 0.1 - read from the disk, not baked into the kernel\n"),
    ("scratch.txt", b""),
]


def add_filesystem(image: bytearray) -> None:
    """Appends the superblock and the file data at FS_LBA."""
    needed = FS_LBA * SECTOR
    if len(image) > needed:
        raise SystemExit(f"the kernel is {len(image)} bytes, the filesystem starts at {needed}")
    image.extend(b"\0" * (needed - len(image)))

    directory = bytearray(SECTOR)
    directory[0:4] = FS_MAGIC
    directory[4:8] = len(FILES).to_bytes(4, "little")
    data_lba = FS_LBA + 1
    for index, (name, contents) in enumerate(FILES):
        base = 8 + index * ENTRY
        encoded = name.encode()
        if len(encoded) >= NAME:
            raise SystemExit(f"{name}: the name does not fit in {NAME} bytes")
        directory[base : base + len(encoded)] = encoded
        directory[base + NAME : base + NAME + 4] = data_lba.to_bytes(4, "little")
        directory[base + NAME + 4 : base + NAME + 8] = len(contents).to_bytes(4, "little")
        # 0 means the root directory; a directory entry has its own index here.
        directory[base + NAME + 8 : base + NAME + 12] = (0).to_bytes(4, "little")
        data_lba += max(1, -(-len(contents) // SECTOR))

    image.extend(directory)
    for name, contents in FILES:
        image.extend(contents)
        sectors = max(1, -(-len(contents) // SECTOR))
        image.extend(b"\0" * (sectors * SECTOR - len(contents)))


def main() -> int:
    if len(sys.argv) < 3:
        print("usage: mkimage.py <kernel.elf> <image> [linux binary ...]", file=sys.stderr)
        return 2
    elf_path, image_path = sys.argv[1], sys.argv[2]
    for path in sys.argv[3:]:
        name = os.path.basename(path).removesuffix("-linux")
        with open(path, "rb") as handle:
            FILES.append((name, handle.read()))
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
    add_filesystem(image)
    with open(image_path, "wb") as handle:
        handle.write(image)
    print(f"filesystem: {len(FILES)} files at sector {FS_LBA}")
    print(
        f"{image_path}: {len(image)} bytes, entry 0x{entry:04x}, "
        f"{len(segments)} segments, boot sector {image[510:512].hex()}, "
        f"image {len(image) // SECTOR} sectors"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
