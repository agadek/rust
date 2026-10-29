//! Bug 02: error[E0432]/E0433: unresolved import / cannot find `geometry` in `crate`.
//!
//! Paths in `use` are relative to the current module unless they start with
//! `crate::` (the crate root), `super::` (the parent) or `self::`. This file
//! is the module `crate::bugs::bug02_unresolved_import`. Fix the paths
//! without moving any code.

mod geometry {
    pub mod shapes {
        pub struct Square(pub f64);
    }

    pub mod area {
        use super::shapes::Square;

        pub fn of_square(s: &Square) -> f64 {
            s.0 * s.0
        }
    }
}

#[cfg(test)]
use self::geometry::{area::of_square, shapes::Square};

#[test]
fn square_area() {
    assert_eq!(of_square(&Square(3.0)), 9.0);
}
