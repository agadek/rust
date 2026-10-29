//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step08_lifetimes --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_missing_lifetime;
#[cfg(feature = "bug02")]
mod bug02_does_not_live_long_enough;
#[cfg(feature = "bug03")]
mod bug03_over_constrained;
