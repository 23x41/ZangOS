//! Ring 3.
//!
//! The first user program is a handful of machine-code instructions placed in
//! a page marked user-accessible. It calls the kernel through `int 0x80` with
//! the Linux system-call numbers, so the path a real Linux binary will take is
//! already the path this one takes.

use core::arch::asm;

/// 4 MiB: the page-directory entry that covers 4 MiB..6 MiB is marked user.
const PROGRAM: u64 = 0x40_0000;
const STACK_TOP: u64 = 0x5F_F000;
const MESSAGE: &[u8] = b"hello from ring 3\n";

pub const SYS_WRITE: u64 = 1;
pub const SYS_EXIT: u64 = 60;

/// Marks the user region, places the built-in program there, and jumps to it.
pub fn enter() -> ! {
    mark_user_pages();
    unsafe {
        let code = program();
        let target = PROGRAM as *mut u8;
        for (index, byte) in code.iter().enumerate() {
            core::ptr::write_volatile(target.add(index), *byte);
        }
        for (index, byte) in MESSAGE.iter().enumerate() {
            core::ptr::write_volatile(target.add(code.len() + index), *byte);
        }
        let stack = STACK_TOP as *mut u8;
        for index in 0..16 {
            core::ptr::write_volatile(stack.add(index), 0);
        }
    }
    enter_at(PROGRAM)
}

/// Marks the user region and jumps to `entry` in ring 3. Nothing is placed for
/// the program: it is already in memory, put there by the ELF loader.
pub fn enter_at(entry: u64) -> ! {
    mark_user_pages();
    unsafe {
        asm!(
            "push {ss}",
            "push {rsp}",
            "push {rflags}",
            "push {cs}",
            "push {rip}",
            "iretq",
            ss = in(reg) (crate::gdt::USER_DATA | 3) as u64,
            rsp = in(reg) STACK_TOP,
            rflags = in(reg) 0x202u64,
            cs = in(reg) (crate::gdt::USER_CODE | 3) as u64,
            rip = in(reg) entry,
            options(noreturn)
        );
    }
}

/// The user bit has to be set at every level of the page walk, and only on the
/// entries that cover the user region: PML4[0], PDPT[0], and the two 2 MiB
/// pages that hold 2 MiB..6 MiB.
fn mark_user_pages() {
    unsafe {
        let pml4 = core::ptr::addr_of_mut!(crate::PML4) as *mut u64;
        let pdpt = core::ptr::addr_of_mut!(crate::PDPT) as *mut u64;
        let pd = core::ptr::addr_of_mut!(crate::PD) as *mut u64;
        core::ptr::write_volatile(pml4, core::ptr::read_volatile(pml4) | 0x04);
        core::ptr::write_volatile(pdpt, core::ptr::read_volatile(pdpt) | 0x04);
        for index in 1..3 {
            let value = core::ptr::read_volatile(pd.add(index));
            core::ptr::write_volatile(pd.add(index), value | 0x04);
        }
        asm!("mov {tmp}, cr3", "mov cr3, {tmp}", tmp = out(reg) _);
    }
}

/// The program: write(1, message, len), then exit(0). The message follows the
/// code, so it is written straight after it.
fn program() -> [u8; 64] {
    let mut code = [0x90u8; 64]; // nop, so unused bytes are harmless
    let message_at = PROGRAM + code.len() as u64;
    let mut at = 0;

    // mov eax, 1 (write)
    code[at] = 0xB8;
    code[at + 1..at + 5].copy_from_slice(&(SYS_WRITE as u32).to_le_bytes());
    at += 5;
    // mov edi, 1 (stdout)
    code[at] = 0xBF;
    code[at + 1..at + 5].copy_from_slice(&1u32.to_le_bytes());
    at += 5;
    // movabs rsi, message
    code[at] = 0x48;
    code[at + 1] = 0xBE;
    code[at + 2..at + 10].copy_from_slice(&message_at.to_le_bytes());
    at += 10;
    // mov edx, length
    code[at] = 0xBA;
    code[at + 1..at + 5].copy_from_slice(&(MESSAGE.len() as u32).to_le_bytes());
    at += 5;
    // int 0x80
    code[at] = 0xCD;
    code[at + 1] = 0x80;
    at += 2;
    // mov eax, 60 (exit)
    code[at] = 0xB8;
    code[at + 1..at + 5].copy_from_slice(&(SYS_EXIT as u32).to_le_bytes());
    at += 5;
    // xor edi, edi (status 0)
    code[at] = 0x31;
    code[at + 1] = 0xFF;
    at += 2;
    // int 0x80
    code[at] = 0xCD;
    code[at + 1] = 0x80;
    at += 2;
    // hlt, in case exit ever returns
    code[at] = 0xF4;

    code
}
