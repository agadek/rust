//! Bug 02: error[E0117]: only traits defined in the current crate can be
//! implemented for types defined outside of the crate.
//!
//! The orphan rule: `impl Trait for Type` needs either the trait or the type
//! to be local. `Display` and `Vec` both live in std. Scala lets you define
//! an orphan `given Show[List[Point]]` anywhere; Rust forbids it so that
//! there's never more than one impl to choose from (coherence). The standard
//! workaround is a newtype.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Printer(Vec<Point>);

impl From<Vec<Point>> for Printer {
    fn from(t: Vec<Point>) -> Self {
        Printer(t)
    }
}

impl fmt::Display for Printer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<String> = self.0.iter().map(|p| format!("({}, {})", p.x, p.y)).collect();
        write!(f, "{}", parts.join(" -> "))
    }
}

pub fn render(points: Vec<Point>) -> String {
    Printer::from(points).to_string()
}

#[test]
fn renders_path() {
    let pts = vec![Point { x: 0, y: 0 }, Point { x: 1, y: 2 }];
    assert_eq!(render(pts), "(0, 0) -> (1, 2)");
}
