//! A Linux program that exercises the system calls ZangOS offers: open, read,
//! write, brk and getpid. Built for Linux, with no libc.

#![no_std]
#![no_main]

use core::arch::asm;

static mut BUFFER: [u8; 256] = [0; 256];
static mut NUMBER: [u8; 24] = [0; 24];

const PATH: &[u8] = b"/motd.txt";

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

unsafe fn write(text: &[u8]) {
    unsafe {
        syscall3(1, 1, text.as_ptr() as u64, text.len() as u64);
    }
}

/// Writes a small decimal number, so the program can report what it got.
unsafe fn write_number(mut value: u64) {
    unsafe {
        let buffer = core::ptr::addr_of_mut!(NUMBER) as *mut u8;
        let mut digits = 0;
        if value == 0 {
            *buffer = b'0';
            digits = 1;
        }
        while value > 0 {
            *buffer.add(digits) = b'0' + (value % 10) as u8;
            value /= 10;
            digits += 1;
        }
        for index in 0..digits / 2 {
            core::ptr::swap(buffer.add(index), buffer.add(digits - 1 - index));
        }
        let slice = core::slice::from_raw_parts(buffer, digits);
        write(slice);
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    unsafe {
        let fd = syscall3(2, PATH.as_ptr() as u64, 0, PATH.len() as u64);
        if fd < 0 {
            write(b"probe: open failed\n");
            syscall3(60, 1, 0, 0);
        }
        write(b"probe: opened /motd.txt\n");

        let buffer = core::ptr::addr_of_mut!(BUFFER) as *mut u8;
        let read = syscall3(0, fd as u64, buffer as u64, 256);
        if read <= 0 {
            write(b"probe: read failed\n");
            syscall3(60, 1, 0, 0);
        }
        write(b"probe: read ");
        write_number(read as u64);
        write(b" bytes\n");
        write(core::slice::from_raw_parts(buffer, read as usize));

        syscall3(3, fd as u64, 0, 0);

        let heap = syscall3(12, 0, 0, 0);
        write(b"probe: heap at ");
        write_number(heap as u64);
        write(b"\n");

        let moved = syscall3(12, (heap + 4096) as u64, 0, 0);
        write(b"probe: heap now at ");
        write_number(moved as u64);
        write(b"\n");

        let pid = syscall3(39, 0, 0, 0);
        write(b"probe: pid ");
        write_number(pid as u64);
        write(b"\n");

        write(b"probe: ok\n");
        syscall3(60, 0, 0, 0);
    }
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
