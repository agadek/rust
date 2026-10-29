//! Worked example 01: measure first. Debug vs release, timing, black_box.
//!
//! Run it twice and compare:
//!   cargo run -p step14_performance_and_unsafe --example ex01_measuring
//!   cargo run --release -p step14_performance_and_unsafe --example ex01_measuring
//!
//! Notes for JVM people:
//! - No JIT and no warmup: the release build is already fully optimized
//!   ahead of time (LLVM). But debug builds are unoptimized and can be
//!   10x to 50x slower. Never benchmark a debug build.
//! - `std::hint::black_box` stops the optimizer from deleting work whose
//!   result is unused (JMH's Blackhole).
//! - For real benchmarks use criterion (`cargo bench`, see benches/words.rs):
//!   it handles warmup, statistics and regressions like JMH.
//! - Profilers: `cargo flamegraph`, `samply`, `perf`, Instruments on macOS.

use std::hint::black_box;
use std::time::Instant;

fn sum_of_squares_loop(n: u64) -> u64 {
    let mut total = 0u64;
    for i in 0..n {
        total = total.wrapping_add(i * i);
    }
    total
}

fn sum_of_squares_iter(n: u64) -> u64 {
    (0..n).map(|i| i * i).fold(0u64, u64::wrapping_add)
}

fn time<R>(label: &str, f: impl Fn() -> R) -> R {
    let start = Instant::now();
    let mut r = f();
    for _ in 0..9 {
        r = f();
    }
    println!("{label:<28} {:>10.3?} per run", start.elapsed() / 10);
    r
}

fn main() {
    let n = black_box(20_000_000);
    println!("profile: {}", if cfg!(debug_assertions) { "DEBUG (slow!)" } else { "release" });
    let a = time("for loop", || sum_of_squares_loop(n));
    let b = time("iterator chain", || sum_of_squares_iter(n));
    assert_eq!(a, b);
    // In release mode both compile to the same machine code: iterators are a
    // zero-cost abstraction. In debug mode the iterator version is slower.

    let v: Vec<u64> = (0..n).collect();
    time("sum over Vec", || v.iter().sum::<u64>());
    let list: std::collections::LinkedList<u64> = (0..n / 10).collect();
    time("sum over LinkedList (n/10)", || list.iter().sum::<u64>());
    // Contiguous memory wins by a lot: cache locality matters more than
    // big-O constants. Prefer Vec unless you've measured otherwise.
}
