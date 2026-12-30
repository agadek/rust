//! Bug 03: compiles, but a test panics with "called `Option::unwrap()` on a
//! `None` value".
//!
//! The signature promises a `Result`, yet a hidden `unwrap` turns bad input
//! into a crash. Read the panic's file:line, find every `unwrap`, and turn
//! each into a proper error with `ok_or` / `ok_or_else` and `?`.

#[derive(Debug, PartialEq)]
pub enum HeaderError {
    MissingColon,
    EmptyName,
}

/// Parses an HTTP-style header line `"Name: value"`.
pub fn parse_header(line: &str) -> Result<(String, String), HeaderError> {
    let (name, value) = line.split_once(':').ok_or(HeaderError::MissingColon)?;
    let name = name.trim();
    if name.is_empty() {
        return Err(HeaderError::EmptyName);
    }
    Ok((name.to_string(), value.trim().to_string()))
}
// bug03: no `_alt`. Yours is exactly the intended fix: `ok_or(..)?` turns the
// `None` into the `MissingColon` error instead of a panic. `ok_or` (eager) is
// fine here because the error is a plain enum variant with nothing to build.

#[test]
fn headers() {
    assert_eq!(parse_header("Host: example.com"), Ok(("Host".into(), "example.com".into())));
    assert_eq!(parse_header(": x"), Err(HeaderError::EmptyName));
    assert_eq!(parse_header("no colon here"), Err(HeaderError::MissingColon));
}
