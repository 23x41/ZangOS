//! The 80x25 text buffer at 0xB8000, which is what the screen shows.

const BUFFER: *mut u16 = 0xB8000 as *mut u16;
const WIDTH: usize = 80;
const HEIGHT: usize = 25;
const ATTRIBUTE: u16 = 0x0F00;

static mut ROW: usize = 0;
static mut COL: usize = 0;

pub fn clear() {
    unsafe {
        for cell in 0..WIDTH * HEIGHT {
            core::ptr::write_volatile(BUFFER.add(cell), ATTRIBUTE | b' ' as u16);
        }
        ROW = 0;
        COL = 0;
    }
}

pub fn newline() {
    unsafe {
        COL = 0;
        ROW += 1;
        if ROW >= HEIGHT {
            scroll();
        }
    }
}

pub fn write_str(s: &str) {
    for byte in s.bytes() {
        write_byte(byte);
    }
}

pub fn write_byte(byte: u8) {
    if byte == b'\n' {
        newline();
        return;
    }
    unsafe {
        if COL >= WIDTH {
            newline();
        }
        let cell = ROW * WIDTH + COL;
        core::ptr::write_volatile(BUFFER.add(cell), ATTRIBUTE | byte as u16);
        COL += 1;
    }
}

unsafe fn scroll() {
    unsafe {
        for cell in WIDTH..WIDTH * HEIGHT {
            let value = core::ptr::read_volatile(BUFFER.add(cell));
            core::ptr::write_volatile(BUFFER.add(cell - WIDTH), value);
        }
        for cell in WIDTH * (HEIGHT - 1)..WIDTH * HEIGHT {
            core::ptr::write_volatile(BUFFER.add(cell), ATTRIBUTE | b' ' as u16);
        }
        ROW = HEIGHT - 1;
    }
}
