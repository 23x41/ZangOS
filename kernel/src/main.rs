//! ZangOS kernel.
//!
//! Milestone M1: the machine boots from the BIOS, the second stage enters
//! 64-bit long mode with identity page tables, and this code runs on the bare
//! hardware. It writes its name to the screen and to the serial port, then
//! reads a key from the PS/2 keyboard and reports it.

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

mod keyboard;
mod port;
mod serial;
mod vga;

global_asm!(include_str!("boot.s"), options(att_syntax));

#[repr(C, align(4096))]
pub struct PageTable(pub [u64; 512]);

#[no_mangle]
pub static mut PML4: PageTable = PageTable([0; 512]);
#[no_mangle]
pub static mut PDPT: PageTable = PageTable([0; 512]);
#[no_mangle]
pub static mut PD: PageTable = PageTable([0; 512]);

const NAME: &str = "ZangOS";
const VERSION: &str = "0.1";

/// Called from the assembly entry point in 64-bit long mode, with the stack
/// set and .bss cleared.
#[no_mangle]
pub extern "C" fn kmain() -> ! {
    serial::init();
    vga::clear();

    let mut line = LineWriter;
    line.line(&format_args!("{} {}", NAME, VERSION));
    line.line(&format_args!("booted from the BIOS into 64-bit long mode"));
    line.line(&format_args!("waiting for a key on the PS/2 keyboard"));
    serial::write_str("ZANGOS-READY\n");

    loop {
        let Some(scancode) = keyboard::poll() else {
            core::hint::spin_loop();
            continue;
        };
        if scancode & 0x80 != 0 {
            // Key release, nothing to report.
            continue;
        }
        let name = keyboard::name(scancode);
        let mut out = LineWriter;
        out.line(&format_args!("KEY: {} (scancode 0x{:02x})", name, scancode));
    }
}

/// Writes a line to the screen and to the serial port at the same time, so
/// what a person sees and what the boot test reads are the same text.
struct LineWriter;

impl LineWriter {
    fn line(&mut self, args: &core::fmt::Arguments<'_>) {
        let _ = core::fmt::write(self, *args);
        vga::newline();
        serial::write_str("\n");
    }
}

impl core::fmt::Write for LineWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        vga::write_str(s);
        serial::write_str(s);
        Ok(())
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial::write_str("PANIC: ");
    let _ = core::fmt::Write::write_fmt(&mut RawSerial, format_args!("{}", info.message()));
    serial::write_str("\n");
    loop {
        core::hint::spin_loop();
    }
}

struct RawSerial;

impl core::fmt::Write for RawSerial {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        serial::write_str(s);
        Ok(())
    }
}
