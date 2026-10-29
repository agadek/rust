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
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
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
pub fn digit_sum(n: u64) -> u64 {
    let mut n = n;
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

/// Your first doc test: write the doc example for this function yourself
/// (copy the style from `celsius_to_fahrenheit`), then implement it.
/// Returns the larger of two numbers.
pub fn max_of(a: i64, b: i64) -> i64 {
    if a > b { a } else { b }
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
