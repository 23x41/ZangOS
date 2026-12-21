# Fork roadmap

What this fork works on, and in what order. `ROADMAP.md` is the upstream plan and stays as upstream
writes it. This file breaks its M6 (dynamic binaries) into pieces small enough to finish, and starts
with the limits that stand in the way.

**Goal:** an unmodified, dynamically linked Linux program runs on ZangOS.

Nothing below is done until `./x test` requires it. `[ ]` is open, `[x]` is proved by the test.

## Where we start

Read from the code and a green `./x test` (33 sessions) on 2026-12-21.

| Limit today | Where | Why it matters |
| --- | --- | --- |
| The boot sector loads 200 sectors (102,400 bytes); the kernel uses 91,699 | `scripts/mkimage.py` | about 10 KiB of new code and the image stops building |
| File names are 16 bytes, 48 entries at most, 31 used | `fs/mod.rs` | `ld-musl-x86_64.so.1` is 19 characters |
| A program owns one 8 MiB window of 2 MiB pages, all writable | `arch/x86_64/mm/paging.rs` | no per-page protection, and nowhere to put libraries |
| `mmap` looks only at the length, from a 2 MiB region; `munmap` does nothing | `kernel/syscall.rs` | a dynamic linker maps files at addresses it chooses |
| The loader takes `ET_EXEC` only and does not read `PT_INTERP` | `fs/elf.rs` | a dynamic linker is `ET_DYN` |
| `execve` drops the environment and keeps 8 arguments of 63 bytes | `kernel/syscall.rs` | real programs need both |
| 4 processes, 16 descriptors each | `kernel/process.rs`, `kernel/syscall.rs` | enough for now, tight for a build or a long pipeline |

## F1 - Room to grow

- [ ] The boot path loads a kernel larger than 200 sectors, and the filesystem starts after it
- [ ] File names of at least 64 bytes, and at least 256 entries
- [ ] `/lib` exists on the disk image

**Exit:** a session reads a file with a 19-character name out of `/lib`, and the image builds with a
kernel larger than 102,400 bytes.

## F2 - A program cannot break the kernel

- [ ] The ELF loader refuses a segment that ends outside the program's memory
- [ ] The loader checks the file before it overwrites the program that called `execve`
- [ ] System calls check a program's pointers before using them, and answer `EFAULT`

**Exit:** a test program passes bad pointers and tries to run a malformed ELF file. It gets errors
back, and the kernel is still running afterwards.

## F3 - Real memory

The largest piece, and the one the rest depends on.

- [ ] 4 KiB user pages, with a record of what each process has mapped
- [ ] A larger user address space, backed by memory only where it is mapped
- [ ] `mmap`: anonymous, private file mappings, offsets, `MAP_FIXED` and protections
- [ ] `munmap` gives memory back, and `mprotect` changes protections
- [ ] `fork` and `exit` copy and free exactly what is mapped

**Exit:** a test program maps a file and reads it, makes a page read-only, and is stopped when it
writes there. Another maps and unmaps in a loop for more memory than the machine has.

## F4 - Starting a program the way Linux does

- [ ] `execve` passes the environment
- [ ] Longer argument lists, and `E2BIG` past the limit instead of cutting them short
- [ ] `ENOEXEC` for a file that is not a program, instead of `ENOENT`
- [ ] `AT_RANDOM` points at bytes that differ between runs

**Exit:** the shell exports a variable, and the program it starts prints it.

## F5 - The first dynamic program

- [ ] The loader accepts `ET_DYN` and picks a load address
- [ ] It reads `PT_INTERP`, loads the interpreter too, and enters the interpreter first
- [ ] `AT_BASE`, `AT_PHDR` and `AT_ENTRY` describe the right one of the two
- [ ] The system calls musl's dynamic linker asks for

musl comes first because its dynamic linker and C library are one file.

**Exit:** a dynamically linked musl `hello` prints its line, with musl's own linker loading it.

## F6 - glibc

- [ ] `ld-linux-x86-64.so.2` and `libc.so.6` load from the disk
- [ ] The system calls glibc needs at startup, found by running it
- [ ] A program that uses a second shared library

**Exit:** an unmodified, dynamically linked glibc program runs. This is upstream's M6.

## Small pieces, any time

Good for learning the code. Each is one branch.

- [ ] `brk` returns the current break when it cannot move it, not an error
- [ ] `getppid` returns the real parent, not always 1
- [ ] `kill` delivers signals other than `SIGCONT`
- [ ] More busybox applets linked in `/bin`, each with a session that runs it

## Not in this plan

- **File permissions:** upstream has a pull request open for them.
- **Networking, UEFI, SMP and graphics:** upstream lists them as later, and so do we.

## How we work

- `AGENTS.md` applies here too: our own code, no copied Linux source, no new dependency without a
  reason.
- One piece of work per branch, with the session that proves it in the same change.
- `./x fmt --check`, `./x clippy` and `./x test` pass before a merge.
- Pull from upstream before starting a piece. `kernel/syscall.rs` and `fs/` change often there.
- When a piece lands, tick it here and record in `PROGRESS.md` what the test proved.

## Open question

`AGENTS.md` section 7 says every commit is authored by the upstream owner's account. Whether
upstream takes commits from this fork under another account has to be asked before a pull request
goes there. It does not block work in the fork.
