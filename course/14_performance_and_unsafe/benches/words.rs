//! Criterion benchmark (Scala: JMH). Run with:
//!   cargo bench -p step14_performance_and_unsafe
//! Then open target/criterion/report/index.html.
//!
//! Compares your allocation-aware `count_distinct_words` with a naive
//! version that allocates a String per word.

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use std::collections::HashSet;
use step14_performance_and_unsafe::exercises::count_distinct_words;

fn naive(text: &str) -> usize {
    let set: HashSet<String> = text.split_whitespace().map(|w| w.to_string()).collect();
    set.len()
}

fn bench(c: &mut Criterion) {
    let text: String = (0..20_000).map(|i| format!("word{} ", i % 5000)).collect();
    c.bench_function("naive (String per word)", |b| b.iter(|| naive(black_box(&text))));
    c.bench_function("borrowed (&str per word)", |b| b.iter(|| count_distinct_words(black_box(&text))));
}

criterion_group!(benches, bench);
criterion_main!(benches);
