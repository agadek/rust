//! Bug 03: compiles, but the test fails (and in other circumstances it
//! might pass, which is worse: a flaky test).
//!
//! `HashMap` iteration order is unspecified and randomized per process
//! (to resist hash-flooding attacks). Code that depends on it is a bug.
//! Use a `BTreeMap` for sorted keys, or keep a `Vec` when you need
//! insertion order (or the `indexmap` crate).

use std::collections::BTreeMap;

pub fn tally(words: &[&str]) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for w in words {
        *counts.entry(w.to_string()).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

/// The result must be sorted by word.
#[test]
fn tally_is_sorted() {
    let alphabet: Vec<String> = ('a'..='z').map(|c| c.to_string()).collect();
    let words: Vec<&str> = alphabet.iter().rev().map(String::as_str).collect();
    let got: Vec<String> = tally(&words).into_iter().map(|(w, _)| w).collect();
    assert_eq!(got, alphabet);
}
