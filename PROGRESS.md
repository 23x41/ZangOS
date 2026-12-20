# Progress

Each entry says what was proven and the command that proves it. Anything not listed here does not
work yet.

## 2026-12-20 — M0, foundation

The Rust workspace, the `x` runner, the CI workflow and the boot test are in place.

Proven by: `./x fmt --check`, `./x clippy`, `./x test` in CI on every push.

## 2026-12-20 — M2f, the ELF loader

The kernel loads a real 64-bit ELF executable off the disk, copies its segments to the addresses it
was linked at, and jumps to its entry point in ring 3. The program in `user/hello.rs` is built for
Linux with the Linux system-call ABI and no libc; the same file runs on Linux and on ZangOS.

- The boot test types `e`; the kernel loads `/hello` from the filesystem and enters ring 3 at its
  entry point. The program's line comes out through the `write` system call.

Proven by: `./x test` (requires `ELF: loaded /hello`, `hello from a Linux binary` and
`SYSCALL: exit(0) from ring 3`).

## 2026-12-20 — M2e, ring 3

Our own GDT with a task state segment, a user-accessible region at 4 MiB, and a program running in
ring 3 that calls the kernel through `int 0x80` with the Linux system-call numbers (`write` is 1,
`exit` is 60).

- The boot test types `u`; the kernel enters ring 3, the program prints its line through the
  `write` system call, and `exit` ends it. The fault check moved to a second boot session, because
  each of the two ends the machine differently.

Proven by: `./x test` (requires `hello from ring 3` and `SYSCALL: exit(0) from ring 3`, and in the
second session `FAULT: breakpoint (vector 3`).

## 2026-12-20 — M2d, a filesystem

A read-only filesystem on the disk: one superblock sector (`ZFS1`, a file count, then a 24-byte
entry per file) followed by the file data. The image builder writes it; the kernel mounts it and
reads the files with the ATA driver.

- On boot the kernel lists the files and prints the contents of each one.

Proven by: `./x test` (requires `FS: 2 files on the disk` and
`FS: hello.txt 18 bytes: hello from ZangOS`).

## 2026-12-20 — M2c, the disk

The primary ATA drive answers identify and reads a sector by LBA through programmed I/O.

- On boot the kernel prints the drive's model string and reads sector 0, the boot sector, back from
  the disk: the signature at offset 510 has to be 55aa and the first bytes have to be the ones the
  boot sector starts with.

Proven by: `./x test` (requires `DISK: sector 0 read, signature 55aa at 510`).

## 2026-12-20 — M2b, the timer and hardware interrupts

The two 8259 controllers are remapped to vectors 32..47, the PIT ticks 100 times a second, and the
keyboard arrives as an interrupt instead of being polled. The kernel idles with `hlt` and wakes on
the timer or a key.

- The boot test waits for `TICKS: 200`, then types `z` (the kernel reports the key) and `f` (the
  kernel raises a breakpoint and the fault path reports it).

Proven by: `./x test` (requires `TICKS: 200`, `KEY: z`, `FAULT: breakpoint (vector 3`).

## 2026-12-20 — M2a, the IDT and the fault path

Every exception vector has its own stub and one common handler, so a fault is reported instead of
triple-faulting the machine. The table holds 32 exception vectors; the hardware interrupt vectors
come with the timer.

- The boot test types `f` after `z`. The kernel answers with `int3`, and the fault path prints the
  vector, the error code and the faulting instruction pointer before halting.

Proven by: `./x test` (requires `FAULT: breakpoint (vector 3` on the serial port).

## 2026-12-20 — M1, boot and a key

The kernel boots on the bare machine and reads the keyboard.

- The BIOS loads sector 0 at 0x7C00. That sector loads the rest of the image to 0x7E00 and jumps
  there.
- The second stage opens the A20 gate, loads our own GDT, enters 32-bit protected mode, builds
  identity page tables for the first 1 GiB with 2 MiB pages, and enters 64-bit long mode.
- The kernel prints `ZangOS 0.1` and two more lines to the VGA text buffer and to COM1, then polls
  the PS/2 keyboard and reports each key it reads.
- The boot test types `z` through the QEMU monitor and requires `KEY: z (scancode 0x2c)` on the
  serial port before it passes.

Proven by: `./x test`.

Not built yet: UEFI boot, interrupts, the disk driver, the filesystem, the ELF loader, user mode,
system calls, processes.
