//! Worked example 01: `Result` and the `?` operator.
//!
//! Run it:   cargo run -p step05_error_handling --example ex01_result_and_question_mark
//!
//! Scala:
//! ```scala
//! def total(a: String, b: String): Either[String, Int] =
//!   for {
//!     x <- a.toIntOption.toRight(s"bad $a")
//!     y <- b.toIntOption.toRight(s"bad $b")
//!   } yield x + y
//! ```

use std::num::ParseIntError;

// `?` means: if this is Err(e), return Err(From::from(e)) right now;
// otherwise unwrap the Ok value and keep going.
fn total(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x + y)
}

// The same thing without `?`, to see what it saves you:
#[allow(clippy::question_mark)]
fn total_verbose(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = match a.parse() {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let y: i32 = match b.parse() {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    Ok(x + y)
}

// Combinators work too, when they read better than `?`:
fn total_combinators(a: &str, b: &str) -> Result<i32, ParseIntError> {
    a.parse::<i32>().and_then(|x| b.parse::<i32>().map(|y| x + y))
}

// `Box<dyn Error>`: "any error". Handy in prototypes and examples; any error
// type converts into it via `?`. Libraries should prefer concrete enums.
fn first_line_as_number(text: &str) -> Result<i64, Box<dyn std::error::Error>> {
    let line = text.lines().next().ok_or("empty input")?; // &str -> Box<dyn Error>
    let n: i64 = line.trim().parse()?; // ParseIntError -> Box<dyn Error>
    Ok(n)
}

// `main` can return a Result. An Err prints its Debug form and exits with 1.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("{:?}", total("2", "40"));
    println!("{:?}", total("2", "forty"));
    println!("{:?}", total_verbose("1", "1"));
    println!("{:?}", total_combinators("1", "x"));

    // Collecting: an iterator of Results becomes a Result of a collection
    // (Scala: `.traverse` / `.sequence`). Stops at the first Err.
    let good: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let bad: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("{good:?} {bad:?}");

    // Keep only successes (Scala: `.flatMap(_.toOption)`):
    let oks: Vec<i32> = ["1", "x", "3"].iter().filter_map(|s| s.parse().ok()).collect();
    println!("{oks:?}");

    // Converting between Option and Result:
    let o: Option<i32> = "5".parse().ok();
    let r: Result<i32, &str> = o.ok_or("was none");
    println!("{o:?} {r:?}");

    println!("{:?}", first_line_as_number("42\nrest"));
    println!("{:?}", first_line_as_number(""));

    // Using `?` in main:
    let n = first_line_as_number("7")?;
    println!("n = {n}");
    Ok(())
}
