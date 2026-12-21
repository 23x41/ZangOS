//! A Linux program, built for Linux, with no libc: it talks to the kernel with
//! the system-call instruction directly. The same file runs on Linux and, when
//! the ELF loader is done, on ZangOS.

#![no_std]
#![no_main]

use core::arch::asm;

const MESSAGE: &[u8] = b"hello from a Linux binary\n";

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
        asm!(
            "syscall",
            in("rax") 1u64,   // write
            in("rdi") 1u64,   // stdout
            in("rsi") MESSAGE.as_ptr(),
            in("rdx") MESSAGE.len() as u64,
            lateout("rcx") _,
            lateout("r11") _,
        );
        asm!(
            "syscall",
            in("rax") 60u64,  // exit
            in("rdi") 0u64,
            lateout("rcx") _,
            lateout("r11") _,
        );
    }
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
