//! Bug 03: compiles with warnings, test fails.
//!
//! The same trap exists in Scala: in `x match { case limit => .. }` a
//! lower-case name is a *new binding* that matches anything, not a
//! comparison with an outer `limit`. Scala needs backticks; Rust needs a
//! `const` (upper case) or a guard.

pub fn describe_speed(speed: u32) -> &'static str {
    const LIMIT: u32 = 50;
    match speed {
        0 => "stopped",
        // speed if speed == limit => "exactly at the limit",
        LIMIT => "exactly at the limit",
        _ if speed > LIMIT => "speeding",
        _ => "fine",
    }
}

#[test]
fn speeds() {
    assert_eq!(describe_speed(0), "stopped");
    assert_eq!(describe_speed(30), "fine");
    assert_eq!(describe_speed(50), "exactly at the limit");
    assert_eq!(describe_speed(80), "speeding");
}
