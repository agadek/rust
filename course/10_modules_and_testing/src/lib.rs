//! # Step 10: Modules, crates and testing
//!
//! Start with `README.md` in this folder. Then:
//!
//! - run the worked examples: `cargo run -p step10_modules_and_testing --example ex01_modules`
//! - make the exercises pass: `cargo test -p step10_modules_and_testing` (unit, integration and doc tests)
//! - fix the bugs one by one: `cargo test -p step10_modules_and_testing --features bug01`
//!
//! This crate's own layout is part of the lesson:
//!
//! ```text
//! src/lib.rs               crate root: declares top-level modules
//! src/exercises/mod.rs     the `exercises` module, declares its children
//! src/exercises/bank.rs    `exercises::bank`
//! src/exercises/text.rs    `exercises::text`
//! tests/public_api.rs      integration test: a separate crate using only pub items
//! ```

mod bugs;
pub mod exercises;

// Re-export: users can write `step10_modules_and_testing::Account` instead
// of the full path. Like a Scala package object exporting a type.
pub use exercises::bank::Account;
