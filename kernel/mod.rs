//! The core of the system: the processes it runs and the calls they make.
//!
//! Linux's `kernel/` is the same idea. `process` is what a program is, `sched`
//! is how the machine is handed between programs, and `syscall` is the one
//! place a program's request is answered. `sched` is a folder because Linux
//! keeps its scheduler in `kernel/sched/`.

pub mod process;
pub mod sched;
pub mod syscall;
