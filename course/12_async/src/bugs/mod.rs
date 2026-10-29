//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step12_async --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_future_not_awaited;
#[cfg(feature = "bug02")]
mod bug02_blocking_in_async;
#[cfg(feature = "bug03")]
mod bug03_guard_across_await;
