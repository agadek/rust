//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step04_borrowing_and_slices --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_mutate_while_iterating;
#[cfg(feature = "bug02")]
mod bug02_reference_to_local;
#[cfg(feature = "bug03")]
mod bug03_two_mutable_borrows;
