# Roadmap

Status: planning only. No milestone below has started, and none of the code exists yet.

Each milestone has an exit condition that can be checked by running a command, so "done" always
means something a person can watch happen.

## M0 — Foundation

Toolchain pinned, `./x build`, `./x test`, `./x run`, CI on every push, and `docs/abi/` holding the
Linux 6.18 system-call and ABI baseline the kernel will be written against.

**Exit:** `./x test` is green in CI on a clean clone.

## M1 — Boot

A UEFI loader that reads the kernel off the boot disk, builds the memory map, exits boot services and
hands the machine to the kernel. The kernel gets its own GDT, TSS and IDT, its own page tables, a
heap as the global allocator, and fault reporting that needs no allocation.

**Exit:** boots in QEMU and on real UEFI hardware, prints the memory map, and 20 consecutive boots
are identical.

## M2 — User mode and the first Linux binary

The ring 3 transition, a system-call entry path, an ELF64 loader, an initramfs, and the core system
calls a small program needs (`write`, `exit`, `mmap`, `brk`, `read`, `openat`, and their close
relatives).

**Exit:** a statically linked Linux `hello` program runs in ring 3 and its output reaches the
console.

## M3 — Processes and a filesystem

Scheduling, `fork`/`exec`/`wait`, signals, pipes, a VFS, a virtio-blk driver and a read-only ext4.

**Exit:** a shell and a handful of coreutils run from disk, in separate processes, over pipes.

## M4 — Dynamic binaries

A dynamic linker, shared library loading, and enough of the system-call surface for glibc.

**Exit:** an unmodified, dynamically linked Linux program runs.

## M5 — Measured against Linux

A benchmark harness that boots both systems on the same machine and publishes boot time and
system-call latency side by side, with the method and the raw numbers in the repository.

**Exit:** published numbers, reproducible from a clean clone.

## Later

Networking, SMP, and anything GUI-shaped.

## Rules we hold ourselves to

- The README and the progress notes say what is true today, including what is broken.
- Every claim about the system is backed by a command someone else can run.
- No Linux source code is copied, translated or linked into this repository.
