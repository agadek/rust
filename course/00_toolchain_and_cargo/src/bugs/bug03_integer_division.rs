//! Bug 03: compiles, test fails with a wrong value.
//!
//! Same trap as in Scala (`5 / 2 == 2`), but Rust never converts between
//! numeric types implicitly, so the fix must say exactly what it means.

/// Percentage of `part` in `total`, e.g. 1 of 3 -> 33.33...
pub fn percentage(part: u32, total: u32) -> f64 {
    f64::from(part) / f64::from(total) * 100.0
}

#[test]
fn one_third() {
    let p = percentage(1, 3);
    assert!((p - 33.333).abs() < 0.01, "got {p}");
}
