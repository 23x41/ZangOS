# Part III: Working on it {.part}

# The development loop

```sh
git switch main && git pull
git fetch upstream && git merge upstream/main   # if you work in a fork
git switch -c short-name

# edit, then:
./x build                    # does it compile?
./x run                      # try it by hand
./x fmt && ./x clippy
./x test                     # the proof
git commit
```

The full test takes several minutes because it boots the system 33 times and types at human speed. While you work, run only the sessions you need. Save this as a file outside the repository, for example `~/onetest.py`:

```python
import importlib.util, sys
spec = importlib.util.spec_from_file_location("bt", "scripts/boot-test.py")
bt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bt)
wanted = sys.argv[1].split(",")
bt.SESSIONS = [s for s in bt.SESSIONS if s["name"] in wanted]
sys.argv = ["boot-test", "zangos.img", "artifacts"]
sys.exit(bt.main())
```

```sh
./x image && python3 ~/onetest.py fork,cat
```

Each session boots its own copy of the disk and uses its own files, so you can run different sessions at the same time in separate terminals. Run the complete `./x test` before you open a pull request.

# The boot test

`scripts/boot-test.py` holds a list of sessions. Each one boots a fresh copy of the image, waits for `ZANGOS-READY`, checks the standard boot lines, presses keys through the QEMU monitor, and searches the serial log.

| Field | Meaning |
| --- | --- |
| `name` | the session's name and the prefix of its files in `artifacts/` |
| `wait` | lines that must appear before any key is pressed |
| `keys` | pairs of a key and the line that must follow it |
| `type` | keys typed afterwards, by QEMU name: `spc`, `ret`, `slash`, `dot`, `shift-backslash` |
| `type_delay` | seconds between those keys; use 1.0 for shell sessions |
| `expect` | lines that must appear after the last key report |
| `absent` | lines that must not appear anywhere |
| `reboot` | boot the same disk again and check what survived |

Every session leaves a serial log and a screenshot in `artifacts/`. When one fails, read `artifacts/<name>-serial.log` first.

**Writing a good session**

- Expect text that only the working feature can print. The shell echoes what you type, so `echo hi` puts `hi` in the log even if `echo` is broken.
- Add an `absent` line for the likely failure, such as `not found` or `unknown number`.
- Watch it fail before you write the fix. A test that has never failed has not proved anything.

# Worked example: fixing getppid

`getppid` returns 1 for every process, which is wrong for a child of anything but the first process. This is a complete change, from test to fix. **These steps were run against the current code: the test failed before the fix and passed after it.**

## Step 1: a program that shows the bug

Create `user/parent.rs`. Copy the top of `user/forker.rs` (everything above `program_main`: the attributes, `STATUS`, `syscall3`, `print` and `_start`), then add:

```rust
#[no_mangle]
pub extern "C" fn program_main() -> ! {
    let me = unsafe { syscall3(39, 0, 0, 0) }; // getpid
    let pid = unsafe { syscall3(57, 0, 0, 0) }; // fork
    if pid == 0 {
        let parent = unsafe { syscall3(110, 0, 0, 0) }; // getppid
        if parent == me {
            print(b"parent: the child knows its parent\n");
        } else {
            print(b"parent: getppid is wrong\n");
        }
        unsafe { syscall3(60, 0, 0, 0) };
        loop {}
    }
    let status_at = core::ptr::addr_of_mut!(STATUS) as u64;
    unsafe { syscall3(61, pid as u64, status_at, 0) }; // wait4
    unsafe { syscall3(60, 0, 0, 0) };
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
```

## Step 2: put it on the disk

In `x`, make three edits:

1. add `PARENT_BIN="target/parent-linux"` beside the other names;
2. add `parent` to the list in `build_user`;
3. add `"$PARENT_BIN"` to the `mkimage.py` line, before `"$BUSYBOX"`.

The image now has one more file, so in `scripts/boot-test.py` change `FS: 31 entries on the disk` to `FS: 32 entries on the disk`. **Every session fails if you forget this.**

## Step 3: add the session

Every letter key in the boot menu is taken, so start the program from the shell:

```python
{
    "name": "parent",
    "wait": ["TICKS: 200"],
    "keys": [("q", "ELF: loaded /busybox")],
    "type": ["slash", "p", "a", "r", "e", "n", "t", "ret"],
    "type_delay": 1.0,
    "expect": ["parent: the child knows its parent"],
    "absent": ["getppid is wrong"],
},
```

Run it. It should fail, with `parent: getppid is wrong` in the log.

## Step 4: fix the kernel

The process table already stores the parent. In `kernel/process.rs`:

```rust
/// The pid of the running process's parent, or zero for the first process.
pub fn parent() -> u64 {
    unsafe { (*entry(running())).parent }
}
```

In `kernel/syscall.rs`, change one line of `dispatch`:

```rust
SYS_GETPPID => crate::kernel::process::parent(),
```

## Step 5: finish

Run the session again, then `./x fmt --check`, `./x clippy` and the full `./x test`. Record what it proved in `PROGRESS.md`, and commit with a message that says what was wrong.

# Common tasks

## Add a system call

1. Add the number to `arch/x86_64/include/abi.rs`. Take it from the x86-64 Linux table.
2. Read the man page for the arguments, the result and the errors.
3. Add an arm to `dispatch` in `kernel/syscall.rs`, returning a negative error code on failure.
4. If it can block, change nothing before `block`.
5. Write a program in `user/` that checks the normal case and at least one error, and a session that runs it.

`dispatch` unpacks only the first four arguments. For the fifth and sixth, use `arguments[4]` and `arguments[5]`.

## Add a busybox applet

