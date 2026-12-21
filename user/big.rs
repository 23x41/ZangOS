//! A Linux program whose file is much larger than the loader used to hold: the
//! data below is real bytes on disk, not zeroed memory.

#![no_std]
#![no_main]

use core::arch::asm;

const SIZE: usize = 262144;
static DATA: [u8; SIZE] = [b'z'; SIZE];
const MESSAGE: &[u8] = b"big: a large program ran\n";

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
    // Touch the whole array so it has to be there, and count what is not 'z'.
    let mut wrong = 0u64;
    let data = unsafe { core::slice::from_raw_parts(core::ptr::addr_of!(DATA) as *const u8, SIZE) };
    for byte in data {
        if *byte != b'z' {
            wrong += 1;
        }
    }
    if wrong == 0 {
        print(MESSAGE);
    } else {
        print(b"big: the data did not arrive\n");
    }
    unsafe { syscall3(60, 0, 0, 0) };
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
