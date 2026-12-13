//! Worked example 03: what common macros expand to.
//!
//! Run it:   cargo run -p step13_macros --example ex03_how_macros_expand
//!
//! Install `cargo install cargo-expand` and run
//!   cargo expand -p step13_macros --example ex03_how_macros_expand
//! to see the real expansion of this file. Below are simplified versions.

use std::fmt::Write as _;

#[derive(Debug, Clone, PartialEq)] // expands to three `impl` blocks
struct Pair {
    a: i32,
    b: String,
}

// Roughly what `#[derive(PartialEq)]` generated above:
//
//   impl PartialEq for Pair {
//       fn eq(&self, other: &Pair) -> bool {
//           self.a == other.a && self.b == other.b
//       }
//   }

fn main() {
    // `vec![1, 2, 3]` expands to roughly:
    //   <[_]>::into_vec(Box::new([1, 2, 3]))
    let v = vec![1, 2, 3];

    // `println!("{} {x}", a)` expands to a call with a pre-parsed format
    // string. The format string is checked at compile time: a missing
    // argument or a type without Display is a compile error, not a runtime one.
    let x = 5;
    println!("{:?} {x}", v);

    // `write!` is println! into anything implementing fmt::Write / io::Write.
    let mut s = String::new();
    write!(s, "{}-{}", 1, 2).unwrap();
    println!("{s}");

    // `assert_eq!(a, b)` expands to a match that compares and, on failure,
    // panics with both values' Debug output.
    let p = Pair { a: 1, b: "x".into() };
    assert_eq!(p.clone(), p);

    // `?` is not a macro, but it desugars similarly:
    //   match expr { Ok(v) => v, Err(e) => return Err(From::from(e)) }

    // `matches!(v, pat)` expands to: match v { pat => true, _ => false }
    println!("{}", matches!(p, Pair { a: 1, .. }));

    // When to write your own macro: repetitive *syntax* that functions and
    // generics can't remove (DSLs, implementing a trait for many types,
    // test tables). Try a function or a generic first; macros are harder
    // to read, document and debug.
}
