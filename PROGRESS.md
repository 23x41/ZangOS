# Progress

Each entry says what was proven and the command that proves it. Anything not listed here does not
work yet.

## 2026-12-20 — M0, foundation

The Rust workspace, the `x` runner, the CI workflow and the boot test are in place.

Proven by: `./x fmt --check`, `./x clippy`, `./x test` in CI on every push.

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
