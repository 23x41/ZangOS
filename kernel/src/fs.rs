//! A read-only filesystem on the disk.
//!
//! The layout is deliberately small: one sector holding a superblock (magic
//! `ZFS1`, a file count, then one 24-byte entry per file) and the file data in
//! the sectors after it. The image builder writes it; the kernel reads it.

use crate::disk;

const SUPERBLOCK_LBA: u32 = 101;
const MAGIC: &[u8; 4] = b"ZFS1";
const NAME_SIZE: usize = 16;
const ENTRY_SIZE: usize = 24;
pub const MAX_FILES: usize = 20;
const MAX_CONTENTS: usize = 16384;

#[derive(Clone, Copy)]
pub struct File {
    name: [u8; NAME_SIZE],
    name_len: usize,
    pub lba: u32,
    pub size: u32,
}

impl File {
    const EMPTY: Self = Self {
        name: [0; NAME_SIZE],
        name_len: 0,
        lba: 0,
        size: 0,
    };

    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len]).unwrap_or("?")
    }
}

static mut FILES: [File; MAX_FILES] = [File::EMPTY; MAX_FILES];
static mut COUNT: usize = 0;

/// Reads the superblock and the directory. Returns how many files there are.
pub fn mount() -> Result<usize, &'static str> {
    let superblock = disk::read_sector(SUPERBLOCK_LBA)?;
    if &superblock[0..4] != MAGIC {
        return Err("no filesystem on the disk");
    }
    let count =
        u32::from_le_bytes([superblock[4], superblock[5], superblock[6], superblock[7]]) as usize;
    if count > MAX_FILES {
        return Err("the directory is larger than this kernel can hold");
    }
    unsafe {
        for index in 0..count {
            let base = 8 + index * ENTRY_SIZE;
            let mut file = File::EMPTY;
            file.name
                .copy_from_slice(&superblock[base..base + NAME_SIZE]);
            file.name_len = file
                .name
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(NAME_SIZE);
            file.lba = u32::from_le_bytes([
                superblock[base + 16],
                superblock[base + 17],
                superblock[base + 18],
                superblock[base + 19],
            ]);
            file.size = u32::from_le_bytes([
                superblock[base + 20],
                superblock[base + 21],
                superblock[base + 22],
                superblock[base + 23],
            ]);
            let files = core::ptr::addr_of_mut!(FILES) as *mut File;
            files.add(index).write(file);
        }
        core::ptr::write(core::ptr::addr_of_mut!(COUNT), count);
    }
    Ok(count)
}

/// Finds a file by name.
pub fn find(name: &str) -> Option<usize> {
    for index in 0..unsafe { COUNT } {
        if let Some(file) = get(index) {
            if file.name() == name {
                return Some(index);
            }
        }
    }
    None
}

pub fn get(index: usize) -> Option<&'static File> {
    unsafe {
        if index >= COUNT {
            return None;
        }
        Some(&*core::ptr::addr_of!(FILES[index]))
    }
}

/// Reads a file into a fixed buffer, for the program loader.
pub fn read_all(file: &File) -> Result<&'static [u8], &'static str> {
    static mut IMAGE: [u8; MAX_CONTENTS] = [0; MAX_CONTENTS];
    let size = file.size as usize;
    if size > MAX_CONTENTS {
        return Err("the file is larger than this kernel can hold");
    }
    let sectors = size.div_ceil(disk::SECTOR_SIZE);
    let mut written = 0;
    for index in 0..sectors {
        let sector = disk::read_sector(file.lba + index as u32)?;
        let take = (size - written).min(disk::SECTOR_SIZE);
        unsafe {
            let buffer = core::ptr::addr_of_mut!(IMAGE) as *mut u8;
            core::ptr::copy_nonoverlapping(sector.as_ptr(), buffer.add(written), take);
        }
        written += take;
    }
    let buffer = unsafe { &*core::ptr::addr_of!(IMAGE) };
    Ok(&buffer[..size])
}

/// Reads a file's contents into a fixed buffer.
pub fn contents(file: &File) -> Result<&'static str, &'static str> {
    static mut BUFFER: [u8; MAX_CONTENTS] = [0; MAX_CONTENTS];
    let size = file.size as usize;
    if size > MAX_CONTENTS {
        return Err("the file is larger than this kernel can hold");
    }
    let sectors = size.div_ceil(disk::SECTOR_SIZE);
    let mut written = 0;
    for index in 0..sectors {
        let sector = disk::read_sector(file.lba + index as u32)?;
        let take = (size - written).min(disk::SECTOR_SIZE);
        unsafe {
            let buffer = core::ptr::addr_of_mut!(BUFFER) as *mut u8;
            core::ptr::copy_nonoverlapping(sector.as_ptr(), buffer.add(written), take);
        }
        written += take;
    }
    let buffer = unsafe { &*core::ptr::addr_of!(BUFFER) };
    core::str::from_utf8(&buffer[..size]).map_err(|_| "the file is not text")
}
