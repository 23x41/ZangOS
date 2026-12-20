# ZangOS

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

**Nothing is built yet.** This repository was created on 2026-12-20 as the starting point: it holds
the goal, the scope and the roadmap. There is no bootloader, no kernel, no user mode and no system
call layer here today, and no Linux binary has run on it.

The first code commit will be M0 in [ROADMAP.md](ROADMAP.md): the toolchain, the build/run/test
harness, CI, and a pinned ABI baseline taken from Linux 6.18 that the kernel will be written
against.

## Target

| | |
| --- | --- |
| Reference kernel | Linux 6.18 LTS (6.18.69 at the time of writing, per kernel.org; supported to Dec 2028) |
| Language | Rust, `no_std` |
| Architecture | x86-64 first. Other architectures are out of scope for now |
| Boot | UEFI, on real hardware and in QEMU |
| First proof | a statically linked Linux binary runs in ring 3 |

## Not goals, for now

- A GUI, display server or desktop toolkit
- Windows or Android applications
- Being a Linux distribution, or shipping Linux code
- Supporting more than one architecture

## Planned layout

None of this exists yet; it is what M0 will create.

- `boot/` — the UEFI loader
- `kernel/` — the kernel
- `common/` — types shared by the loader and the kernel
- `docs/` — design notes, and the ABI baseline we build against
- `scripts/`, `x` — build, run and verify entry points

## Building

Nothing to build yet. Once M0 lands it will need rustup, `qemu-system-x86_64` and OVMF, and will
use `./x build`, `./x test` and `./x run`.

## License

MIT. See [LICENSE](LICENSE).
