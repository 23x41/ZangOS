//! ZangOS kernel.
//!
//! What runs today: the BIOS loads the kernel, the second stage enters 64-bit
//! long mode with identity page tables, and this code takes over. It installs
//! an interrupt descriptor table, prints its name to the screen and the serial
//! port, and reads keys from the PS/2 keyboard.

#![no_std]
#![no_main]

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

mod disk;
mod elf;
mod fs;
mod gdt;
mod interrupts;
mod keyboard;
mod pic;
mod port;
mod process;
mod serial;
mod syscall;
mod timer;
mod usermode;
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

    print_line(&format_args!("{} {}", NAME, VERSION));
    print_line(&format_args!("booted from the BIOS into 64-bit long mode"));

    interrupts::init();
    pic::init();
    timer::init();
    print_line(&format_args!(
        "IDT: loaded, 48 vectors (32 exceptions, 16 interrupts)"
    ));
    print_line(&format_args!("timer: 100 Hz, keyboard on interrupt"));
    match disk::model() {
        Some(model) => print_line(&format_args!("DISK: {}", model.as_str().trim())),
        None => print_line(&format_args!("DISK: no ATA drive answered")),
    }
    match disk::read_sector(0) {
        Ok(sector) => print_line(&format_args!(
            "DISK: sector 0 read, signature {:02x}{:02x} at 510, first bytes {:02x} {:02x} {:02x}",
            sector[510], sector[511], sector[0], sector[1], sector[2]
        )),
        Err(reason) => print_line(&format_args!("DISK: sector 0 read failed: {}", reason)),
    }
    match fs::mount() {
        Ok(count) => {
            print_line(&format_args!("FS: {} files on the disk", count));
            for index in 0..count {
                let Some(file) = fs::get(index) else { break };
                match fs::contents(file) {
                    Ok(text) => print_line(&format_args!(
                        "FS: {} {} bytes: {}",
                        file.name(),
                        file.size,
                        text.trim_end()
                    )),
                    Err("the file is not text") => print_line(&format_args!(
                        "FS: {} {} bytes, a program",
                        file.name(),
                        file.size
                    )),
                    Err(reason) => print_line(&format_args!(
                        "FS: {} is unreadable: {}",
                        file.name(),
                        reason
                    )),
                }
            }
        }
        Err(reason) => print_line(&format_args!("FS: {}", reason)),
    }
    extern "C" {
        static __stack_top: u8;
    }
    let stack_top = core::ptr::addr_of!(__stack_top) as u64;
    gdt::init(stack_top);
    usermode::init_syscall();
    process::start();
    print_line(&format_args!("GDT: own table loaded, TSS in place"));
    serial::write_str("ZANGOS-READY\n");

    unsafe { asm!("sti", options(nomem, nostack)) };

    let mut reported = 0;
    loop {
        unsafe { asm!("hlt", options(nomem, nostack)) };

        while let Some(scancode) = keyboard::pop() {
            if scancode & 0x80 != 0 {
                // Key release, nothing to report.
                continue;
            }
            let name = keyboard::name(scancode);
            print_line(&format_args!("KEY: {} (scancode 0x{:02x})", name, scancode));
            if name.is(b'f') {
                // Deliberate fault, so the fault path is proven, not assumed.
                unsafe { asm!("int3", options(nomem, nostack)) };
            }
            if name.is(b'c') {
                match fs::find("chain")
                    .ok_or("no program called chain on the disk")
                    .and_then(elf::load)
                {
                    Ok(entry) => {
                        print_line(&format_args!(
                            "ELF: loaded /chain, entry 0x{:x}, entering ring 3",
                            entry
                        ));
                        usermode::enter_at(entry);
                    }
                    Err(reason) => print_line(&format_args!("ELF: {}", reason)),
                }
            }
            if name.is(b'p') {
                match fs::find("probe")
                    .ok_or("no program called probe on the disk")
                    .and_then(elf::load)
                {
                    Ok(entry) => {
                        print_line(&format_args!(
                            "ELF: loaded /probe, entry 0x{:x}, entering ring 3",
                            entry
                        ));
                        usermode::enter_at(entry);
                    }
                    Err(reason) => print_line(&format_args!("ELF: {}", reason)),
                }
            }
            if name.is(b'e') {
                match fs::find("hello")
                    .ok_or("no program called hello on the disk")
                    .and_then(elf::load)
                {
                    Ok(entry) => {
                        print_line(&format_args!(
                            "ELF: loaded /hello, entry 0x{:x}, entering ring 3",
                            entry
                        ));
                        usermode::enter_at(entry);
                    }
                    Err(reason) => print_line(&format_args!("ELF: {}", reason)),
                }
            }
            if name.is(b'u') {
                print_line(&format_args!("USER: entering ring 3"));
                usermode::enter();
            }
        }

        let ticks = timer::ticks();
        if ticks / 100 > reported {
            reported = ticks / 100;
            print_line(&format_args!("TICKS: {}", reported * 100));
        }
    }
}

/// One line to the screen and to the serial port at the same time, so what a
/// person sees and what the boot test reads are the same text.
pub fn print_line(args: &core::fmt::Arguments<'_>) {
    let mut out = LineWriter;
    let _ = core::fmt::write(&mut out, *args);
    vga::newline();
    serial::write_str("\n");
}

struct LineWriter;

impl core::fmt::Write for LineWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        vga::write_str(s);
        serial::write_str(s);
        Ok(())
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut out = LineWriter;
    let _ = core::fmt::write(&mut out, format_args!("PANIC: {}", info.message()));
    vga::newline();
    serial::write_str("\n");
    loop {
        core::hint::spin_loop();
    }
}
