//! A Linux program that opens a file by a path with a directory in it.

#![no_std]
#![no_main]

use core::arch::asm;

const PATH: &[u8] = b"/docs/readme.txt\0";
const MISSING: &[u8] = b"/docs/nothing.txt\0";
const SIZE: usize = 64;
static mut BUFFER: [u8; SIZE] = [0; SIZE];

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
    let fd = unsafe { syscall3(2, PATH.as_ptr() as u64, 0, PATH.len() as u64) };
    if fd < 0 {
        print(b"dirs: open /docs/readme.txt failed\n");
        unsafe { syscall3(60, 1, 0, 0) };
        loop {}
    }
    let read = unsafe {
        syscall3(
            0,
            fd as u64,
            core::ptr::addr_of_mut!(BUFFER) as u64,
            SIZE as u64,
        )
    };
    if read > 0 && read as usize <= SIZE {
        // A raw slice, because indexing with a checked length would make the
        // compiler emit an unwind path this program has no room for.
        let text = unsafe {
            core::slice::from_raw_parts(core::ptr::addr_of!(BUFFER) as *const u8, read as usize)
        };
        print(b"dirs: read through a directory: ");
        print(text);
    } else {
        print(b"dirs: read failed\n");
    }
    let missing = unsafe { syscall3(2, MISSING.as_ptr() as u64, 0, MISSING.len() as u64) };
    if missing < 0 {
        print(b"dirs: a missing name in a directory is not found\n");
    } else {
        print(b"dirs: a missing name was opened anyway\n");
    }
    unsafe { syscall3(60, 0, 0, 0) };
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
