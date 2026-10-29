//! Worked example 02: everything about tests, in one file.
//!
//! This example has `test = true` in Cargo.toml, so its tests run with:
//!   cargo test -p step10_modules_and_testing --example ex02_testing_tour
//! and it's also runnable:
//!   cargo run -p step10_modules_and_testing --example ex02_testing_tour
//!
//! | ScalaTest / MUnit                     | Rust                                   |
//! |---------------------------------------|----------------------------------------|
//! | `test("name") { .. }`                 | `#[test] fn name() { .. }`             |
//! | `assert(a == b)` / `assertEquals`     | `assert_eq!(a, b)`, `assert_ne!`, `assert!` |
//! | `intercept[E] { .. }`                 | `#[should_panic(expected = "msg")]`, or assert on a `Result` |
//! | `ignore("..")`                        | `#[ignore]`, run with `-- --ignored`   |
//! | `testOnly *Foo*`                      | `cargo test foo` (substring of the path) |
//! | `beforeEach`                          | a helper fn, or a guard struct with `Drop` |
//! | ScalaCheck                            | the `proptest` or `quickcheck` crates  |
//! | test in `src/test/scala`              | unit tests in-file; integration tests in `tests/` |
//!
//! Useful flags (after `--` they go to the test binary):
//!   cargo test -- --nocapture          show println! output from passing tests
//!   cargo test -- --test-threads=1     run serially
//!   cargo test -- --list               list test names

/// Returns the median of a non-empty slice (sorts a copy).
///
/// ```
/// // Doc tests: this block is compiled and run by `cargo test` on the
/// // library. (In an example file it's documentation only.)
/// ```
pub fn median(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    let mut v = xs.to_vec();
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    Some(if v.len().is_multiple_of(2) { (v[mid - 1] + v[mid]) / 2.0 } else { v[mid] })
}

pub fn parse_age(s: &str) -> Result<u8, String> {
    let n: u8 = s.parse().map_err(|_| format!("not an age: {s}"))?;
    if n > 150 {
        panic!("impossible age {n}"); // a bug-level condition, for the demo
    }
    Ok(n)
}

fn main() {
    println!("median = {:?}", median(&[3.0, 1.0, 2.0]));
    println!("run `cargo test -p step10_modules_and_testing --example ex02_testing_tour`");
}

#[cfg(test)] // compiled only for `cargo test`: no cost in normal builds
mod tests {
    use super::*;

    #[test]
    fn median_odd_and_even() {
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), Some(2.5));
        assert_eq!(median(&[]), None);
    }

    #[test]
    fn custom_failure_message() {
        let m = median(&[1.0]).unwrap();
        assert!(m > 0.0, "median should be positive, got {m}");
    }

    #[test]
    fn errors_are_values() {
        assert_eq!(parse_age("42"), Ok(42));
        assert!(parse_age("x").unwrap_err().contains("not an age"));
    }

    #[test]
    #[should_panic(expected = "impossible age")]
    fn panics_on_absurd_age() {
        let _ = parse_age("200");
    }

    #[test]
    fn using_question_mark() -> Result<(), String> {
        let age = parse_age("7")?;
        assert_eq!(age, 7);
        Ok(())
    }

    #[test]
    #[ignore = "slow; run with `cargo test -- --ignored`"]
    fn slow_test() {
        let big: Vec<f64> = (0..2_000_000).map(|i| i as f64).collect();
        assert_eq!(median(&big), Some(999_999.5));
    }

    // Table-driven tests: a loop over cases. Include the case in the message.
    #[test]
    fn table() {
        let cases = [(vec![1.0], 1.0), (vec![5.0, 1.0], 3.0), (vec![9.0, 1.0, 5.0], 5.0)];
        for (input, expected) in cases {
            assert_eq!(median(&input), Some(expected), "input {input:?}");
        }
    }
}
