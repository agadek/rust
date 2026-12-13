//! Worked example 03: control flow, all of it expression-based.
//!
//! Run it:   cargo run -p step01_syntax_and_structs --example ex03_control_flow

fn classify(n: i32) -> &'static str {
    // `if` is an expression; both branches must have the same type.
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    }
}

fn main() {
    for n in [-3, 0, 7] {
        println!("{n} is {}", classify(n));
    }

    // Ranges: `a..b` excludes b (like `until`), `a..=b` includes it (like `to`).
    let squares: Vec<u32> = (1..=5).map(|i| i * i).collect();
    println!("squares = {squares:?}");

    // `for` works on anything that implements IntoIterator.
    for (i, s) in ["a", "b", "c"].iter().enumerate() {
        println!("{i}: {s}");
    }

    // `loop` can return a value with `break value`.
    let mut attempts = 0;
    let found = loop {
        attempts += 1;
        if attempts * attempts > 50 {
            break attempts;
        }
    };
    println!("first n with n*n > 50 is {found}");

    // Labeled breaks get you out of nested loops without flags.
    let grid = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    let target = 5;
    let mut position = None;
    'outer: for (r, row) in grid.iter().enumerate() {
        for (c, value) in row.iter().enumerate() {
            if *value == target {
                position = Some((r, c));
                break 'outer;
            }
        }
    }
    println!("{target} found at {position:?}");

    // `while` and `while let` (the latter pops until the Option is None).
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("popped {top}");
    }

    // `match` is covered in step 02; here's a taste: it's Scala's `match`.
    let description = match found {
        0 => "none",
        1..=5 => "a few",
        _ => "many",
    };
    println!("{description}");
}
