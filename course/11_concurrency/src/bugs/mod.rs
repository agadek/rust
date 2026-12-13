//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step11_concurrency --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_rc_is_not_send;
#[cfg(feature = "bug02")]
mod bug02_thread_borrows_local;
#[cfg(feature = "bug03")]
mod bug03_deadlock;
