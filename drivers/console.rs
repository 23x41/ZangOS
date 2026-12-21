//! The console as a program sees it.
//!
//! A program that reads from file descriptor 0 is reading the keyboard, not a
//! file on the disk. The keyboard interrupt only queues scancodes, so this is
//! where they become characters: the shift state, the letters and digits, the
//! backspace and the enter key. In the mode a terminal normally starts in, a
//! line is delivered when enter is pressed and the characters are echoed back;
//! in the raw mode a line editor puts the terminal into, each character is
//! delivered as it arrives and nothing is echoed.

const LINE_MAX: usize = 256;

const ENTER: u8 = 0x1c;
const SIGNAL_INTERRUPT: u64 = 2;
const SIGNAL_STOP: u64 = 20;
const Z: u8 = 0x2c;
const BACKSPACE: u8 = 0x0e;
const LEFT_SHIFT: u8 = 0x2a;
const RIGHT_SHIFT: u8 = 0x36;
const LEFT_CTRL: u8 = 0x1d;
const C: u8 = 0x2e;

struct Console {
    bytes: [u8; LINE_MAX],
    length: usize,
    taken: usize,
    complete: bool,
    canonical: bool,
    echo: bool,
    shift: bool,
    control: bool,
    interrupt: bool,
    stop: bool,
    escape: u8,
}

static mut CONSOLE: Console = Console {
    bytes: [0; LINE_MAX],
    length: 0,
    taken: 0,
    complete: false,
    canonical: true,
    echo: true,
    shift: false,
    control: false,
    interrupt: false,
    stop: false,
    escape: 0,
};

/// Whether the program wants a line at a time and its characters echoed, as
/// the flags of a terminal's settings say.
pub fn set_mode(canonical: bool, echo: bool) {
    unsafe {
        let console = &mut *core::ptr::addr_of_mut!(CONSOLE);
        console.canonical = canonical;
        console.echo = echo;
    }
}

/// Reads one line, or whatever has arrived in raw mode. It does not return
/// until there is something to return: the program waits on the keyboard.
pub fn read(context: &mut crate::arch::Context, buffer: *mut u8, count: usize) -> i64 {
    loop {
        stop_now(context);
        interrupt_now(context);
        let console = unsafe { &mut *core::ptr::addr_of_mut!(CONSOLE) };
        if console.complete {
            let available = console.length - console.taken;
            let take = count.min(available);
            for index in 0..take {
                unsafe {
                    core::ptr::write_volatile(
                        buffer.add(index),
                        console.bytes[console.taken + index],
                    );
                }
            }
            if take == 0 {
                crate::lib::print_line(&format_args!(
                    "CONSOLE: nothing to give (asked {}, had {})",
                    count, available
                ));
            }
            console.taken += take;
            if console.taken == console.length {
                console.length = 0;
                console.taken = 0;
                console.complete = false;
            }
            return take as i64;
        }
        crate::lib::print_line(&format_args!(
            "CONSOLE: waiting for a key (asked {})",
            count
        ));
        // Nothing yet. The keyboard interrupt is the only thing that can change
        // that, and a halted processor with interrupts off would never see it.
        crate::arch::interrupts::wait_for_interrupt();
    }
}

/// Watches what a program writes, for the one sequence the terminal has to
/// answer: a program asks where the cursor is with `ESC [ 6 n`, and a terminal
/// answers by putting a report back into the input, as if it had been typed.
/// A line editor will not hand a line over until that answer arrives.
pub fn output(byte: u8) {
    let console = unsafe { &mut *core::ptr::addr_of_mut!(CONSOLE) };
    console.escape = match (console.escape, byte) {
        (0, 0x1b) => 1,
        (1, b'[') => 2,
        (2, b'6') => 3,
        (3, b'n') => {
            // The report is the answer to the question the program just asked,
            // so the program has to read it before anything else. It goes in
            // front of what was typed and not read yet; those characters stay,
            // because a key typed while the previous command was still running
            // is the program's next input, not something to throw away. Only a
            // full line buffer loses anything, and then the oldest bytes go.
            const REPORT: &[u8] = b"\x1b[1;1R";
            let unread = console.length - console.taken;
            let keep = unread.min(LINE_MAX - REPORT.len());
            console
                .bytes
                .copy_within(console.length - keep..console.length, REPORT.len());
            console.bytes[..REPORT.len()].copy_from_slice(REPORT);
            console.length = keep + REPORT.len();
            console.taken = 0;
            if !console.canonical {
                console.complete = true;
            }
            0
        }
        _ => 0,
    };
}

