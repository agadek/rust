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
    println!("count: {}", count);
    count
}

#[test]
fn counts_vowels() {
    assert_eq!(count_vowels("Scala and Rust"), 4);
}

// Alternative 1: `fold`, i.e. Scala's `foldLeft`.
// Init value and closure are two arguments (no currying); `|acc, c|` is a
// lambda like `(acc, c) =>`. `chars()` is a lazy iterator (like Scala's
// `Iterator`/`.view`): nothing is allocated, and it compiles to the same
// machine code as the `for` loop above.
pub fn count_vowels_fold(s: &str) -> usize {
    s.chars().fold(0, |acc, c| if "aeiouAEIOU".contains(c) { acc + 1 } else { acc })
}

// Alternative 2: the idiomatic one, like Scala's `s.count(...)`.
// `filter` passes each item by reference (`&char`), so `*c` dereferences it
// back to a `char`.
pub fn count_vowels_filter(s: &str) -> usize {
    s.chars().filter(|c| "aeiouAEIOU".contains(*c)).count()
}

#[test]
fn alternatives_agree() {
    for s in ["Scala and Rust", "", "xyz", "AEIOU aeiou"] {
        assert_eq!(count_vowels_fold(s), count_vowels(s));
        assert_eq!(count_vowels_filter(s), count_vowels(s));
    }
}
