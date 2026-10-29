//! Worked example 01: a tour of a Rust program, annotated for a Scala developer.
//!
//! Run it:   cargo run -p step00_toolchain_and_cargo --example ex01_hello_cargo
//!
//! Things to notice:
//! - `fn main()` is the entry point (no `object Main extends App`).
//! - `println!` ends with `!`: it is a macro, which is how it can check the
//!   format string against the arguments at compile time.
//! - `{}` uses the `Display` trait (like a hand-written `toString`),
//!   `{:?}` uses `Debug` (like a case class's generated `toString`).

#[derive(Debug)] // ask the compiler to generate a Debug impl, like a case class toString
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    // `let` is `val`. Type inference works locally, like Scala's.
    let greeting = "Hello from cargo";
    println!("{greeting}"); // inline variable capture, like s"$greeting"

    // Rust has no implicit numeric widening: i32 + i64 does not compile.
    let small: i32 = 40;
    let big: i64 = 2;
    let total = i64::from(small) + big; // explicit, lossless conversion
    println!("total = {total}");

    let p = Point { x: 1, y: 2 };
    println!("debug print: {p:?}");
    println!("pretty debug print: {p:#?}");

    // `dbg!` prints file:line, the expression and its value, then returns
    // the value. It's the fastest debugging tool you have; use it freely.
    let doubled = dbg!(p.x * 2);
    println!("doubled = {doubled}");

    // A block is an expression: its last line without `;` is its value.
    let label = {
        let sum = p.x + p.y;
        if sum > 2 { "big" } else { "small" }
    };
    println!("label = {label}");
}