/// Ends the program in front of the terminal if an interrupt was typed, the way
/// the default action of a signal does: the program never sees the character,
/// and the shell that started it gets its exit status.
/// Stops the program in front of the terminal if Ctrl-Z was typed, unless it
/// asked to be called instead.
pub fn stop_now(context: &mut crate::arch::Context) {
    poll();
    let console = unsafe { &mut *core::ptr::addr_of_mut!(CONSOLE) };
    if !console.stop {
        return;
    }
    console.stop = false;
    if let Some((handler, restorer)) = crate::kernel::process::handler(SIGNAL_STOP) {
        crate::lib::print_line(&format_args!(
            "SIGNAL: stop, calling the handler in process {}",
            crate::kernel::process::current()
        ));
        crate::kernel::process::set_interrupted(*context);
        let at = context.rsp - 8;
        unsafe { core::ptr::write_volatile(at as *mut u64, restorer) };
        context.rsp = at;
        context.rip = handler;
        context.rdi = SIGNAL_STOP;
        context.rax = 0;
        unsafe { crate::arch::usermode::resume_user(context) }
    }
    crate::lib::print_line(&format_args!(
        "SIGNAL: stop, process {} stops",
        crate::kernel::process::current()
    ));
    // A stopped process is reported to its parent the way an exit is, with the
    // status a stopped process has: the signal in the high byte and 0x7f below.
    crate::kernel::process::stop(context, ((SIGNAL_STOP as i64) << 8) | 0x7f)
}

pub fn interrupt_now(context: &mut crate::arch::Context) {
    poll();
    let console = unsafe { &mut *core::ptr::addr_of_mut!(CONSOLE) };
    if !console.interrupt {
        return;
    }
    console.interrupt = false;
    // A program that asked to be called gets called: the handler runs on the
    // program's own stack, and the code the kernel puts under its return
    // address brings the program back to where it was interrupted.
    if let Some((handler, restorer)) = crate::kernel::process::handler(SIGNAL_INTERRUPT) {
        crate::lib::print_line(&format_args!(
            "SIGNAL: interrupt, calling the handler in process {}",
            crate::kernel::process::current()
        ));
        crate::kernel::process::set_interrupted(*context);
        let at = context.rsp - 8;
        unsafe { core::ptr::write_volatile(at as *mut u64, restorer) };
        context.rsp = at;
        context.rip = handler;
        context.rdi = SIGNAL_INTERRUPT;
        context.rax = 0;
        unsafe { crate::arch::usermode::resume_user(context) }
    }
    crate::lib::print_line(&format_args!(
        "SIGNAL: interrupt, process {} ends",
        crate::kernel::process::current()
    ));
    crate::kernel::process::exit(130)
}

/// Whether a program can read something right now without waiting.
pub fn available() -> bool {
    poll();
    let console = unsafe { &*core::ptr::addr_of!(CONSOLE) };
    console.complete && console.length > console.taken
}

