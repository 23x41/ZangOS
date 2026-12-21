//! The process table.
//!
//! One slot per process: its address space, the registers it comes back to,
//! and how it ended. The kernel itself is not a process. Switching is
//! cooperative for now: a parent gives the machine up in wait4, and a child
//! gives it back when it exits.

use crate::paging::{self, Space};

/// The registers a program comes back to. The layout matches the frame the
/// system-call entry stub builds and the one `resume_user` reads, so the
/// offsets in the assembly are the fields below in order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context {
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub rip: u64,
    pub rsp: u64,
    pub rflags: u64,
}

const NO_CONTEXT: Context = Context {
    rax: 0,
    rbx: 0,
    rcx: 0,
    rdx: 0,
    rsi: 0,
    rdi: 0,
    rbp: 0,
    r8: 0,
    r9: 0,
    r10: 0,
    r11: 0,
    r12: 0,
    r13: 0,
    r14: 0,
    r15: 0,
    rip: 0,
    rsp: 0,
    rflags: 0,
};

#[derive(Clone, Copy)]
struct Process {
    used: bool,
    pid: u64,
    parent: u64,
    exited: bool,
    /// A process the terminal stopped. It keeps its memory and its place; it
    /// just does not get the machine until it is continued.
    stopped: bool,
    /// The base of this process's thread pointer. It lives in a register of the
    /// machine, not in memory, so it is kept here and put back whenever the
    /// machine is handed to this process - otherwise one program's thread
    /// pointer follows another program into its own code.
    fs_base: u64,
    /// The directory this process is working in, as the id a child entry names
    /// as its parent.
    cwd: u32,
    /// Whether the parent has already been told about this stop. A stop is
    /// news once: a parent that asks again hears nothing new, the way it would
    /// from any other system.
    stop_reported: bool,
    status: i64,
    waiting: bool,
    waiting_on: u64,
    status_at: u64,
    space: Space,
    context: Context,
    /// Where this process's heap and mapped memory are up to. They belong to a
    /// process, not to the machine: a program that grows its heap must not move
    /// another program's.
    heap_top: u64,
    mmap_top: u64,
    /// The handler a program asked to be called for a signal, and the code the
    /// kernel returns through when it does, indexed by signal number.
    /// The files this process has open. A descriptor belongs to the program
    /// that opened it: another program's opens must not appear in it, and a
    /// program that replaces itself must not take the shell's away.
    fds: [crate::syscall::OpenFile; crate::syscall::MAX_FDS],
    handlers: [u64; 8],
    restorers: [u64; 8],
    /// Where the program was when the handler was called, so it can go back.
    interrupted: Context,
    interrupted_at: u64,
}

const EMPTY: Process = Process {
    used: false,
    pid: 0,
    parent: 0,
    exited: false,
    stopped: false,
    fs_base: 0,
    cwd: crate::fs::ROOT_ID,
    stop_reported: false,
    status: 0,
    waiting: false,
    waiting_on: 0,
    status_at: 0,
    space: Space { pml4: 0, window: 0 },
    context: NO_CONTEXT,
    heap_top: crate::syscall::HEAP_START,
    mmap_top: crate::syscall::MMAP_START,
    fds: [crate::syscall::CLOSED; crate::syscall::MAX_FDS],
    handlers: [0; 8],
    restorers: [0; 8],
    interrupted: NO_CONTEXT,
    interrupted_at: 0,
};

const MAX: usize = 4;

static mut TABLE: [Process; MAX] = [EMPTY; MAX];
static mut CURRENT: usize = 0;
static mut NEXT_PID: u64 = 2;

/// Returns the pid wait4 gives back when there is nothing to wait for.
pub const NO_CHILD: u64 = u64::MAX;

fn entry(index: usize) -> *mut Process {
    unsafe { (core::ptr::addr_of_mut!(TABLE) as *mut Process).add(index) }
}

fn running() -> usize {
    unsafe { CURRENT }
}

