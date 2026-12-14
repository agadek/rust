//! Implementation exercises for step 00. Replace each `todo!()` and run
//! `cargo test -p step00_toolchain_and_cargo`.
//!
//! The goal here is not hard logic: it is getting comfortable with the edit,
//! `cargo test`, read-the-error loop, and with doc tests.

/// Converts Celsius to Fahrenheit.
///
/// The example below is a **doc test**: `cargo test` compiles and runs it.
///
/// ```
/// use step00_toolchain_and_cargo::exercises::celsius_to_fahrenheit;
/// assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
/// ```
pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

/// Gregorian leap year: divisible by 4, except centuries, except every 400 years.
pub fn is_leap_year(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// Returns `"Hello, <name>!"`, or `"Hello, world!"` when `name` is empty.
///
/// Hint: `format!` is Rust's `s"Hello, $name!"`.
pub fn greet(name: &str) -> String {
    if name.is_empty() { "Hello, world!".to_string() } else { format!("Hello, {name}!") }
}

/// Sum of the decimal digits of `n`, e.g. 1234 -> 10.
///
/// Write it with a `while` loop first, then try a one-liner using
/// `n.to_string().chars()` and `to_digit`.
pub fn digit_sum2(n: u64) -> u64 {
    let mut sum: u64 = 0;
    let s = n.to_string();
    for digit in s.chars() {
        sum += u64::from(digit.to_digit(10).unwrap());
    }
    sum
}

// Recursive version, Scala `head :: tail` style.
//
// Notes vs Scala:
// - Rust has no `@tailrec` and does not guarantee tail-call optimisation.
//   Release builds *may* turn tail calls into loops (LLVM), debug builds
//   usually don't, so each call costs a stack frame. Fine for <= 20 digits,
//   risky for unbounded depth: prefer a loop or iterator there.
// - This call is not even in tail position: the `+` runs after `sum`
//   returns. Scala's `@tailrec` would reject it too. Accumulator version:
//     fn sum(nn: &str, acc: u64) -> u64 { ... None => acc,
//         Some(c) => sum(&nn[1..], acc + digit) }
pub fn digit_sum(n: u64) -> u64 {
    // A nested fn is only visible inside `digit_sum`, so `pub` here does
    // nothing useful. Unlike a closure it cannot capture `n`, which is why
    // the string is passed in explicitly.
    pub fn sum(nn: &str) -> u64 {
        // `chars()` iterates Unicode chars; `next()` returns Option<char>,
        // like `headOption` on a Scala String.
        match nn.chars().next() {
            // Empty string: end of recursion (like `case "" => 0`).
            None => 0,
            // `to_digit(10)` returns Option<u32> (None for non-digits);
            // `unwrap()` panics on None, safe here since `n` only has digits.
            // `u64::from` widens u32 -> u64 explicitly: Rust never widens
            // numbers implicitly the way Scala does.
            //
            // `&nn[1..]` is the tail: a borrowed slice of the same string,
            // no copy (cheaper than Scala's `tail`, which copies). It slices
            // by *bytes*, not chars: OK for ASCII digits, but it would panic
            // in the middle of a multi-byte char like 'é'.
            Some(elem) => u64::from(elem.to_digit(10).unwrap()) + sum(&nn[1..]),
        }
    }
    // `to_string()` allocates a new heap String; `&` lends it to `sum` as a
    // `&str`. The String is freed when `digit_sum` returns (no GC).
    sum(&n.to_string())
}

/// Your first doc test: write the doc example for this function yourself
/// (copy the style from `celsius_to_fahrenheit`), then implement it.
/// Returns the larger of two numbers.
///
/// ```
/// use step00_toolchain_and_cargo::exercises::max_of;
/// assert_eq!(max_of(-1, -5), -1);
/// ```
pub fn max_of(a: i64, b: i64) -> i64 {
    if a >= b { a } else { b }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fahrenheit() {
        assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
        assert_eq!(celsius_to_fahrenheit(-40.0), -40.0);
    }

    #[test]
    fn leap_years() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2023));
        assert!(!is_leap_year(1900));
        assert!(is_leap_year(2000));
    }

    #[test]
    fn greeting() {
        assert_eq!(greet("Andrzej"), "Hello, Andrzej!");
        assert_eq!(greet(""), "Hello, world!");
    }

    #[test]
    fn digits() {
        assert_eq!(digit_sum(0), 0);
        assert_eq!(digit_sum(1234), 10);
        assert_eq!(digit_sum(u64::MAX), 87);
    }

    #[test]
    fn max() {
        assert_eq!(max_of(3, 7), 7);
        assert_eq!(max_of(-1, -5), -1);
    }
}
