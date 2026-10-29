//! Worked example 01: algebraic data types with `enum`.
//!
//! Run it:   cargo run -p step02_enums_and_pattern_matching --example ex01_adts
//!
//! Scala 3:
//! ```scala
//! enum Shape:
//!   case Circle(r: Double)
//!   case Rect(w: Double, h: Double)
//!   case Triangle(a: Double, b: Double, c: Double)
//! ```

use std::f64::consts::PI;

// Variants can be unit-like, tuple-like or struct-like, mixed freely.
#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
    Triangle(f64, f64, f64),
    Empty,
}

// Methods on an enum: same `impl` syntax as structs.
impl Shape {
    fn area(&self) -> f64 {
        // `match` must be exhaustive. Remove an arm and see error E0004.
        match self {
            Shape::Circle { r } => PI * r * r,
            Shape::Rect { w, h } => w * h,
            Shape::Triangle(a, b, c) => {
                // Heron's formula
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
            Shape::Empty => 0.0,
        }
    }

    fn name(&self) -> &'static str {
        // `Self::` works as a prefix inside the impl.
        match self {
            Self::Circle { .. } => "circle", // `..` ignores the remaining fields
            Self::Rect { .. } => "rectangle",
            Self::Triangle(..) => "triangle",
            Self::Empty => "nothing",
        }
    }
}

// Where the analogy with Scala breaks: a variant is not a type. You can't
// write `fn f(c: Shape::Circle)`. If you need that, give the variant its own
// struct and wrap it:
#[derive(Debug)]
struct Circle {
    r: f64,
}

#[derive(Debug)]
enum Shape2 {
    Circle(Circle),
    Square(f64),
}

fn only_circles(c: &Circle) -> f64 {
    2.0 * PI * c.r
}

// C-like enums: no data, optional explicit discriminants, castable to ints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Weekday {
    Mon = 1,
    Tue,
    Wed,
}

fn main() {
    let shapes =
        vec![Shape::Circle { r: 1.0 }, Shape::Rect { w: 2.0, h: 3.0 }, Shape::Triangle(3.0, 4.0, 5.0), Shape::Empty];
    for s in &shapes {
        println!("{:>9}: area {:.2}", s.name(), s.area());
    }

    let s2 = Shape2::Circle(Circle { r: 2.0 });
    if let Shape2::Circle(c) = &s2 {
        println!("circumference {:.2}", only_circles(c));
    }
    println!("{:?}", Shape2::Square(1.0));

    println!("{:?} = {}", Weekday::Wed, Weekday::Wed as i32);
    let _ = (Weekday::Mon, Weekday::Tue);

    // Option<T> and Result<T, E> are ordinary enums from the standard library:
    //   enum Option<T> { None, Some(T) }
    //   enum Result<T, E> { Ok(T), Err(E) }
    // Their variants are imported by default, so you write `Some(3)`, `Ok(x)`.
    let maybe: Option<&Shape> = shapes.iter().find(|s| s.area() > 5.0);
    println!("first with area > 5: {maybe:?}");
}
