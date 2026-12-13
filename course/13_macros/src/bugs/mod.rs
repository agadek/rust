//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step13_macros --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_separator;
#[cfg(feature = "bug02")]
mod bug02_hygiene;
#[cfg(feature = "bug03")]
mod bug03_double_evaluation;
