//! A Linux program that replaces itself with another program, which is how
//! busybox runs each of its applets.

#![no_std]
#![no_main]

use core::arch::asm;

const MESSAGE: &[u8] = b"chain: exec /hello\n";
const FAILED: &[u8] = b"chain: exec failed\n";
const PATH: &[u8] = b"/hello\0";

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
    unsafe {
        syscall3(1, 1, MESSAGE.as_ptr() as u64, MESSAGE.len() as u64);
        syscall3(59, PATH.as_ptr() as u64, 0, PATH.len() as u64);
        syscall3(1, 1, FAILED.as_ptr() as u64, FAILED.len() as u64);
        syscall3(60, 1, 0, 0);
    }
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
