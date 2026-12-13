//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step01_syntax_and_structs --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_missing_derive;
#[cfg(feature = "bug02")]
mod bug02_stray_semicolon;
#[cfg(feature = "bug03")]
mod bug03_shadowing;
