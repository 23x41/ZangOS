//! Two processes that never give up the machine: the first prints in a tight
//! loop, the second prints once. Only the timer can hand the machine over.

#![no_std]
#![no_main]

use core::arch::asm;

const A_LINE: &[u8] = b"sched: A\n";
const B_LINE: &[u8] = b"sched: B\n";
const PARENT_LINE: &[u8] = b"sched: parent got the first child\n";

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
    let first = unsafe { syscall3(57, 0, 0, 0) };
    if first == 0 {
        // The first child prints and never waits for anything.
        for _ in 0..40 {
            print(A_LINE);
            let mut spin = 0u64;
            while spin < 2_000_000 {
                spin += 1;
            }
        }
        unsafe { syscall3(60, 0, 0, 0) };
        loop {}
    }
    let second = unsafe { syscall3(57, 0, 0, 0) };
    if second == 0 {
        print(B_LINE);
        unsafe { syscall3(60, 0, 0, 0) };
        loop {}
    }
    if first < 0 || second < 0 {
        print(b"sched: fork failed\n");
        unsafe { syscall3(60, 1, 0, 0) };
        loop {}
    }
    let waited = unsafe { syscall3(61, first as u64, 0, 0) };
    if waited == first {
        print(PARENT_LINE);
    } else {
        print(b"sched: wait failed\n");
    }
    unsafe { syscall3(60, 0, 0, 0) };
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
