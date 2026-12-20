# ZangOS

[![verify](https://github.com/SrkianFardin25/ZangOS/actions/workflows/verify.yml/badge.svg)](https://github.com/SrkianFardin25/ZangOS/actions/workflows/verify.yml)

ZangOS is our own operating system, written from scratch in Rust. Its compatibility target is the
current Linux LTS line, kernel 6.18: the aim is that real Linux programs run on ZangOS, and that we
can compare it with Linux on boot time and syscall latency instead of guessing.

(Zang, ज़ंग, is the word for rust. The name is the language, not a claim about the kernel.)

## What "Linux LTS as the target" means here

- **Linux is the specification, not the source.** The system-call ABI, the userspace contract, the
  ELF and program-loading format, and the behaviour programs expect from a kernel are what we build
  against. The kernel itself is our own design and our own code.
- **No Linux code is copied, translated or linked.** Reading Linux to understand an interface is
  expected. Shipping its code, or a line-by-line Rust transliteration of it, is not what this
  repository is.
- **Compatibility is measured, not asserted.** The same binary behaves the same way, and the
  numbers sit next to Linux's on the same machine.

## Status

What works today, checked on every push by `./x test`:

- The BIOS loads sector 0 at 0x7C00; that sector loads the rest of the kernel image and jumps to it.
- The second stage opens the A20 gate, loads our own GDT, enters 32-bit protected mode, builds
  identity page tables for the first 1 GiB with 2 MiB pages, and enters 64-bit long mode.
- The kernel prints its name on the screen through the VGA text buffer and on the serial port, then
  reads a scancode from the PS/2 keyboard and reports which key it was.
- It installs its own interrupt descriptor table, remaps the 8259 controllers, and runs a 100 Hz
  timer and the keyboard as interrupts, idling with `hlt`.
- A fault (the boot test triggers a breakpoint on purpose) is reported with its vector, error code
  and instruction pointer instead of triple-faulting the machine.
- The primary ATA drive is driven by programmed I/O: the kernel asks it who it is and reads a sector
  by LBA, then checks the sector it gets back.
- A read-only filesystem on the disk (built by `scripts/mkimage.py`) is mounted and its files are
  listed and printed.
- An ELF64 loader reads a program off that filesystem, copies its segments into user memory and
  enters it in ring 3. The program is a real Linux executable, built for Linux with the Linux
  system-call ABI.

What is not built yet: UEFI boot, writing to the disk, directories, more than two system calls,
processes, a shell. One small Linux binary runs; busybox does not yet.

## Verify it yourself

```sh
./x test
```

That builds the kernel, packs it into a bootable disk image, boots the image in QEMU, waits for the
banner on the serial port, waits for the timer to reach 200 ticks, types `z` (the kernel must report
the key) and `f` (the kernel must report the fault), and fails otherwise. The serial log and a
screenshot of the screen are left in `artifacts/`.

Needs `rustup` (the toolchain is pinned in `rust-toolchain.toml`) and `qemu-system-x86_64`.

## Target

| | |
| --- | --- |
| Reference kernel | Linux 6.18 LTS (6.18.69 at the time of writing, per kernel.org; supported to Dec 2028) |
| Language | Rust, `no_std` |
| Architecture | x86-64 first. Other architectures are out of scope for now |
| Boot | BIOS from a disk image today; UEFI on real hardware is the next boot target |
| First proof | a statically linked Linux binary runs in ring 3 |

## Not goals, for now

- A GUI, display server or desktop toolkit
- Windows or Android applications
- Being a Linux distribution, or shipping Linux code
- Supporting more than one architecture

## Layout

- `kernel/` — the kernel crate: the boot assembly (`src/boot.s`), the interrupt table, the timer,
  the serial port, the VGA text screen, the PS/2 keyboard, the ATA driver and the filesystem
- `kernel/linker.ld` — the layout: boot sector at 0x7C00, second stage at 0x7E00, kernel after it
- `scripts/mkimage.py` — turns the linked kernel into a bootable disk image
- `scripts/boot-test.py` — boots the image in QEMU and checks what it does
- `x` — `build`, `image`, `run`, `test`, `fmt`, `clippy`, `clean`
- `PROGRESS.md` — what each milestone proved and how

## License

MIT. See [LICENSE](LICENSE).
