//! How a program enters the kernel and how it is given the machine back:
//! the system-call entry point, entering user mode and resuming a saved
//! register frame. Mirrors Linux arch/x86/entry/.

pub mod usermode;
