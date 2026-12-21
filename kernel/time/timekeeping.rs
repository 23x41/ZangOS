//! What the clock says: the seconds since boot, in the shapes a program asks
//! for them.
//!
//! Linux keeps the clock in `kernel/time/timekeeping.c` and the calls that read
//! it in `time.c` and `posix-timers.c`. The clock
//! here is the timer, which ticks a hundred times a second, so a second is a
//! hundred ticks and the part below it is what is left of them.

use crate::arch::timer;

/// The wall clock in a `struct timespec`: seconds, then nanoseconds.
pub fn clock_gettime(out: *mut u8) -> u64 {
    let ticks = timer::ticks();
    unsafe {
        core::ptr::write_unaligned(out as *mut u64, ticks / 100);
        core::ptr::write_unaligned(out.add(8) as *mut u64, (ticks % 100) * 10_000_000);
    }
    0
}

/// The wall clock in a `struct timeval`: seconds, then microseconds.
pub fn gettimeofday(out: *mut u8) -> u64 {
    let ticks = timer::ticks();
    unsafe {
        core::ptr::write_unaligned(out as *mut u64, ticks / 100);
        core::ptr::write_unaligned(out.add(8) as *mut u64, (ticks % 100) * 10_000);
    }
    0
}