/// The running process's address space.
pub fn space() -> Space {
    unsafe { (*entry(running())).space }
}

/// Records where the running program was, so the kernel can bring it back.
pub fn save(context: &Context) {
    unsafe {
        (*entry(running())).context = *context;
    }
}

/// Puts the first process in the table, in the space it was given.
pub fn start(space: Space) {
    unsafe {
        entry(0).write(Process {
            used: true,
            pid: 1,
            parent: 0,
            space,
            fds: [crate::syscall::CLOSED; crate::syscall::MAX_FDS],
            heap_top: crate::syscall::HEAP_START,
            mmap_top: crate::syscall::MMAP_START,
            ..EMPTY
        });
        CURRENT = 0;
        NEXT_PID = 2;
    }
}

pub fn current() -> u64 {
    unsafe { (*entry(running())).pid }
}

/// Stops a process the terminal asked to stop, and gives the machine away. A
/// parent waiting for it gets the news, the way it gets an exit.
pub fn stop(context: &Context, status: i64) -> ! {
    let index = running();
    let me = unsafe { *entry(index) };
    unsafe {
        (*entry(index)).stopped = true;
        (*entry(index)).status = status;
        (*entry(index)).context = *context;
    }
    for other in 0..MAX {
        let parent = unsafe { *entry(other) };
        if !parent.used || parent.pid != me.parent || !parent.waiting {
            continue;
        }
        if parent.waiting_on != me.pid {
            continue;
        }

        unsafe {
            let at = paging::physical(&parent.space, parent.status_at);
            // A stopped status is already in the shape a waiting parent reads:
            // the signal above, 0x7f below. It is not an exit status, so it is
            // not packed the way one is.
            core::ptr::write_volatile(at as *mut i32, status as i32);
            let back = entry(other);
            (*back).waiting = false;
            (*back).context.rax = me.pid;
            CURRENT = other;
            paging::enter(&parent.space);
            crate::usermode::resume(&(*back).context)
        }
    }
    block(context)
}

/// The thread pointer of the running process.
pub fn fs_base() -> u64 {
    unsafe { (*entry(running())).fs_base }
}

/// The directory the running process is working in.
pub fn cwd() -> u32 {
    unsafe { (*entry(running())).cwd }
}

pub fn set_cwd(at: u32) {
    unsafe {
        (*entry(running())).cwd = at;
    }
}

/// Remembers the thread pointer of the running process, so it survives a
/// switch to another one.
pub fn set_fs_base(base: u64) {
    unsafe {
        (*entry(running())).fs_base = base;
    }
    crate::usermode::set_fs_base(base);
}

/// Gives the machine to a process: its own thread pointer first, then its
/// registers.
pub fn resume_at(index: usize) -> ! {
    let process = unsafe { *entry(index) };
    crate::usermode::set_fs_base(process.fs_base);
    crate::usermode::resume(&process.context)
}

/// Continues a stopped process, so it carries on where it was stopped.
pub fn continue_process(pid: u64) {
    for index in 0..MAX {
        unsafe {
            let process = entry(index);
            if (*process).used && (*process).stopped && (pid == 0 || (*process).pid == pid) {
                (*process).stopped = false;
                (*process).stop_reported = false;
                crate::print_line(&format_args!(
                    "CONTINUE: process {} runs again",
                    (*process).pid
                ));
            }
        }
    }
}

