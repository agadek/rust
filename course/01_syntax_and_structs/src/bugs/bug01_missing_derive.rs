//! Bug 01: compile error.
//!
//! In Scala a case class gets `equals`, `hashCode`, `toString` and `copy` for
//! free. In Rust nothing is free: you opt in to each capability.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn mirror(p: Point) -> Point {
    Point { x: -p.x, ..p }
}

#[test]
fn mirror_twice_is_identity() {
    let p = Point { x: 3, y: 4 };
    assert_eq!(mirror(mirror(p)), p);
}
