//! A Linux program that replaces itself with another program, which is how
//! busybox runs each of its applets.

#![no_std]
#![no_main]

use core::arch::asm;

const MESSAGE: &[u8] = b"chain: exec /hello\n";
const FAILED: &[u8] = b"chain: exec failed\n";
const PATH: &[u8] = b"/hello";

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

#[no_mangle]
pub extern "C" fn _start() -> ! {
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
