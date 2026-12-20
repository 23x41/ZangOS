//! The PS/2 keyboard, polled through the i8042 controller.

use crate::port::inb;

const STATUS: u16 = 0x64;
const DATA: u16 = 0x60;

/// Returns the next scancode, if the controller has one waiting.
pub fn poll() -> Option<u8> {
    unsafe {
        if inb(STATUS) & 0x01 == 0 {
            return None;
        }
        Some(inb(DATA))
    }
}

/// A readable name for the scancodes this milestone reports.
pub fn name(scancode: u8) -> Name {
    Name(scancode)
}

pub struct Name(u8);

impl core::fmt::Display for Name {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let text = match self.0 {
            0x02 => "1",
            0x03 => "2",
            0x04 => "3",
            0x05 => "4",
            0x06 => "5",
            0x07 => "6",
            0x08 => "7",
            0x09 => "8",
            0x0a => "9",
            0x0b => "0",
            0x0e => "backspace",
            0x0f => "tab",
            0x1c => "enter",
            0x1d => "left ctrl",
            0x2a => "left shift",
            0x36 => "right shift",
            0x38 => "left alt",
            0x39 => "space",
            0x1e => "a",
            0x30 => "b",
            0x2e => "c",
            0x20 => "d",
            0x12 => "e",
            0x21 => "f",
            0x22 => "g",
            0x23 => "h",
            0x17 => "i",
            0x24 => "j",
            0x25 => "k",
            0x26 => "l",
            0x32 => "m",
            0x31 => "n",
            0x18 => "o",
            0x19 => "p",
            0x10 => "q",
            0x13 => "r",
            0x1f => "s",
            0x14 => "t",
            0x16 => "u",
            0x2f => "v",
            0x11 => "w",
            0x2d => "x",
            0x15 => "y",
            0x2c => "z",
            _ => return write!(f, "unknown"),
        };
        f.write_str(text)
    }
}
