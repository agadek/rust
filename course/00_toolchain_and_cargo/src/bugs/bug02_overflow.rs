//! Bug 02: this compiles, but the test panics.
//!
//! Run the test and read the panic message. In debug builds Rust checks
//! integer arithmetic for overflow and panics; in `--release` it silently wraps
//! (like the JVM always does). Neither is what we want here.

/// Average of a list of byte-sized sensor readings.
pub fn average(readings: &[u8]) -> f64 {
    if readings.is_empty() {
        return 0.0;
    }
    let mut sum: u32 = 0;
    for r in readings {
        sum += u32::from(*r);
    }
    sum as f64 / readings.len() as f64
}

#[test]
fn average_of_large_readings() {
    assert_eq!(average(&[200, 100, 150]), 150.0);
}
