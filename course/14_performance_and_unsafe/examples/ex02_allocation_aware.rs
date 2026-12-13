//! Worked example 02: writing allocation-aware Rust.
//!
//! Run it:   cargo run --release -p step14_performance_and_unsafe --example ex02_allocation_aware
//!
//! On the JVM, allocation is cheap (bump pointer) and the GC cleans up.
//! In Rust each heap allocation is a call into the allocator, and each one
//! is freed individually. It's still fast, but in hot loops the number of
//! allocations is often THE performance metric. Habits that help:

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::Write as _;

// 1. Borrow instead of cloning. Take &str / &[T]; return borrowed slices
//    when the data already exists.
fn domain(email: &str) -> Option<&str> {
    email.split_once('@').map(|(_, d)| d)
}

// 2. Pre-size collections when you know (or can estimate) the size.
fn squares(n: usize) -> Vec<u64> {
    let mut v = Vec::with_capacity(n);
    v.extend((0..n as u64).map(|i| i * i));
    v
}

// 3. Reuse buffers across iterations: clear() keeps the capacity.
fn render_rows(rows: &[(u32, &str)]) -> usize {
    let mut line = String::new();
    let mut total = 0;
    for (id, name) in rows {
        line.clear();
        write!(line, "{id:>5} | {name}").unwrap(); // no new String per row
        total += line.len();
    }
    total
}

// 4. Cow: allocate only on the path that needs to.
fn sanitize(input: &str) -> Cow<'_, str> {
    if input.chars().all(|c| c.is_ascii_alphanumeric()) {
        Cow::Borrowed(input)
    } else {
        Cow::Owned(input.chars().filter(char::is_ascii_alphanumeric).collect())
    }
}

// 5. Look up String-keyed maps with &str (no temporary String).
fn price(menu: &HashMap<String, u32>, item: &str) -> Option<u32> {
    menu.get(item).copied()
}

// 6. Iterate instead of collecting intermediate Vecs.
fn sum_of_even_squares(xs: &[u64]) -> u64 {
    xs.iter().filter(|x| *x % 2 == 0).map(|x| x * x).sum() // zero allocations
}

fn main() {
    println!("{:?}", domain("ada@example.com"));
    println!("{}", squares(5).len());
    println!("{}", render_rows(&[(1, "ada"), (2, "grace")]));
    for s in ["plain42", "needs cleaning!"] {
        let c = sanitize(s);
        println!("{c} ({})", if matches!(c, Cow::Borrowed(_)) { "borrowed" } else { "allocated" });
    }
    let menu: HashMap<String, u32> = [("tea".to_string(), 3)].into();
    println!("{:?}", price(&menu, "tea"));
    println!("{}", sum_of_even_squares(&[1, 2, 3, 4]));

    // Sizes of common types, to build intuition (64-bit):
    use std::mem::size_of;
    println!(
        "String {} B, &str {} B, Vec<u8> {} B, Option<Box<u8>> {} B, Option<u32> {} B",
        size_of::<String>(),
        size_of::<&str>(),
        size_of::<Vec<u8>>(),
        size_of::<Option<Box<u8>>>(),
        size_of::<Option<u32>>()
    );
    // Option<Box<T>> is the same size as Box<T>: None uses the null pointer
    // ("niche optimization"). No boxing overhead for Option, unlike the JVM.
}