In `scripts/mkimage.py`, add a line to the `bin` directory, for example `("head", b"/busybox", KIND_SYMLINK)`. Raise the entry count in `boot-test.py`, boot, and run the applet from the shell. If the log prints `unknown number N`, you have found your next system call.

## Raise the kernel size limit

Four numbers must change together. This was tested with 1,024 sectors and a kernel about 200 KB larger than today's; the `fork`, `cat`, `persist` and `fault` sessions passed.

| File | Change |
| --- | --- |
| `arch/x86_64/boot/boot.s` | `movw $200, %si` to `movw $1024, %si` |
| `scripts/mkimage.py` | `SECTORS = 200` to `1024` |
| `scripts/mkimage.py` | `FS_LBA = 201` to `1025` |
| `fs/mod.rs` | `SUPERBLOCK_LBA: u32 = 201` to `1025` |

1,024 sectors end at `0x87E00`. Do not go much higher: the area just below `0xA0000` belongs to the BIOS and video memory. A much larger kernel needs a loader that copies itself above 1 MiB.

## Check that kernel data still fits

```sh
nm target/x86_64-unknown-none/release/zangos-kernel | grep __stack_top
```

The address must stay below `0x1800000`, where process memory begins. Today it is `0x141e000`.

## Add a driver

1. Put it under `drivers/` in the folder Linux would use.
2. Reach ports through `Port`; keep assembly in `arch/`.
3. Give it an `init()` that returns whether the device answered, and call it from `kmain`.
4. If it uses an interrupt, unmask it in `pic.rs` and handle its vector in `irq_dispatch`. Lines 8 to 15 arrive through the second controller, so **line 2 on the first controller must be unmasked too**. Today's mask, `0xFC`, blocks it.
5. Keep the interrupt handler short: take the data, queue it, wake whoever waits.

# Debugging

## Read the fault report

```text
FAULT: page fault (vector 14, error 0x6) at rip 0x0000000000401a2c
       address 0x0000000000000008 rsp ... code ... last call 9
CALLS: 12 12 9 21 257 5 9 3
```

This is an example. Read it in this order:

- **`rip`** is where it happened. From `0x400000` to `0xC00000` it is the program; below that it is the kernel.
- **`address`** is the memory it touched. A small number means a null pointer plus a field offset.
- **`error`** for a page fault is a set of bits: 1 the page was present, 2 it was a write, 4 it came from user mode. So 6 means a user program wrote to an unmapped page.
- **`last call`** and **`CALLS`** are the most recent system calls, oldest first. The bug is often in what the last one returned.

Turn a kernel address into a function name:

```sh
nm -nC target/x86_64-unknown-none/release/zangos-kernel | less
```

Find the last symbol whose address is not above `rip`.

## Use GDB

```sh
qemu-system-x86_64 -m 128M -drive format=raw,file=zangos.img,if=ide \
    -serial stdio -s -S
# in another terminal
gdb target/x86_64-unknown-none/release/zangos-kernel \
    -ex 'target remote :1234' -ex 'hbreak kmain' -ex 'continue'
```

Use `hbreak` for the first breakpoint. The boot sector has not loaded the kernel yet, and loading it would overwrite an ordinary breakpoint. The build is optimised, so some variables will not be visible.

## Ask QEMU

| Tool | Shows |
| --- | --- |
| `-d int,cpu_reset -no-reboot` | every interrupt, and the state at a triple fault |
| monitor: `info registers` | the CPU state |
| monitor: `info mem` | which addresses are mapped, and how |
| monitor: `x /16gx 0x7ff000` | memory at an address |

## Match the symptom

| Symptom | Look at |
| --- | --- |
| QEMU restarts over and over | a triple fault: bad page tables, or a fault before the interrupt table exists |
| log stops after `P` or `PB` | early boot, see "Boot" |
| every session fails at once | the `FS: N entries` line in `BOOT_LINES` |
| the shell hangs after a pipeline | a pipe end left open, or a process nobody wakes |
| a program dies only when others are running | registers lost in a switch, see the next chapter |
| `the name does not fit` | names stop at 15 characters |

# Known gaps

These come from reading the code. Some are listed as unfinished in the project's own documents; others are not written down anywhere else. None needs a clever program to trigger it. Each is a reasonable piece of work.

| Gap | Effect | Where |
| --- | --- | --- |
| User pointers are used without checks | a program can make the kernel read or write any mapped memory, including its own | `kernel/syscall.rs` |
| The ELF loader does not check a segment's end address | a malformed file can overwrite memory outside the window | `fs/elf.rs` |
| A user fault halts the machine | one bad program ends the session | `interrupts.rs` |
| Floating-point and SSE registers are not saved on a switch | two programs using them at once can corrupt each other | `include/context.rs` |
| `wait4` always writes the status | a null status pointer, which Linux allows, writes to the wrong memory | `kernel/process.rs` |
| `fork` copies pipe descriptors without counting them, and `exit` does not close them | end-of-file on a pipe can arrive early or never | `kernel/process.rs` |
| `execve` loads over the old program before it knows the load works | a failed `execve` can return to a damaged program | `kernel/syscall.rs` |
| Ctrl-C is noticed only at a system call | a program in a tight loop cannot be interrupted | `drivers/tty/console.rs` |
| `brk` returns an error when refused | Linux returns the current break | `kernel/syscall.rs` |
| The wall clock counts from boot | programs see January 1970 | `kernel/time/timekeeping.rs` |
| `AT_RANDOM` bytes are fixed | anything that relies on them for security is predictable | `arch/x86_64/kernel/stack.rs` |

> ZangOS has **no security boundary** today. Do not run programs you do not trust on it, and do not put it on a network, until the first three are fixed.
