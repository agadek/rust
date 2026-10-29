//! Worked example 02: `Option` and `Result` with Scala equivalents.
//!
//! Run it:   cargo run -p step02_enums_and_pattern_matching --example ex02_option_and_result

#![allow(clippy::unnecessary_literal_unwrap)] // literal Some/None to keep the demo short

fn parse_port(s: &str) -> Result<u16, String> {
    // `parse` returns Result<u16, ParseIntError>; `map_err` is Scala's `left.map`.
    s.trim().parse::<u16>().map_err(|e| format!("bad port {s:?}: {e}"))
}

fn main() {
    let some: Option<i32> = Some(4);
    let none: Option<i32> = None;

    // Scala                          Rust
    // opt.map(f)                     opt.map(f)
    // opt.flatMap(f)                 opt.and_then(f)
    // opt.filter(p)                  opt.filter(p)
    // opt.getOrElse(d)               opt.unwrap_or(d)  /  unwrap_or_else(|| d)
    // opt.orElse(other)              opt.or(other)     /  or_else(|| other)
    // opt.fold(d)(f)                 opt.map_or(d, f)
    // opt.isDefined / isEmpty        opt.is_some() / is_none()
    // opt.exists(p)                  opt.is_some_and(p)
    // opt.toRight(err)               opt.ok_or(err)
    // opt.get                        opt.unwrap()   (panics on None)
    println!("{:?}", some.map(|x| x * 10));
    println!("{:?}", some.and_then(|x| if x > 3 { Some(x - 3) } else { None }));
    println!("{}", none.unwrap_or(0));
    println!("{}", some.map_or("none".to_string(), |x| format!("got {x}")));
    println!("{}", some.is_some_and(|x| x % 2 == 0));
    println!("{:?}", none.ok_or("missing"));

    // Result works the same way; `Ok` is the right-biased side.
    // Scala Either[String, Int]  ~  Rust Result<i32, String>  (note the order)
    for input in ["8080", " 443 ", "99999", "http"] {
        match parse_port(input) {
            Ok(port) => println!("port {port}"),
            Err(e) => println!("error: {e}"),
        }
    }

    // Combining: Scala's for-comprehension over Option becomes `?` inside a
    // function returning Option (step 05 does the same for Result).
    fn add_strings(a: &str, b: &str) -> Option<i32> {
        let x: i32 = a.parse().ok()?; // .ok() turns Result into Option
        let y: i32 = b.parse().ok()?;
        Some(x + y)
    }
    println!("{:?} {:?}", add_strings("2", "40"), add_strings("2", "x"));

    // Borrowing the inside of an Option: `as_ref` / `as_deref` avoid moving it.
    let name: Option<String> = Some("Ferris".to_string());
    let len = name.as_ref().map(|n| n.len()); // Option<&String> -> Option<usize>
    let as_str: Option<&str> = name.as_deref(); // Option<String> -> Option<&str>
    println!("{len:?} {as_str:?} and name is still usable: {name:?}");
}