/// Turns the scancodes the keyboard queued into characters.
pub fn poll() {
    while let Some(scancode) = crate::arch::keyboard::pop() {
        let console = unsafe { &mut *core::ptr::addr_of_mut!(CONSOLE) };
        match scancode {
            LEFT_SHIFT | RIGHT_SHIFT => console.shift = true,
            0xaa | 0xb6 => console.shift = false,
            LEFT_CTRL => console.control = true,
            0x9d => console.control = false,
            _ if scancode & 0x80 != 0 => {}
            // Ctrl-Z stops the job in front of the terminal, and Ctrl-C is the
            // interrupt: neither character is handed to the program.
            Z if console.control => {
                console.stop = true;
                if console.echo {
                    write(b"^Z\n");
                }
            }
            // Ctrl-C is the interrupt: the terminal never hands the character
            // to the program, it signals the job in front of it.
            C if console.control => {
                console.interrupt = true;
                if console.echo {
                    write(b"^C\n");
                }
            }
            BACKSPACE => {
                if console.canonical {
                    if console.length > console.taken {
                        console.length -= 1;
                        if console.echo {
                            write(b"\x08 \x08");
                        }
                    }
                } else {
                    push(0x7f);
                }
            }
            ENTER => {
                if console.canonical {
                    push(b'\n');
                    console.complete = true;
                    if console.echo {
                        write(b"\n");
                    }
                } else {
                    push(b'\n');
                }
            }
            _ => {
                if let Some(byte) = character(scancode, console.shift) {
                    push(byte);
                    if console.echo && console.canonical {
                        write(&[byte]);
                    }
                }
            }
        }
    }
}

/// Adds a byte to what the program will read.
fn push(byte: u8) {
    let console = unsafe { &mut *core::ptr::addr_of_mut!(CONSOLE) };
    if console.length < LINE_MAX {
        console.bytes[console.length] = byte;
        console.length += 1;
        if !console.canonical {
            console.complete = true;
        }
    }
}

fn write(bytes: &[u8]) {
    for byte in bytes {
        crate::drivers::serial::write_byte(*byte);
        crate::drivers::vga::write_byte(*byte);
    }
}

/// The character a key stands for, with the shift key held or not.
fn character(scancode: u8, shift: bool) -> Option<u8> {
    let plain = match scancode {
        0x02 => b'1',
        0x03 => b'2',
        0x04 => b'3',
        0x05 => b'4',
        0x06 => b'5',
        0x07 => b'6',
        0x08 => b'7',
        0x09 => b'8',
        0x0a => b'9',
        0x0b => b'0',
        0x0c => b'-',
        0x0d => b'=',
        0x1a => b'[',
        0x1b => b']',
        0x27 => b';',
        0x28 => b'\'',
        0x29 => b'`',
        0x2b => b'\\',
        0x33 => b',',
        0x34 => b'.',
        0x35 => b'/',
        0x39 => b' ',
        0x1e => b'a',
        0x30 => b'b',
        0x2e => b'c',
        0x20 => b'd',
        0x12 => b'e',
        0x21 => b'f',
        0x22 => b'g',
        0x23 => b'h',
        0x17 => b'i',
        0x24 => b'j',
        0x25 => b'k',
        0x26 => b'l',
        0x32 => b'm',
        0x31 => b'n',
        0x18 => b'o',
        0x19 => b'p',
        0x10 => b'q',
        0x13 => b'r',
        0x1f => b's',
        0x14 => b't',
        0x16 => b'u',
        0x2f => b'v',
        0x11 => b'w',
        0x2d => b'x',
        0x15 => b'y',
        0x2c => b'z',
        _ => return None,
    };
    if !shift {
        return Some(plain);
    }
    let shifted = match plain {
        b'1' => b'!',
        b'2' => b'@',
        b'3' => b'#',
        b'4' => b'$',
        b'5' => b'%',
        b'6' => b'^',
        b'7' => b'&',
        b'8' => b'*',
        b'9' => b'(',
        b'0' => b')',
        b'-' => b'_',
        b'=' => b'+',
        b'[' => b'{',
        b']' => b'}',
        b';' => b':',
        b'\'' => b'"',
        b'`' => b'~',
        b'\\' => b'|',
        b',' => b'<',
        b'.' => b'>',
        b'/' => b'?',
        letter => letter.to_ascii_uppercase(),
    };
    Some(shifted)
}
