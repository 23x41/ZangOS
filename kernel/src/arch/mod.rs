//! Everything that is particular to one instruction set.
//!
//! The rest of the kernel talks to the machine through this module: no other
//! file contains assembly or writes to a hardware port. What a new
//! architecture has to provide is written down in docs/arch-porting.md.

#[cfg(target_arch = "x86_64")]
pub mod x86_64;

/// The class of ELF file this machine runs, and how many bytes a pointer takes
/// in it: the loader refuses anything else instead of guessing.
#[cfg(target_arch = "x86_64")]
pub const ELF_CLASS: u8 = 2;
#[cfg(target_arch = "x86_64")]
pub const POINTER_BYTES: usize = 8;

pub use context::Context;
#[cfg(target_arch = "x86_64")]
pub use x86_64::{
    abi, context, gdt, interrupts, keyboard, paging, pic, port, stack, timer, usermode,
};
