//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step10_modules_and_testing --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_private_item;
#[cfg(feature = "bug02")]
mod bug02_unresolved_import;
#[cfg(feature = "bug03")]
mod bug03_flaky_order;
