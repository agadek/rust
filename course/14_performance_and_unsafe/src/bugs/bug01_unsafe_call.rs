//! Bug 01: error[E0133]: call to unsafe function is unsafe and requires an
//! unsafe block.
//!
//! `get_unchecked` skips the bounds check; if the index is out of range the
//! behaviour is undefined. Rust makes you write `unsafe { }` to say "I have
//! checked the precondition myself", and convention asks for a
//! `// SAFETY:` comment explaining why. Fix it, and write that comment:
//! why is `i` always in bounds here?

/// Sum of every other element, starting at index 0.
pub fn sum_even_indices(xs: &[u64]) -> u64 {
    let mut total = 0;
    let mut i = 0;
    while i < xs.len() {
        // SAFETY: the loop condition guarantees `i < xs.len()`.
        total += unsafe { xs.get_unchecked(i) };
        i += 2;
    }
    total
}

#[test]
fn sums() {
    assert_eq!(sum_even_indices(&[1, 100, 2, 100, 3]), 6);
}
