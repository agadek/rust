//! Worked example 01: bindings, mutability, shadowing and primitive types.
//!
//! Run it:   cargo run -p step01_syntax_and_structs --example ex01_bindings_and_types

fn main() {
    // --- val vs var ------------------------------------------------------
    let x = 5; // like `val x = 5`
    // x = 6;  // error[E0384]: cannot assign twice to immutable variable
    let mut y = 5; // like `var y = 5`
    y += 1;
    println!("x = {x}, y = {y}");

    // --- Shadowing: idiomatic in Rust, unlike Scala ------------------------
    // A new `let` with the same name creates a new binding, possibly of a
    // different type. Common for "parse, then validate" pipelines.
    let input = "  42  ";
    let input = input.trim(); // &str -> &str
    let input: i32 = input.parse().expect("a number"); // &str -> i32
    println!("parsed = {input}");

    // --- Numeric types -----------------------------------------------------
    // Integers: i8 i16 i32 i64 i128 isize / u8 .. u128 usize.
    // `usize` is pointer-sized and is what indexing and `.len()` use.
    let v = [10, 20, 30];
    let i: usize = 1;
    println!("v[{i}] = {}", v[i]);

    // No implicit conversions, ever. Choose explicitly:
    let a: i32 = 300;
    let lossless: i64 = a.into(); // From/Into: only when it can't lose data
    let checked: Result<u8, _> = u8::try_from(a); // TryFrom: fallible
    let truncated = a as u8; // `as`: C-style cast, truncates silently (300 -> 44)
    println!("lossless={lossless} checked={checked:?} truncated={truncated}");

    // Overflow-aware arithmetic when you need it:
    println!("max: {:?}", i32::MAX);
    println!("checked_add: {:?}", i32::MAX.checked_add(1));
    println!("wrapping_add: {}", i32::MAX.wrapping_add(1));
    println!("saturating_add: {}", i32::MAX.saturating_add(1));

    // --- Tuples and arrays ------------------------------------------------
    let pair: (i32, &str) = (1, "one"); // like (Int, String)
    let (n, name) = pair; // destructuring, like `val (n, name) = pair`
    println!("pair.0 = {}, n = {n}, name = {name}", pair.0);

    let arr: [u8; 4] = [1, 2, 3, 4]; // fixed size, lives on the stack
    let zeros = [0u8; 16]; // 16 zeros
    println!("arr = {arr:?}, len of zeros = {}", zeros.len());

    // --- char and strings --------------------------------------------------
    // `char` is a 4-byte Unicode scalar value, not a UTF-16 unit like JVM's.
    let c = 'ż';
    let s = "żółw"; // &str: UTF-8 bytes
    println!("{c} is {} bytes in UTF-8; \"{s}\" has {} chars but {} bytes", c.len_utf8(), s.chars().count(), s.len());
}
