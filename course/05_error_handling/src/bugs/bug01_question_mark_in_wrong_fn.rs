//! Bug 01: error[E0277]: the `?` operator can only be used in a function that
//! returns `Result` or `Option`.
//!
//! `?` is an early `return Err(..)`. A function returning a plain value has
//! nowhere to return the error to. Change the signature so failure is part of
//! the type, exactly as you would move from `Int` to `Either[String, Int]`.

use std::num::ParseIntError;

pub fn parse_and_double(s: &str) -> Result<i64, ParseIntError> {
    let n: i64 = s.trim().parse()?;
    Ok(n * 2)
}

/// bug01: yours is exactly the intended fix (put the error in the return
/// type). When the only fallible step comes first, `map` on the `Result`
/// avoids the `?` + `Ok(..)` pair. Scala: `s.toIntOption.map(_ * 2)`.
pub fn parse_and_double_alt(s: &str) -> Result<i64, ParseIntError> {
    s.trim().parse::<i64>().map(|n| n * 2)
}

#[test]
fn doubles() {
    assert_eq!(parse_and_double(" 21 "), Ok(42));
    assert!(parse_and_double("x").is_err());
}

#[test]
fn doubles_alt() {
    assert_eq!(parse_and_double_alt(" 21 "), Ok(42));
    assert!(parse_and_double_alt("x").is_err());
}
