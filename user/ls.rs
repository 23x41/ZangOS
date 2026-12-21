//! A Linux program that lists a directory the way a real one does: open the
//! directory, then getdents64 until it stops filling the buffer.

#![no_std]
#![no_main]

use core::arch::asm;

const DOCS: &[u8] = b"/docs\0";
const ROOT: &[u8] = b"/\0";
const SIZE: usize = 512;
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

fn print_number(value: i64) {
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
}

/// Lists one directory and returns how many entries it saw.
fn list(path: &[u8], label: &[u8]) -> i64 {
    let fd = unsafe { syscall3(2, path.as_ptr() as u64, 0, path.len() as u64) };
    if fd < 0 {
        print(label);
        print(b" could not be opened\n");
        return -1;
    }
    print(label);
    print(b":");
    let mut total = 0;
    loop {
        let read = unsafe {
            syscall3(
                217,
                fd as u64,
                core::ptr::addr_of_mut!(BUFFER) as u64,
                SIZE as u64,
            )
        };
        if read <= 0 {
            break;
        }
        let mut at = 0usize;
        while at < read as usize {
            let record = unsafe {
                core::ptr::read_unaligned(core::ptr::addr_of!(BUFFER).cast::<u8>().add(at + 16) as *const u16)
            } as usize;
            if record == 0 {
                break;
            }
            let kind = unsafe { *core::ptr::addr_of!(BUFFER).cast::<u8>().add(at + 18) };
            let mut name = [0u8; 32];
            let mut length = 0;
            while length < 31 {
                let byte = unsafe { *core::ptr::addr_of!(BUFFER).cast::<u8>().add(at + 19 + length) };
                if byte == 0 {
                    break;
                }
                name[length] = byte;
                length += 1;
            }
            print(b" ");
            print(&name[..length]);
            print(if kind == 4 { b"/\0" } else { b"" });
            total += 1;
            at += record;
        }
    }
    unsafe { syscall3(3, fd as u64, 0, 0) };
    print(b" (");
    print_number(total);
    print(b" entries)\n");
    total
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
    let docs = list(DOCS, b"ls: /docs");
    let root = list(ROOT, b"ls: /");
    if docs == 1 && root > 10 {
        print(b"ls: both directories listed\n");
        unsafe { syscall3(60, 0, 0, 0) };
    } else {
        print(b"ls: unexpected counts\n");
        unsafe { syscall3(60, 1, 0, 0) };
    }
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
