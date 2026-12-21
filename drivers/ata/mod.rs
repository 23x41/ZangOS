//! The ATA drives and the controllers that carry them.
//!
//! Linux keeps this in `drivers/ata/`: the libata core, the host controllers
//! and the drives. This kernel has one drive, talked to by programmed I/O.

pub mod disk;
