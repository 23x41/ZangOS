//! The ELF loader.
//!
//! Which kind of ELF file this kernel can run - how wide its pointers are and
//! which class the header has to say - is a property of the machine, so the
//! loader asks the arch layer rather than assuming one.
//!
//! The kernel reads the file off the disk, copies each loadable segment to the
//! address the program was linked at, and returns the entry point. The segments
//! are identity-mapped, so writing to the address is writing to that memory.

use crate::fs;

const PT_LOAD: u32 = 1;
const ET_EXEC: u16 = 2;

/// Loads a program into a process's window and returns its entry point.
pub struct Loaded {
    pub entry: u64,
    pub phdr: u64,
    pub phentsize: u64,
    pub phnum: u64,
}

pub fn load(index: usize, space: &crate::arch::paging::Space) -> Result<Loaded, &'static str> {
    let file = fs::get(index).ok_or("no such file")?;
    let image = fs::read_all(file)?;
    if image.len() < 64 || &image[0..4] != b"\x7fELF" {
        return Err("not an ELF file");
    }
    if image[4] != crate::arch::ELF_CLASS {
        return Err("this kernel cannot run that kind of ELF file");
    }
    if word(image, 16) as u16 != ET_EXEC {
        return Err("not a static executable");
    }
    let entry = double(image, 24);
    let table = double(image, 32) as usize;
    let mut phdr = crate::arch::paging::WINDOW + table as u64;
    let entry_size = half(image, 54) as usize;
    // A program header is seven words on this machine, and a file that says
    // anything smaller is not one this loader can walk.
    if entry_size < crate::arch::POINTER_BYTES * 7 {
        return Err("the program header table is too small for this machine");
    }
    let count = half(image, 56) as usize;

    for index in 0..count {
        let base = table + index * entry_size;
        if base + 56 > image.len() {
            return Err("the program header table runs past the file");
        }
        if word(image, base) != PT_LOAD {
            continue;
        }
        let offset = double(image, base + 8) as usize;
        let address = double(image, base + 16);
        let file_size = double(image, base + 32) as usize;
        let memory_size = double(image, base + 40) as usize;
        if offset + file_size > image.len() || memory_size < file_size {
            return Err("a segment runs past the file");
        }
        if address < crate::arch::paging::WINDOW {
            // The first segment is the ELF headers, which the program does not
            // need once it is running.
            continue;
        }
        if offset <= table && table < offset + file_size {
            // The program headers live in this segment, and this is where the
            // program will find them.
            phdr = address + (table - offset) as u64;
        }
        let physical = crate::arch::paging::physical(space, address);
        unsafe {
            let target = physical as *mut u8;
            core::ptr::copy_nonoverlapping(
                image[offset..offset + file_size].as_ptr(),
                target,
                file_size,
            );
            for index in file_size..memory_size {
                core::ptr::write_volatile(target.add(index), 0);
            }
        }
    }
    Ok(Loaded {
        entry,
        phdr,
        phentsize: entry_size as u64,
        phnum: count as u64,
    })
}

fn half(image: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([image[at], image[at + 1]])
}

fn word(image: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([image[at], image[at + 1], image[at + 2], image[at + 3]])
}

fn double(image: &[u8], at: usize) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&image[at..at + 8]);
    u64::from_le_bytes(bytes)
}
