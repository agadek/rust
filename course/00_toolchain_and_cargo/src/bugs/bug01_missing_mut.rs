//! Bug 01: this does not compile.
//!
//! Read the *whole* error message. rustc errors usually tell you exactly what
//! to change, often with a `help:` line containing the fix.

pub fn count_vowels(s: &str) -> usize {
    let mut count = 0;
    for c in s.chars() {
        if "aeiouAEIOU".contains(c) {
            count += 1;
        }
    }
    count
}

#[test]
fn counts_vowels() {
    assert_eq!(count_vowels("Scala and Rust"), 4);
}
