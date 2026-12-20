//! The process table.
//!
//! There is one process for now: the program the kernel starts. A table with
//! one entry is still a table, and it is where the exit status lives so that a
//! parent can ask for it once there is more than one process.

pub struct Process {
    pub pid: u64,
    pub running: bool,
    pub status: i64,
}

const EMPTY: Process = Process {
    pid: 0,
    running: false,
    status: 0,
};

static mut TABLE: [Process; 4] = [EMPTY; 4];
static mut CURRENT: usize = 0;

/// Starts the first process. The kernel itself is not a process.
pub fn start() {
    unsafe {
        let table = core::ptr::addr_of_mut!(TABLE) as *mut Process;
        table.write(Process {
            pid: 1,
            running: true,
            status: 0,
        });
        core::ptr::write(core::ptr::addr_of_mut!(CURRENT), 0);
    }
}

pub fn current() -> u64 {
    unsafe { (*core::ptr::addr_of!(TABLE))[0].pid }
}

/// Records how the current process ended.
pub fn exit(status: i64) {
    unsafe {
        let table = core::ptr::addr_of_mut!(TABLE) as *mut Process;
        let entry = &mut *table.add(0);
        entry.running = false;
        entry.status = status;
    }
}
