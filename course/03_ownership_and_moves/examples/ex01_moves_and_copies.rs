//! Worked example 01: moves, copies and clones.
//!
//! Run it:   cargo run -p step03_ownership_and_moves --example ex01_moves_and_copies
//!
//! The three rules:
//!   1. Each value has exactly one owner (a variable, a field, a collection slot).
//!   2. Assigning or passing by value *moves* ownership. The old name is dead.
//!   3. When the owner goes out of scope, the value is dropped (freed) right there.
//!
//! Try un-commenting the lines marked `// ERROR` one at a time and read the
//! compiler's explanation. That is the most valuable part of this example.

#![allow(clippy::vec_init_then_push, clippy::useless_vec)] // written out step by step on purpose

fn takes_ownership(s: String) -> usize {
    s.len()
} // `s` is dropped here: its heap buffer is freed

fn gives_back(s: String) -> String {
    s // ownership moves out to the caller
}

fn main() {
    // --- Move ----------------------------------------------------------------
    let s1 = String::from("hello"); // s1 owns a heap buffer
    let s2 = s1; // ownership moves to s2; no copy of the buffer happens
    // println!("{s1}"); // ERROR E0382: borrow of moved value: `s1`
    println!("s2 = {s2}");

    // Why? If both s1 and s2 owned the buffer, both would free it (double free).
    // The JVM avoids that with a GC. Rust avoids it by having exactly one owner.

    // --- Moving into and out of functions ------------------------------------------
    let n = takes_ownership(s2);
    // println!("{s2}"); // ERROR: s2 was moved into the function
    println!("length was {n}");

    let s3 = gives_back(String::from("round trip"));
    println!("got back: {s3}");

    // --- Copy types ------------------------------------------------------------
    // Simple stack-only types implement `Copy`: assignment copies the bits and
    // both names stay valid. Integers, floats, bool, char, shared references
    // `&T`, and tuples/arrays of Copy types.
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}"); // fine: i32 is Copy

    #[derive(Debug, Clone, Copy)]
    struct Point {
        x: i32,
        y: i32,
    }
    let p = Point { x: 1, y: 2 };
    let q = p; // copied because we derived Copy
    println!("{p:?} {q:?}");
    // A type can only be Copy if all its fields are Copy: a struct with a
    // String field can't be (it would need a deep copy).

    // --- Clone: an explicit, possibly expensive copy -------------------------------
    let original = vec![String::from("a"), String::from("b")];
    let copy = original.clone(); // allocates a new Vec and new Strings
    println!("{original:?} {copy:?}");

    // --- Moving into collections and structs -------------------------------------------
    let name = String::from("Ferris");
    let mut names = Vec::new();
    names.push(name); // `name` moved into the vector
    // println!("{name}"); // ERROR
    println!("{names:?}");

    // --- Moves are per-binding, and the compiler tracks control flow --------------
    let maybe = String::from("maybe moved");
    if names.len() > 5 {
        drop(maybe); // moved only on this branch
    } else {
        println!("still own it: {maybe}");
    }
    // println!("{maybe}"); // ERROR: "value used after being moved" on some path

    // --- Partial moves out of a struct -----------------------------------------
    struct User {
        name: String,
        age: u32,
    }
    let u = User { name: String::from("Ada"), age: 36 };
    let User { name, age } = u; // destructuring moves `name` out, copies `age`
    println!("{name} is {age}");
    // println!("{}", u.name); // ERROR: partially moved
    println!("but Copy fields are still readable: {}", u.age);

    // --- Shadowing does not drop ----------------------------------------------
    let v = vec![1, 2, 3];
    let v = v.len(); // the Vec is *moved* into .len()? No: .len() borrows.
    // The old Vec is now unreachable but lives until the end of the scope.
    println!("v = {v}");
}
