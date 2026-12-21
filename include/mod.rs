//! What the parts of the kernel share.
//!
//! Linux keeps its shared declarations in `include/`; this module is where a
//! declaration that more than one part needs goes, rather than being reached
//! through whichever part happens to own it.
