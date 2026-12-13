//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step06_traits_and_generics --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_missing_bound;
#[cfg(feature = "bug02")]
mod bug02_orphan_rule;
#[cfg(feature = "bug03")]
mod bug03_not_dyn_compatible;
