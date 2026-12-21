//! What puts pixels on a screen.
//!
//! Linux keeps this in `drivers/video/`; the text console this kernel writes to
//! is `video/console/`, which is where Linux's `vgacon.c` lives.

pub mod console;
