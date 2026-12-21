//! Everything that is particular to one instruction set.
//!
//! The rest of the kernel talks to the machine through this module: no other
//! file contains assembly or writes to a hardware port. What a new
//! architecture has to provide is written down in docs/arch-porting.md.

#[cfg(target_arch = "x86_64")]
pub mod x86_64;

pub use context::Context;
#[cfg(target_arch = "x86_64")]
pub use x86_64::{
    abi, context, gdt, interrupts, keyboard, paging, pic, port, stack, timer, usermode,
};
