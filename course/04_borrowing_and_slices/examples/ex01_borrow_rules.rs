//! Worked example 01: the borrowing rules.
//!
//! Run it:   cargo run -p step04_borrowing_and_slices --example ex01_borrow_rules
//!
//! At any moment, for a given value, you may have EITHER
//!   - any number of shared borrows `&T` (read-only), OR
//!   - exactly one mutable borrow `&mut T`,
//!
//! and every borrow must end before the owner is dropped or moved.
//!
//! "Aliasing XOR mutability." It's the same idea as a read-write lock,
//! enforced at compile time. It is also why step 11 (threads) needs almost no
//! new concepts.

fn len_of(s: &str) -> usize {
    // borrows, doesn't own: nothing is dropped at the end.
    // (`&str` rather than `&String`: a `&String` argument converts automatically.)
    s.len()
}

fn add_exclamation(s: &mut String) {
    s.push('!');
}

fn main() {
    // --- Shared borrows ----------------------------------------------------
    let s = String::from("hello");
    let r1 = &s;
    let r2 = &s; // as many readers as you like
    println!("{r1} {r2} len={}", len_of(&s));
    println!("still own s: {s}");

    // --- Mutable borrow ----------------------------------------------------
    let mut t = String::from("hey");
    add_exclamation(&mut t); // explicit `&mut` at the call site: you can see mutation
    println!("{t}");

    // --- Borrows end at their last use (non-lexical lifetimes) -------------
    let mut v = vec![1, 2, 3];
    let first = &v[0]; // shared borrow of v starts
    println!("first = {first}"); // ... and ends here, its last use
    v.push(4); // so a mutable borrow is fine now
    // println!("{first}"); // ERROR E0502 if you un-comment: the shared borrow
    //                      // would have to live across the push.
    println!("{v:?}");

    // Why does the compiler care? `push` may reallocate the buffer, which
    // would leave `first` pointing at freed memory. In Java the GC keeps the
    // old array alive, so you'd silently read stale data instead.

    // --- Method calls borrow automatically ---------------------------------
    // `v.len()` is `Vec::len(&v)`, `v.push(5)` is `Vec::push(&mut v, 5)`.
    // The compiler inserts `&`/`&mut`/`*` on the receiver for you.
    v.push(5);
    println!("len = {}", v.len());

    // --- Dereferencing ------------------------------------------------------
    let mut n = 10;
    let r = &mut n;
    *r += 1; // `*` to reach the value behind a reference
    println!("n = {n}");

    // Comparisons and printing see through references, arithmetic often does too:
    let a = 3;
    let ra = &a;
    println!("{}", *ra + 1 == ra + 1);

    // --- Reborrowing --------------------------------------------------------
    // Passing `&mut T` to a function doesn't move it away permanently: the
    // compiler creates a shorter "reborrow" for the call.
    let mut text = String::new();
    let handle = &mut text;
    add_exclamation(handle); // reborrow: &mut *handle
    add_exclamation(handle); // still usable
    println!("{text}");

    // --- Iterating: three flavours ------------------------------------------
    let mut scores = vec![10, 20, 30];
    for s in &scores {
        // s: &i32 (same as scores.iter())
        print!("{s} ");
    }
    for s in &mut scores {
        // s: &mut i32 (scores.iter_mut())
        *s += 1;
    }
    for s in scores {
        // s: i32, and `scores` is consumed (scores.into_iter())
        print!("{s} ");
    }
    println!();
    // println!("{scores:?}"); // ERROR: moved by the last loop
}
