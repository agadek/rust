//! Implementation exercises for step 07: iterator pipelines, implementing
//! `Iterator`, closures (`Fn`, `FnMut`, `FnOnce`), and collections.
//!
//! Try to write each one as a single iterator chain first. Fall back to a
//! loop if the chain gets unreadable; both are idiomatic.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::num::ParseIntError;

// ---------------------------------------------------------------------------
// 1. Pipelines.
// ---------------------------------------------------------------------------

/// Word counts, case-insensitive, words split on anything that isn't
/// alphanumeric. Sorted by count descending, then word ascending.
/// `"the cat. The hat!"` → `[("the", 2), ("cat", 1), ("hat", 1)]`.
///
/// Scala: `words.groupMapReduce(identity)(_ => 1)(_ + _).toList.sortBy(..)`.
/// Rust: fold into a `HashMap` with `*map.entry(w).or_insert(0) += 1`,
/// then `into_iter().collect::<Vec<_>>()` and `sort_by`.
pub fn word_frequencies(text: &str) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for w in text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
        *counts.entry(w.to_lowercase()).or_insert(0) += 1;
    }
    let mut out: Vec<(String, usize)> = counts.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// Groups words by length. Within a group, keep input order.
/// (The `'a` says the output borrows from the same strings as the input;
/// step 08 explains lifetimes. Just keep it as written.)
/// `BTreeMap` keeps keys sorted, which makes the result deterministic.
pub fn group_by_len<'a>(words: &[&'a str]) -> BTreeMap<usize, Vec<&'a str>> {
    let mut groups: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    for w in words {
        groups.entry(w.len()).or_default().push(w);
    }
    groups
}

/// Parses all, failing on the first bad one (Scala's `traverse`).
pub fn parse_all(xs: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    xs.iter().map(|s| s.parse()).collect()
}

/// Elements of `a` that are not in `b`, in `a`'s order, without duplicates.
/// Hint: build a `HashSet` from `b`; use another one to track what you've emitted.
pub fn difference(a: &[i32], b: &[i32]) -> Vec<i32> {
    let exclude: HashSet<&i32> = b.iter().collect();
    let mut seen = HashSet::new();
    a.iter().filter(|x| !exclude.contains(x) && seen.insert(**x)).copied().collect()
}

/// Pairs each element with the next: `[1, 4, 9]` → `[3, 5]` (differences).
/// Hint: `windows(2)` or `zip` with `skip(1)`.
pub fn deltas(xs: &[i64]) -> Vec<i64> {
    xs.windows(2).map(|w| w[1] - w[0]).collect()
}

/// The `n` items with the largest key, largest first. Takes ownership of
/// `items` and returns some of them: no cloning needed. Generic over the item
/// and key types, with the key computed by a closure.
pub fn top_n_by<T, K: Ord>(items: Vec<T>, n: usize, key: impl Fn(&T) -> K) -> Vec<T> {
    let mut items = items;
    items.sort_by_key(|x| std::cmp::Reverse(key(x)));
    items.truncate(n);
    items
}

// ---------------------------------------------------------------------------
// 2. Implementing Iterator.
// ---------------------------------------------------------------------------

/// Infinite Fibonacci sequence: 0, 1, 1, 2, 3, 5, ...
pub struct Fibonacci {
    curr: u64,
    next: u64,
}

impl Fibonacci {
    pub fn new() -> Self {
        Fibonacci { curr: 0, next: 1 }
    }
}

impl Default for Fibonacci {
    fn default() -> Self {
        Self::new()
    }
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let out = self.curr;
        self.curr = self.next;
        self.next += out;
        Some(out)
    }
}

/// Sum of the even Fibonacci numbers below `limit` (Project Euler #2).
/// One chain: `Fibonacci::new().take_while(..).filter(..).sum()`.
pub fn even_fib_sum(limit: u64) -> u64 {
    Fibonacci::new().take_while(|&f| f < limit).filter(|f| f % 2 == 0).sum()
}

