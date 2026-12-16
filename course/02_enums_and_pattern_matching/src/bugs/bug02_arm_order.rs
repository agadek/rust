//! Bug 02: compiles with a warning, but tests fail.
//!
//! Arms are tried top to bottom, same as in Scala. Read the
//! `unreachable pattern` warning carefully.

pub fn http_status_class(code: u16) -> &'static str {
    match code {
        100..=199 => "unknown",
        200..=299 => "success",
        300..=399 => "redirect",
        400..=499 => "client error",
        500..=599 => "server error",
        _ => "invalid",
    }
}

#[test]
fn classes() {
    assert_eq!(http_status_class(204), "success");
    assert_eq!(http_status_class(404), "client error");
    assert_eq!(http_status_class(503), "server error");
    assert_eq!(http_status_class(101), "unknown");
    assert_eq!(http_status_class(42), "invalid");
}
