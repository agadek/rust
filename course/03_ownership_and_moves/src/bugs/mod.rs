//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step03_ownership_and_moves --features bug01
//! ```
//!
//! All three are borrow-checker errors. For each one, before changing code,
//! say out loud *who owns the value* on the line the compiler points to.

#[cfg(feature = "bug01")]
mod bug01_use_after_move;
#[cfg(feature = "bug02")]
mod bug02_move_out_of_index;
#[cfg(feature = "bug03")]
mod bug03_move_in_loop;
