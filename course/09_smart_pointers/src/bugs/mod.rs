//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step09_smart_pointers --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_infinite_size;
#[cfg(feature = "bug02")]
mod bug02_refcell_double_borrow;
#[cfg(feature = "bug03")]
mod bug03_rc_cycle_leak;
