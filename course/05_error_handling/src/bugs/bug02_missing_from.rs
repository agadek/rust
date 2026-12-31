//! Bug 02: error[E0277]: `?` couldn't convert the error to `AppError`.
//!
//! `?` calls `From::from` on the error. With no `From<ParseIntError> for
//! AppError`, the conversion doesn't exist. Add the impl (or, with thiserror,
//! a `#[from]` attribute) rather than sprinkling `map_err` everywhere.

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum AppError {
    BadNumber(ParseIntError),
    OutOfRange(i64),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::BadNumber(e) => write!(f, "not a number: {e}"),
            AppError::OutOfRange(n) => write!(f, "{n} is out of range"),
        }
    }
}

impl std::error::Error for AppError {}
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::BadNumber(e)
    }
}
pub fn parse_percent(s: &str) -> Result<i64, AppError> {
    let n = s.parse::<i64>()?;
    if !(0..=100).contains(&n) {
        return Err(AppError::OutOfRange(n));
    }
    Ok(n)
}

/// bug02: yours is exactly the intended fix (a hand-written `From` impl).
/// The other option the header mentions: with thiserror, `#[from]` generates
/// that `From` impl, `#[error(..)]` generates `Display`, and the derive adds
/// `Error` (with `source()` pointing at the inner `ParseIntError`, which the
/// hand-written `impl std::error::Error for AppError {}` doesn't do).
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum AppErrorAlt {
    #[error("not a number: {0}")]
    BadNumber(#[from] ParseIntError),
    #[error("{0} is out of range")]
    OutOfRange(i64),
}

pub fn parse_percent_alt(s: &str) -> Result<i64, AppErrorAlt> {
    let n = s.parse::<i64>()?;
    if !(0..=100).contains(&n) {
        return Err(AppErrorAlt::OutOfRange(n));
    }
    Ok(n)
}

#[test]
fn percents() {
    assert_eq!(parse_percent("42"), Ok(42));
    assert_eq!(parse_percent("142"), Err(AppError::OutOfRange(142)));
    assert!(matches!(parse_percent("x"), Err(AppError::BadNumber(_))));
}

#[test]
fn percents_alt() {
    use std::error::Error;
    assert_eq!(parse_percent_alt("42"), Ok(42));
    assert_eq!(parse_percent_alt("142"), Err(AppErrorAlt::OutOfRange(142)));
    let err = parse_percent_alt("x").unwrap_err();
    assert_eq!(err.to_string(), "not a number: invalid digit found in string");
    assert!(err.source().is_some());
}
