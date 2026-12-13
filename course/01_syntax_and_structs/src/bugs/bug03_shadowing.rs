//! Bug 03: compiles (with a warning: read it!), but the test fails.
//!
//! Shadowing (`let x = ...` again) creates a *new* binding. Inside a loop body
//! that new binding disappears at the end of each iteration.

pub fn sum_of_squares(xs: &[i64]) -> i64 {
    let total = 0;
    for x in xs {
        let total = total + x * x;
    }
    total
}

#[test]
fn squares() {
    assert_eq!(sum_of_squares(&[1, 2, 3]), 14);
}
