//! The terminals a program reads and writes.
//!
//! Linux keeps this in `drivers/tty/`: the terminal itself, the line
//! discipline that turns keys into lines, and the serial ports. This kernel has
//! the terminal in `console` and one serial port in `serial`.

pub mod console;
pub mod serial;
