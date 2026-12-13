//! Bug 02: compile error "mismatched types: expected `u64`, found `()`".
//!
//! A block's value is its last expression. A trailing `;` turns an expression
//! into a statement, whose value is `()` (Scala's `Unit`).

pub fn factorial(n: u64) -> u64 {
    let mut acc = 1;
    for i in 2..=n {
        acc *= i;
    }
    acc;
}

#[test]
fn factorial_of_five() {
    assert_eq!(factorial(5), 120);
}
