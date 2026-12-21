//! The x86_64 half of the kernel: the machine instructions, the tables the
//! processor is told to use, and the devices the board has.

pub mod abi;
pub mod context;
use core::arch::global_asm;

// The first thing the machine runs: the boot sector, the second stage and the
// jump into Rust.
global_asm!(include_str!("boot.s"), options(att_syntax));

pub mod gdt;
pub mod interrupts;
pub mod keyboard;
pub mod paging;
pub mod pic;
pub mod port;
pub mod stack;
pub mod timer;
pub mod usermode;
