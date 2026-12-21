//! Who runs next, and how the machine changes hands.
//!
//! Linux keeps the choice apart from what a process is (`kernel/sched/` beside
//! the process table). The same split here: `kernel::process` owns the table
//! and everything a process is, this module owns the choice of which one gets
//! the machine and the switch itself. Switching is cooperative for now: a
//! parent gives the machine up in wait4, a child gives it back when it exits,
//! and the timer takes it from a program that never yields.

use crate::arch::paging::{self, Space};
use crate::arch::Context;
use crate::kernel::process::{self, entry, Process, MAX};

/// The next slot after `from` that could run: in use, not ended, not waiting.
pub fn next_runnable(from: usize) -> Option<usize> {
    for step in 1..=MAX {
        let index = (from + step) % MAX;
        let process = unsafe { *entry(index) };
        if process.used && !process.exited && !process.waiting && !process.stopped {
            return Some(index);
        }
    }
    None
}

/// Gives the machine to a process: its own thread pointer first, then its
/// registers.
pub fn resume_at(index: usize) -> ! {
    let process = unsafe { *entry(index) };
    crate::arch::usermode::set_fs_base(process.fs_base);
    crate::arch::usermode::resume(&process.context)
}

/// Stops the running process until something wakes it, and gives the machine to
/// another one. It comes back at the system call it was making, which is how a
/// program that is waiting for a pipe starts again.
pub fn block(context: &Context) -> ! {
    unsafe {
        let me = entry(process::running());
        (*me).waiting = true;
        (*me).waiting_on = 0;
        (*me).context = *context;
    }
    loop {
        if let Some(index) = next_runnable(process::running()) {
            unsafe {
                process::set_running(index);
                let next = *entry(index);
                paging::enter(&next.space);
                resume_at(index)
            }
        }
        // Nothing else can run: wait for the clock and look again.
        crate::arch::interrupts::wait_for_interrupt();
    }
}

/// Wakes every process that is waiting for something other than a child.
pub fn wake_waiters() {
    for index in 0..MAX {
        unsafe {
            let process = entry(index);
            if (*process).used && (*process).waiting && (*process).waiting_on == 0 {
                (*process).waiting = false;
            }
        }
    }
}

/// Hands the machine to the next runnable process, if there is one. Called from
/// the timer, with the registers the program was interrupted at.
pub fn preempt(context: Context) -> Option<(Space, Context)> {
    let me = process::running();
    unsafe {
        (*entry(me)).context = context;
    }
    let index = next_runnable(me)?;
    if index == me {
        return None;
    }
    process::set_running(index);
    let process: Process = unsafe { *entry(index) };
    // The next process's thread pointer goes with it.
    crate::arch::usermode::set_fs_base(process.fs_base);
    Some((process.space, process.context))
}
