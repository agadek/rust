//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step05_error_handling --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_question_mark_in_wrong_fn;
#[cfg(feature = "bug02")]
mod bug02_missing_from;
#[cfg(feature = "bug03")]
mod bug03_unwrap_in_library;
