//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step02_enums_and_pattern_matching --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_non_exhaustive;
#[cfg(feature = "bug02")]
mod bug02_arm_order;
#[cfg(feature = "bug03")]
mod bug03_binding_not_constant;
