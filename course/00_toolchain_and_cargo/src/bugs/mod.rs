//! Debugging exercises. Each bug sits behind a cargo feature so the rest of the
//! workspace keeps building. Turn one on, read the compiler or test output, fix it.
//!
//! ```text
//! cargo test -p step00_toolchain_and_cargo --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_missing_mut;
#[cfg(feature = "bug02")]
mod bug02_overflow;
#[cfg(feature = "bug03")]
mod bug03_integer_division;
