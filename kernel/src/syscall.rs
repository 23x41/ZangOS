//! The system calls a program can make, with the Linux numbers and the Linux
//! return convention: the result in rax, and a negative value for an error.

use crate::disk;
use crate::fs;

pub const SYS_READ: u64 = 0;
pub const SYS_WRITE: u64 = 1;
pub const SYS_OPEN: u64 = 2;
pub const SYS_CLOSE: u64 = 3;
pub const SYS_BRK: u64 = 12;
pub const SYS_GETPID: u64 = 39;
pub const SYS_EXIT: u64 = 60;

const ENOENT: i64 = -2;
const EBADF: i64 = -9;
const ENOMEM: i64 = -12;
const EINVAL: i64 = -22;

const MAX_FDS: usize = 8;

#[derive(Clone, Copy)]
struct OpenFile {
    file: usize,
    offset: usize,
    open: bool,
}

const CLOSED: OpenFile = OpenFile {
    file: 0,
    offset: 0,
    open: false,
};

static mut FDS: [OpenFile; MAX_FDS] = [CLOSED; MAX_FDS];

/// The program's heap: a bump allocator over one 2 MiB page.
const HEAP_START: u64 = 0x60_0000;
const HEAP_END: u64 = 0x80_0000;
static mut HEAP_TOP: u64 = HEAP_START;

/// Handles one call. `first`, `second` and `third` are rdi, rsi and rdx.
pub fn dispatch(number: u64, first: u64, second: u64, third: u64) -> u64 {
    match number {
        SYS_WRITE => write(first, second as *const u8, third as usize) as u64,
        SYS_READ => read(first, second as *mut u8, third as usize) as u64,
        SYS_OPEN => open(first as *const u8, third as usize) as u64,
        SYS_CLOSE => close(first) as u64,
        SYS_BRK => brk(first),
        SYS_GETPID => 1,
        SYS_EXIT => {
            crate::print_line(&format_args!("SYSCALL: exit({}) from ring 3", first));
            loop {
                unsafe {
                    core::arch::asm!("cli", "hlt", options(nomem, nostack));
                }
            }
        }
        _ => {
            crate::print_line(&format_args!("SYSCALL: unknown number {}", number));
            (-38i64) as u64 // ENOSYS
        }
    }
}

fn write(fd: u64, buffer: *const u8, count: usize) -> i64 {
    if fd != 1 && fd != 2 {
        return EBADF;
    }
    for index in 0..count {
        let byte = unsafe { core::ptr::read_volatile(buffer.add(index)) };
        crate::serial::write_byte(byte);
        crate::vga::write_byte(byte);
    }
    count as i64
}

fn open(path: *const u8, length: usize) -> i64 {
    let name = unsafe { core::slice::from_raw_parts(path, length.min(64)) };
    let name = core::str::from_utf8(name).unwrap_or("");
    let name = name.strip_prefix('/').unwrap_or(name);
    let Some(index) = fs::find(name) else {
        return ENOENT;
    };
    for slot in 0..MAX_FDS {
        unsafe {
            let table = core::ptr::addr_of_mut!(FDS) as *mut OpenFile;
            let entry = table.add(slot);
            if !(*entry).open {
                entry.write(OpenFile {
                    file: index,
                    offset: 0,
                    open: true,
                });
                return slot as i64;
            }
        }
    }
    EBADF
}

fn read(fd: u64, buffer: *mut u8, count: usize) -> i64 {
    let slot = fd as usize;
    if slot >= MAX_FDS {
        return EBADF;
    }
    unsafe {
        let table = core::ptr::addr_of_mut!(FDS) as *mut OpenFile;
        let entry = &mut *table.add(slot);
        if !entry.open {
            return EBADF;
        }
        let Some(file) = fs::get(entry.file) else {
            return EBADF;
        };
        let size = file.size as usize;
        if entry.offset >= size {
            return 0;
        }
        let take = count.min(size - entry.offset);
        let mut copied = 0;
        while copied < take {
            let position = entry.offset + copied;
            let sector = position / disk::SECTOR_SIZE;
            let within = position % disk::SECTOR_SIZE;
            let Ok(data) = disk::read_sector(file.lba + sector as u32) else {
                return EINVAL;
            };
            let chunk = take.min(disk::SECTOR_SIZE - within);
            core::ptr::copy_nonoverlapping(data[within..].as_ptr(), buffer.add(copied), chunk);
            copied += chunk;
        }
        entry.offset += take;
        take as i64
    }
}

fn close(fd: u64) -> i64 {
    let slot = fd as usize;
    if slot >= MAX_FDS {
        return EBADF;
    }
    unsafe {
        let table = core::ptr::addr_of_mut!(FDS) as *mut OpenFile;
        let entry = &mut *table.add(slot);
        if !entry.open {
            return EBADF;
        }
        entry.open = false;
        0
    }
}

fn brk(address: u64) -> u64 {
    unsafe {
        if address != 0 {
            if !(HEAP_START..=HEAP_END).contains(&address) {
                return ENOMEM as u64;
            }
            HEAP_TOP = address;
        }
        HEAP_TOP
    }
}
