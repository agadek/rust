//! Worked example 03: `String` vs `&str`, the ownership story in miniature.
//!
//! Run it:   cargo run -p step03_ownership_and_moves --example ex03_string_vs_str
//!
//! `String`  = owned, growable UTF-8 buffer on the heap (ptr, len, capacity).
//! `&str`    = a borrowed view into some UTF-8 bytes (ptr, len), owned by
//!             someone else: a String, or the program binary for literals.
//!
//! Scala has one `String` because the GC keeps whatever you point to alive.
//! Rust splits "who owns it" from "who looks at it". The same split exists
//! for `Vec<T>` / `&[T]` and `PathBuf` / `&Path`.

fn shout(s: &str) -> String {
    // Accept `&str` (borrowed), return `String` (new, owned).
    s.to_uppercase()
}

fn main() {
    let literal: &'static str = "baked into the binary";
    let owned: String = String::from("on the heap");

    // Both work with a `&str` parameter: `&String` auto-derefs to `&str`.
    println!("{} / {}", shout(literal), shout(&owned));

    // &str -> String: allocate. All equivalent:
    let a = "x".to_string();
    let b = "x".to_owned();
    let c = String::from("x");
    let d: String = "x".into();
    println!("{a}{b}{c}{d}");

    // String -> &str: borrow, free.
    let view: &str = &owned;
    let view2: &str = owned.as_str();
    println!("{view} {view2}");

    // Substrings are borrows too: no allocation, like a slice.
    let hello = String::from("hello world");
    let first: &str = &hello[0..5]; // byte offsets! Must be on char boundaries.
    println!("first = {first}");

    // `+` takes ownership of the left side and reuses its buffer.
    let left = String::from("con");
    let right = String::from("cat");
    let joined = left + &right; // `left` moved, `right` borrowed
    // println!("{left}"); // ERROR: moved
    println!("{joined}, right still usable: {right}");

    // format! never takes ownership of anything.
    let msg = format!("{joined}-{right}");
    println!("{msg}");

    // Growing in place:
    let mut buf = String::with_capacity(16);
    buf.push_str("abc");
    buf.push('!');
    println!("{buf} (len {}, capacity {})", buf.len(), buf.capacity());

    // Rule of thumb for signatures:
    //   parameter you only read      -> &str
    //   parameter you need to keep   -> String (let the caller decide to clone)
    //   return value you created     -> String
    //   return a piece of an input   -> &str (needs lifetimes: step 08)
}
