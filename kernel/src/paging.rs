//! Per-process address spaces.
//!
//! The kernel keeps its own identity mapping: the first 64 MiB of physical
//! memory is mapped straight through, so the kernel can touch page tables and
//! a program's memory by address. A process gets a window of its own, mapped at
//! the address its program was linked at, which is why two programs can both
//! think they live at 4 MiB.

pub const WINDOW: u64 = 0x40_0000; // where a program is linked
const WINDOW_SIZE: u64 = 0x60_0000; // 6 MiB of memory behind that address:
                                    // program, heap and mmap
const PAGE: u64 = 4096;

// Frames start above the kernel and are allocated 6 MiB at a time, so a
// process window never lands inside the 4-10 MiB range the program occupies:
// the kernel can still reach a window's memory by its physical address, which
// is what the loader copies through.
const FRAME_START: u64 = 0x0080_0000; // 8 MiB: the kernel ends well below this
const FRAME_END: u64 = 0x0400_0000; // 64 MiB

const PRESENT: u64 = 0x1;
const WRITABLE: u64 = 0x2;
const USER: u64 = 0x4;
const LARGE: u64 = 0x80;

static mut NEXT_FRAME: u64 = FRAME_START;

pub struct Space {
    pub pml4: u64,
    pub window: u64,
}

/// The space the machine is running in, so a system call can load into it.
static mut CURRENT: Space = Space { pml4: 0, window: 0 };

pub fn current() -> &'static Space {
    unsafe { &*core::ptr::addr_of!(CURRENT) }
}

/// Builds an address space: the kernel mapped straight through, and one window
/// of real memory for the program.
pub fn create() -> Option<Space> {
    let pml4 = frames(1)?;
    let pdpt = frames(1)?;
    let pd = frames(1)?;
    let window = frames(WINDOW_SIZE / PAGE)?;
    unsafe {
        // The user bit has to be set at every level of the walk, not only on
        // the page the program touches.
        write(pml4, pdpt | PRESENT | WRITABLE | USER);
        write(pdpt, pd | PRESENT | WRITABLE | USER);
        for index in 0..32 {
            write(
                pd + index * 8,
                (index * 0x20_0000) | PRESENT | WRITABLE | LARGE,
            );
        }
        // The window replaces the identity-mapped pages that cover the
        // program, its heap and its mmap region.
        let first = WINDOW / 0x20_0000;
        for slot in first..first + WINDOW_SIZE / 0x20_0000 {
            write(
                pd + slot * 8,
                (window + (slot - first) * 0x20_0000) | PRESENT | WRITABLE | USER | LARGE,
            );
        }
    }
    Some(Space { pml4, window })
}

/// Switches the machine to an address space.
pub fn enter(space: &Space) {
    unsafe {
        core::ptr::write(
            core::ptr::addr_of_mut!(CURRENT),
            Space {
                pml4: space.pml4,
                window: space.window,
            },
        );
        core::arch::asm!("mov cr3, {0}", in(reg) space.pml4, options(nostack, preserves_flags));
    }
}

/// The physical address behind a program address, for the loader.
pub fn physical(space: &Space, address: u64) -> u64 {
    space.window + (address - WINDOW)
}

/// Hands out zeroed frames, one 2 MiB window at a time.
fn frames(count: u64) -> Option<u64> {
    let size = count * PAGE;
    unsafe {
        let mut start = NEXT_FRAME;
        if size >= WINDOW_SIZE {
            start = start.div_ceil(WINDOW_SIZE) * WINDOW_SIZE;
        }
        let end = start + size;
        if end > FRAME_END {
            return None;
        }
        NEXT_FRAME = end;
        let mut at = start;
        while at < end {
            core::ptr::write_volatile(at as *mut u64, 0);
            at += 8;
        }
        Some(start)
    }
}

unsafe fn write(at: u64, value: u64) {
    unsafe {
        core::ptr::write_volatile(at as *mut u64, value);
    }
}