// ---------------------------------------------------------------------------
// 3. Closures.
// ---------------------------------------------------------------------------

/// Returns a closure that counts its calls: 1, 2, 3, ...
/// It must own its state (`move`), and calling it mutates that state, so its
/// type is `impl FnMut() -> u32`.
pub fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

/// Function composition: `compose(f, g)(x) == g(f(x))` (Scala's `f andThen g`).
pub fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

/// Applies `f` to `x` `n` times.
pub fn apply_n<F: Fn(i64) -> i64>(f: F, n: usize, x: i64) -> i64 {
    (0..n).fold(x, |acc, _| f(acc))
}

/// A tiny event bus: handlers are boxed closures stored in a Vec.
/// `Box<dyn Fn(&str) -> String>` lets closures of different types live together.
type Handler = Box<dyn Fn(&str) -> String>;

#[derive(Default)]
pub struct EventBus {
    handlers: Vec<Handler>,
}

impl EventBus {
    pub fn subscribe(&mut self, handler: impl Fn(&str) -> String + 'static) {
        self.handlers.push(Box::new(handler));
    }

    /// Calls every handler with `event`, collecting their outputs in order.
    pub fn publish(&self, event: &str) -> Vec<String> {
        self.handlers.iter().map(|h| h(event)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frequencies() {
        let got = word_frequencies("the cat. The hat! a cat");
        assert_eq!(
            got,
            vec![("cat".to_string(), 2), ("the".to_string(), 2), ("a".to_string(), 1), ("hat".to_string(), 1)]
        );
    }

    #[test]
    fn grouping() {
        let g = group_by_len(&["hi", "abc", "yo", "a"]);
        assert_eq!(g.get(&2), Some(&vec!["hi", "yo"]));
        assert_eq!(g.keys().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test]
    fn parsing() {
        assert_eq!(parse_all(&["1", "2"]), Ok(vec![1, 2]));
        assert!(parse_all(&["1", "x"]).is_err());
    }

    #[test]
    fn diffs() {
        assert_eq!(difference(&[1, 2, 3, 2, 4, 1], &[3]), vec![1, 2, 4]);
        assert_eq!(deltas(&[1, 4, 9, 16]), vec![3, 5, 7]);
        assert_eq!(deltas(&[1]), Vec::<i64>::new());
    }

    #[test]
    fn top_n() {
        let words = vec!["a".to_string(), "abcd".to_string(), "ab".to_string(), "abc".to_string()];
        assert_eq!(top_n_by(words, 2, |w| w.len()), vec!["abcd", "abc"]);
        assert_eq!(top_n_by(vec![3, 1, 2], 10, |x| -x), vec![1, 2, 3]);
    }

    #[test]
    fn fibonacci() {
        let first: Vec<u64> = Fibonacci::new().take(8).collect();
        assert_eq!(first, vec![0, 1, 1, 2, 3, 5, 8, 13]);
        assert_eq!(even_fib_sum(4_000_000), 4_613_732);
    }

    #[test]
    fn closures() {
        let mut c = make_counter();
        assert_eq!((c(), c(), c()), (1, 2, 3));
        let mut other = make_counter();
        assert_eq!(other(), 1, "each counter has its own state");

        let inc_then_double = compose(|x: i32| x + 1, |x: i32| x * 2);
        assert_eq!(inc_then_double(4), 10);
        let to_len = compose(|s: &str| s.trim(), |s: &str| s.len());
        assert_eq!(to_len("  abc "), 3);

        assert_eq!(apply_n(|x| x * 2, 10, 1), 1024);
        let offset = 7;
        assert_eq!(apply_n(|x| x + offset, 3, 0), 21);
    }

    #[test]
    fn event_bus() {
        let mut bus = EventBus::default();
        let prefix = String::from("log");
        bus.subscribe(move |e| format!("{prefix}: {e}"));
        bus.subscribe(|e| e.to_uppercase());
        assert_eq!(bus.publish("saved"), vec!["log: saved", "SAVED"]);
    }
}
