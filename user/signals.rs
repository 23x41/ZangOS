//! A Linux program that asks the kernel to call it when the terminal is
//! interrupted, and proves the handler both runs and comes back: the handler
//! says so, and the main loop carries on from where it was and ends the program.

#![no_std]
#![no_main]

use core::arch::asm;

const SIGINT: u64 = 2;
const SYS_WRITE: u64 = 1;
const SYS_RT_SIGACTION: u64 = 13;
const SYS_NANOSLEEP: u64 = 35;
const SYS_EXIT: u64 = 60;

static mut ACTION: [u64; 4] = [0; 4];
static mut SLEEP: [u64; 2] = [0, 100_000_000];
static mut CALLED: u64 = 0;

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

#[inline(always)]
unsafe fn syscall4(number: u64, first: u64, second: u64, third: u64, fourth: u64) -> i64 {
    let result: i64;
    unsafe {
        asm!(
            "syscall",
            inlateout("rax") number as i64 => result,
            in("rdi") first,
            in("rsi") second,
            in("rdx") third,
            in("r10") fourth,
            lateout("rcx") _,
            lateout("r11") _,
        );
    }
    result
}

unsafe fn write(text: &[u8]) {
    unsafe {
        syscall3(SYS_WRITE, 1, text.as_ptr() as u64, text.len() as u64);
    }
}

/// Called by the kernel when Ctrl-C arrives. It says so and returns: what
/// happens after the return is the kernel's business, not the handler's.
extern "C" fn interrupted(_signal: u64) {
    unsafe {
        CALLED = 1;
        write(b"signals: handler called\n");
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    unsafe {
        let action = core::ptr::addr_of_mut!(ACTION) as *mut u64;
        action.write(interrupted as *const () as usize as u64); // the handler
        action.add(1).write(0); // no flags
        action.add(2).write(0); // the kernel returns for us
        action.add(3).write(0); // no signals blocked
        let result = syscall4(
            SYS_RT_SIGACTION,
            SIGINT,
            core::ptr::addr_of!(ACTION) as u64,
            0,
            8,
        );
        if result != 0 {
            write(b"signals: rt_sigaction failed\n");
            syscall3(SYS_EXIT, 1, 0, 0);
        }
        write(b"signals: waiting for an interrupt\n");
    }
    loop {
        unsafe {
            if CALLED == 1 {
                write(b"signals: back in the main program after the handler\n");
                syscall3(SYS_EXIT, 0, 0, 0);
            }
            syscall3(
                SYS_NANOSLEEP,
                core::ptr::addr_of!(SLEEP) as u64,
                0,
                0,
            );
        }
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
