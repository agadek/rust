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

#[test]
fn doubles() {
    assert_eq!(parse_and_double(" 21 "), Ok(42));
    assert!(parse_and_double("x").is_err());
}
