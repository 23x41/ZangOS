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

/// The size of the screen: columns, then rows.
pub fn size() -> (usize, usize) {
    (WIDTH, HEIGHT)
}

/// Where the next character will go. A cursor left past the last column by the
/// character that filled it is still on that column, which is where a terminal
/// reports it.
pub fn position() -> (usize, usize) {
    unsafe { (ROW, COL.min(WIDTH - 1)) }
}

/// Puts the cursor where a program asked for, inside the screen.
pub fn set_position(row: usize, col: usize) {
    unsafe {
        ROW = row.min(HEIGHT - 1);
        COL = col.min(WIDTH - 1);
    }
}

/// Blanks `count` cells from a place on the screen, running on into the next
/// line and stopping at the bottom.
pub fn erase(row: usize, col: usize, count: usize) {
    let start = (row * WIDTH + col).min(WIDTH * HEIGHT);
    let end = (start + count).min(WIDTH * HEIGHT);
    for cell in start..end {
        unsafe {
            core::ptr::write_volatile(BUFFER.add(cell), ATTRIBUTE | b' ' as u16);
        }
    }
}

/// Moves down one line with the column kept, which is what a line feed does on
/// a terminal; the carriage return is a byte of its own.
pub fn line_feed() {
    unsafe {
        ROW += 1;
        if ROW >= HEIGHT {
            scroll();
        }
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
