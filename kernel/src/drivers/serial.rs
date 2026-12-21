//! COM1, polled. The boot test reads this port; the screen gets the same text.

use crate::arch::port::{inb, outb};

const DATA: u16 = 0x3F8;
const IER: u16 = 0x3F9;
const FCR: u16 = 0x3FA;
const LCR: u16 = 0x3FB;
const MCR: u16 = 0x3FC;
const LSR: u16 = 0x3FD;

pub fn init() {
    unsafe {
        outb(IER, 0x00);
        outb(LCR, 0x80); // divisor latch
        outb(DATA, 0x01); // 115200 baud
        outb(IER, 0x00);
        outb(LCR, 0x03); // 8 bits, no parity, one stop
        outb(FCR, 0xC7); // enable and clear the FIFOs
        outb(MCR, 0x0B); // DTR, RTS, OUT2
    }
}

pub fn write_byte(byte: u8) {
    unsafe {
        while inb(LSR) & 0x20 == 0 {
            core::hint::spin_loop();
        }
        outb(DATA, byte);
    }
}

pub fn write_str(s: &str) {
    for byte in s.bytes() {
        write_byte(byte);
    }
}
