//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step14_performance_and_unsafe --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_unsafe_call;
#[cfg(feature = "bug02")]
mod bug02_hidden_allocations;
#[cfg(feature = "bug03")]
mod bug03_truncating_cast;
