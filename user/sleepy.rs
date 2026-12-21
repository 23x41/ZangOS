//! A process that sleeps, and a parent that runs while it does.
//!
//! The sleep is the kernel's: a process that asked for a second gives up the
//! machine, and the parent has it until the clock says the second is over. If
//! the kernel sat inside the system call instead of sleeping, the parent would
//! not print a line until the child was done, and the lines below would come
//! out in the other order.

#![no_std]
#![no_main]

use core::arch::asm;

const PARENT_LINE: &[u8] = b"sleepy: parent runs\n";
const CHILD_LINE: &[u8] = b"sleepy: child woke after a second\n";
const DONE_LINE: &[u8] = b"sleepy: parent got the child\n";

#[inline(always)]
unsafe fn syscall3(number: u64, first: u64, second: u64, third: u64) -> i64 {
    let result: i64;
    unsafe {
        asm!(
            "syscall",
            inlateout("rax") number as i64 => result,
            in("rdi") first,
            in("rsi") second,
            in("rdx") third,
            lateout("rcx") _,
            lateout("r11") _,
        );
    }
    result
}

fn print(text: &[u8]) {
    unsafe {
        syscall3(1, 1, text.as_ptr() as u64, text.len() as u64);
    }
}

/// Sleeps for a whole number of seconds through the Linux call: the request is
/// a `struct timespec`, seconds and nanoseconds.
fn sleep(seconds: u64) {
    let request = [seconds, 0u64];
    unsafe {
        syscall3(35, request.as_ptr() as u64, 0, 0);
    }
}

/// A length of time that does not exist is refused with EINVAL, the way Linux
/// refuses it: a nanosecond count of a whole second is not a length.
fn check_invalid_length() {
    let request = [0u64, 1_000_000_000u64];
    let result = unsafe { syscall3(35, request.as_ptr() as u64, 0, 0) };
    if result == -22 {
        print(b"sleepy: a nanosecond count of a second is refused\n");
    } else {
        print(b"sleepy: an invalid length was not refused\n");
    }
}

// The kernel starts a program with the stack pointer on a 16-byte boundary, as
// the ABI says: argc sits there. Rust expects to be called instead, so this
// entry lines the stack up and calls the real start.
core::arch::global_asm!(
    ".section .text",
    ".globl _start",
    "_start:",
    "and rsp, -16",
    "call program_main",
    "hlt",
);

#[no_mangle]
pub extern "C" fn program_main() -> ! {
    check_invalid_length();
    let child = unsafe { syscall3(57, 0, 0, 0) };
    if child == 0 {
        sleep(1);
        print(CHILD_LINE);
        unsafe { syscall3(60, 0, 0, 0) };
        loop {}
    }
    if child < 0 {
        print(b"sleepy: fork failed\n");
        unsafe { syscall3(60, 1, 0, 0) };
        loop {}
    }
    // The parent works while the child sleeps. The spin only makes the loop
    // take long enough for the child to be asleep before it ends.
    for _ in 0..8 {
        print(PARENT_LINE);
        let mut spin = 0u64;
        while spin < 300_000 {
            spin += 1;
        }
    }
    let waited = unsafe { syscall3(61, child as u64, 0, 0) };
    if waited == child {
        print(DONE_LINE);
    } else {
        print(b"sleepy: wait failed\n");
    }
    unsafe { syscall3(60, 0, 0, 0) };
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
