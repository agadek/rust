//! Bug 01: compiles with a warning ("unused `Map` that must be used"), and
//! the test fails.
//!
//! Rust iterator adapters are lazy, like Scala's `.view` or `Iterator`, not
//! like strict `List.map`. Nothing runs until something consumes the
//! iterator (`collect`, `sum`, `for`, `count`, `for_each`...). Using `map`
//! for side effects is a smell anyway: use a `for` loop.

pub fn record_all(events: &[&str], log: &mut Vec<String>) {
    for e in events {
        log.push(e.to_uppercase());
    }
}

#[test]
fn records() {
    let mut log = Vec::new();
    record_all(&["start", "stop"], &mut log);
    assert_eq!(log, vec!["START", "STOP"]);
}
