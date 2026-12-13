//! Debugging exercises, one cargo feature each:
//!
//! ```text
//! cargo test -p step07_iterators_and_closures --features bug01
//! ```

#[cfg(feature = "bug01")]
mod bug01_lazy_iterator;
#[cfg(feature = "bug02")]
mod bug02_closure_borrow;
#[cfg(feature = "bug03")]
mod bug03_iter_vs_into_iter;
