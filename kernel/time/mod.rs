//! Time: how long a process waits and what the clock says.
//!
//! Linux keeps this in `kernel/time/`: `hrtimer.c` is where a sleep lives, and
//! `timekeeping.c` is the clock itself. This kernel has `nanosleep` and
//! `timekeeping` for the same two jobs.

pub mod nanosleep;
pub mod timekeeping;