/// Stops the running process until something wakes it, and gives the machine to
/// another one. It comes back at the system call it was making, which is how a
/// program that is waiting for a pipe starts again.
pub fn block(context: &Context) -> ! {
    unsafe {
        let me = entry(running());
        (*me).waiting = true;
        (*me).waiting_on = 0;
        (*me).context = *context;
    }
    loop {
        if let Some(index) = next_runnable(running()) {
            unsafe {
                CURRENT = index;
                let next = *entry(index);
                paging::enter(&next.space);
                resume_at(index)
            }
        }
        // Nothing else can run: wait for the clock and look again.
        unsafe { core::arch::asm!("sti", "hlt", "cli", options(nomem, nostack)) };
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

/// The running process's open files.
pub fn fds() -> *mut crate::syscall::OpenFile {
    unsafe { (*entry(running())).fds.as_mut_ptr() }
}

/// The handler and the return code a program installed for a signal, if any.
pub fn handler(signal: u64) -> Option<(u64, u64)> {
    if signal >= 8 {
        return None;
    }
    unsafe {
        let process = &mut *entry(running());
        if process.handlers[signal as usize] == 0 {
            return None;
        }
        Some((
            process.handlers[signal as usize],
            process.restorers[signal as usize],
        ))
    }
}

pub fn set_handler(signal: u64, handler: u64, restorer: u64) {
    if signal >= 8 {
        return;
    }
    unsafe {
        let process = &mut *entry(running());
        process.handlers[signal as usize] = handler;
        process.restorers[signal as usize] = restorer;
    }
}

/// Remembers where a program was, so a signal handler can return to it.
pub fn set_interrupted(context: Context) {
    unsafe {
        let process = &mut *entry(running());
        process.interrupted = context;
        process.interrupted_at = 1;
    }
}

pub fn interrupted() -> Option<Context> {
    unsafe {
        let process = &mut *entry(running());
        if process.interrupted_at == 0 {
            return None;
        }
        process.interrupted_at = 0;
        Some(process.interrupted)
    }
}

/// Where the running process's heap is up to.
pub fn heap_top() -> u64 {
    unsafe { (*entry(running())).heap_top }
}

pub fn set_heap_top(at: u64) {
    unsafe {
        (*entry(running())).heap_top = at;
    }
}

/// Where the running process's mapped memory is up to.
pub fn mmap_top() -> u64 {
    unsafe { (*entry(running())).mmap_top }
}

pub fn set_mmap_top(at: u64) {
    unsafe {
        (*entry(running())).mmap_top = at;
    }
}

/// Copies a process: a new address space with the same memory in it, and the
/// same registers, except that the copy returns zero.
pub fn fork(context: &Context) -> Result<u64, ()> {
    let parent = unsafe { *entry(running()) };
    let mut slot = MAX;
    for index in 1..MAX {
        if !unsafe { (*entry(index)).used } {
            slot = index;
            break;
        }
    }
    if slot == MAX {
        return Err(());
    }
    let space = paging::create().ok_or(())?;
    copy_window(parent.space.window, space.window);
    let mut child_context = *context;
    child_context.rax = 0;
    let pid = unsafe { NEXT_PID };
    unsafe {
        entry(slot).write(Process {
            used: true,
            pid,
            parent: parent.pid,
            space,
            // A copy of a process has the same descriptors open as the one it
            // was copied from.
            fds: parent.fds,
            fs_base: parent.fs_base,
            cwd: parent.cwd,
            context: child_context,
            heap_top: parent.heap_top,
            mmap_top: parent.mmap_top,
            ..EMPTY
        });
        NEXT_PID += 1;
    }
    Ok(pid)
}

/// Waits for a child: `wanted` is its pid, or anything at or below zero for
/// any child. If the child has already ended, its status is written to
/// `status_at` and its pid comes back. If it has not run yet, the kernel gives
/// it the machine and this call does not return here.
pub fn wait(context: &Context, wanted: i64, status_at: u64, options: u64) -> u64 {
    // WNOHANG: ask, do not wait.
    let no_hang = options & 1 != 0;
    let me = current();
    let mut found = None;
    for index in 0..MAX {
        let process = unsafe { *entry(index) };
        if !process.used || process.parent != me {
            continue;
        }
        if wanted > 0 && process.pid as i64 != wanted {
            continue;
        }
        if process.exited || process.stopped {
            found = Some(index);
            break;
        }
        found.get_or_insert(index);
    }
    let Some(index) = found else {
        return NO_CHILD;
    };
    let child = unsafe { *entry(index) };
    if child.stopped {
        if child.stop_reported {
            // Already told: there is no more news about this stop.
            if no_hang {
                return 0;
            }
            unsafe {
                let parent = entry(running());
                (*parent).waiting = true;
                (*parent).waiting_on = 0;
                (*parent).context = *context;
            }
            block(context)
        }
        unsafe {
            let parent = entry(running());
            (*parent).waiting = false;
            (*parent).waiting_on = 0;
            core::ptr::write_volatile(status_at as *mut i32, child.status as i32);
            (*entry(index)).stop_reported = true;
        }
        return child.pid;
    }
    if no_hang {
        return 0;
    }
    if child.exited {
        unsafe {
            let parent = entry(running());
            (*parent).waiting = false;
            core::ptr::write_volatile(status_at as *mut i32, encode(child.status));
            entry(index).write(EMPTY);
            // The child is gone for good now, so its memory goes back to be
            // handed to the next process instead of being lost.
            crate::paging::destroy(child.space);
        }
        return child.pid;
    }
    unsafe {
        let parent = entry(running());
        (*parent).waiting = true;
        (*parent).waiting_on = child.pid;
        (*parent).status_at = status_at;
        (*parent).context = *context;
        CURRENT = index;
        paging::enter(&child.space);
    }
    resume_at(index)
}

/// Hands the machine to the next runnable process, if there is one. Called from
/// the timer, with the registers the program was interrupted at.
pub fn preempt(context: Context) -> Option<(Space, Context)> {
    let me = running();
    unsafe {
        (*entry(me)).context = context;
    }
    let index = next_runnable(me)?;
    if index == me {
        return None;
    }
    unsafe {
        CURRENT = index;
    }
    let process = unsafe { *entry(index) };
    // The next process's thread pointer goes with it.
    crate::usermode::set_fs_base(process.fs_base);
    Some((process.space, process.context))
}

/// The next slot after `from` that could run: in use, not ended, not waiting.
fn next_runnable(from: usize) -> Option<usize> {
    for step in 1..=MAX {
        let index = (from + step) % MAX;
        let process = unsafe { *entry(index) };
        if process.used && !process.exited && !process.waiting && !process.stopped {
            return Some(index);
        }
    }
    None
}

/// Ends the running process. A parent waiting for it gets the machine back
/// with this process's pid as the result of its wait.
pub fn exit(status: i64) -> ! {
    let index = running();
    let me = unsafe { *entry(index) };
    unsafe {
        (*entry(index)).exited = true;
        (*entry(index)).status = status;
    }
    for other in 0..MAX {
        let parent = unsafe { *entry(other) };
        if !parent.used || parent.pid != me.parent || !parent.waiting {
            continue;
        }
        if parent.waiting_on != me.pid {
            continue;
        }
        unsafe {
            let at = paging::physical(&parent.space, parent.status_at);
            core::ptr::write_volatile(at as *mut i32, encode(status));
            let back = entry(other);
            (*back).waiting = false;
            (*back).context.rax = me.pid;
            CURRENT = other;
            paging::enter(&parent.space);
        }
        crate::usermode::resume(&unsafe { (*entry(other)).context })
    }
    // Nobody was waiting for this process, but another one may be runnable:
    // give it the machine rather than stopping the whole system.
    if let Some(index) = next_runnable(index) {
        let next = unsafe { *entry(index) };
        unsafe {
            CURRENT = index;
            paging::enter(&next.space);
        }
        crate::usermode::resume(&next.context)
    }
    loop {
        unsafe {
            core::arch::asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}

/// The status a parent reads, in the shape Linux uses: the exit code in the
/// second byte.
fn encode(status: i64) -> i32 {
    ((status as i32) & 0xff) << 8
}

fn copy_window(from: u64, to: u64) {
    let mut at = 0;
    while at < paging::WINDOW_BYTES {
        let value = unsafe { core::ptr::read_volatile((from + at) as *const u64) };
        unsafe { core::ptr::write_volatile((to + at) as *mut u64, value) };
        at += 8;
    }
}
