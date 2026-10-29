//! Bug 03: compiles, test fails with a wrong length.
//!
//! `as` between integer types silently truncates (300 as u8 == 44). It's
//! fast and occasionally what you want, but for lengths and sizes use
//! `try_from` (or a type wide enough). clippy's `cast_possible_truncation`
//! lint (pedantic group) catches this: try
//! `cargo clippy -p step14_performance_and_unsafe --features bug03 -- -W clippy::cast_possible_truncation`.

/// Encodes a string as a length-prefixed frame: 2-byte big-endian length,
/// then the bytes. Returns `None` if it doesn't fit in a frame.
pub fn encode_frame(payload: &str) -> Option<Vec<u8>> {
    let len = u16::try_from(payload.len()).ok()?;
    let mut out = len.to_be_bytes().to_vec();
    out.extend_from_slice(payload.as_bytes());
    Some(out)
}

#[test]
fn frames_long_payloads() {
    let payload = "x".repeat(300);
    let frame = encode_frame(&payload).unwrap();
    assert_eq!(u16::from_be_bytes([frame[0], frame[1]]), 300);
    assert!(encode_frame(&"y".repeat(70_000)).is_none());
}
