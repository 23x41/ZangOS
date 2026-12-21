//! ZangOS kernel: what the kernel is made of.
//!
//! The folders at the top of the repository are the kernel's parts, laid out
//! the way Linux lays out its own tree (Linux 7.3.10), so a reader who knows
//! that tree knows where to look here. The entry point the boot code calls is
//! in `init/`.

#![no_std]
#![no_main]

mod arch;
mod drivers;
mod fs;
mod include;
mod init;
mod kernel;
// `lib` is the name Linux gives its helpers; Rust reserves `lib.rs` for the
// library root, so the module is pointed at its folder by hand.
#[path = "lib/mod.rs"]
mod lib;
mod mm;
