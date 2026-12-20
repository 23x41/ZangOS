//! A Linux program, built for Linux, with no libc: it talks to the kernel with
//! the system-call instruction directly. The same file runs on Linux and, when
//! the ELF loader is done, on ZangOS.

#![no_std]
#![no_main]

use core::arch::asm;

const MESSAGE: &[u8] = b"hello from a Linux binary\n";

#[no_mangle]
pub extern "C" fn _start() -> ! {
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
