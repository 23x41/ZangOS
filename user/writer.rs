//! A Linux program that writes a file on the disk and reads it back.

#![no_std]
#![no_main]

use core::arch::asm;

const PATH: &[u8] = b"/scratch.txt\0";
const TEXT: &[u8] = b"written by ZangOS\n";
static mut BUFFER: [u8; 32] = [0; 32];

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

fn print_number(label: &[u8], value: i64) {
    print(label);
    // A failed call comes back negative, and a negative number printed without
    // its sign reads as a small positive one: that is how a failed write once
    // looked like "wrote 22" instead of -22.
    if value < 0 {
        print(b"-");
    }
    let mut digits = [0u8; 20];
    let mut at = 20;
    let mut left = if value < 0 { -value } else { value } as u64;
    loop {
        at -= 1;
        digits[at] = b'0' + (left % 10) as u8;
        left /= 10;
        if left == 0 {
            break;
        }
    }
    print(&digits[at..]);
    print(b"\n");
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
        print(b"writer: open failed\n");
        unsafe { syscall3(60, 1, 0, 0) };
        loop {}
    }
    let wrote = unsafe { syscall3(1, fd as u64, TEXT.as_ptr() as u64, TEXT.len() as u64) };
    print_number(b"writer: wrote ", wrote);
    unsafe { syscall3(8, fd as u64, 0, 0) };
    let read = unsafe {
        syscall3(
            0,
            fd as u64,
            core::ptr::addr_of_mut!(BUFFER) as u64,
            TEXT.len() as u64,
        )
    };
    print_number(b"writer: read ", read);
    if read == TEXT.len() as i64 {
        let buffer = unsafe { &*core::ptr::addr_of!(BUFFER) };
        print(b"writer: read back: ");
        print(&buffer[..read as usize]);
    } else {
        print(b"writer: read back failed\n");
    }
    unsafe { syscall3(3, fd as u64, 0, 0) };
    unsafe { syscall3(60, 0, 0, 0) };
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
