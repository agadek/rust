//! Implementation exercises for step 04: `&T`, `&mut T`, slices, and
//! milestone M2 (an in-memory key-value store).

use std::collections::HashMap;
// ---------------------------------------------------------------------------
// 1. Shared slices: read-only views. Return sub-slices, never copies.
// ---------------------------------------------------------------------------

/// The first word of `s` (up to the first whitespace), as a slice of `s`.
/// `"  hello world"` → `"hello"`; `""` → `""`.
pub fn first_word(s: &str) -> &str {
    let trimmed = s.trim_start();
    let Some(f) = trimmed.find(' ') else {
        return trimmed;
    };
    &trimmed[0..f]
}

/// `first_word_alt`, splitting on any whitespace (spaces, tabs, newlines).
///
/// Yours uses `find(' ')`, so `"hello\tworld"` comes back whole.
/// `split_whitespace` already skips leading whitespace and yields slices of
/// `s`, so the result is still a borrowed view, not a copy.
pub fn first_word_alt(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

/// The longest run of equal consecutive elements, as a sub-slice of `xs`.
/// On ties the first run wins. `[1, 2, 2, 3, 3, 3, 2]` → `[3, 3, 3]`.
/// Hint: track the start index of the current run and of the best run.
pub fn longest_run(xs: &[i32]) -> &[i32] {
    #[derive(Debug, Clone, Copy)]
    struct State {
        start: usize,
        end: usize,
        value: i32,
    }
    impl State {
        fn len(&self) -> usize {
            self.end - self.start + 1
        }
    }

    if xs.is_empty() {
        return &[];
    }
    let mut best: State = State { start: 0, end: 0, value: xs[0] };
    let mut current: State = State { start: 0, end: 0, value: xs[0] };

    for (index, &elem) in xs.iter().enumerate() {
        if elem == current.value {
            current.end = index;
        } else if current.len() > best.len() {
            best = current;
            current = State { start: index, end: index, value: elem };
        } else {
            current = State { start: index, end: index, value: elem };
        }
    }

    if best.len() >= current.len() { &xs[best.start..=best.end] } else { &xs[current.start..=current.end] }
}

/// `longest_run_alt` with two indices instead of a `State` struct.
///
/// The idea: `start` is where the current run began. When the value changes
/// (or the input ends), the run `start..i` is complete, so compare it with the
/// best so far. Using `>` (not `>=`) keeps the first run on ties.
pub fn longest_run_alt(xs: &[i32]) -> &[i32] {
    let (mut best_start, mut best_len) = (0, 0);
    let mut start = 0;
    for i in 1..=xs.len() {
        // `i == xs.len()` closes the last run; `||` short-circuits so
        // `xs[i]` is never read out of bounds.
        if i == xs.len() || xs[i] != xs[start] {
            if i - start > best_len {
                (best_start, best_len) = (start, i - start);
            }
            start = i;
        }
    }
    &xs[best_start..best_start + best_len]
}

/// Another way to see it: `chunk_by` groups consecutive equal elements into
/// sub-slices (Rust 1.77+). `max_by_key` returns the *last* maximum on ties,
/// so `rev()` first to get the first one.
pub fn longest_run_chunk_by_alt(xs: &[i32]) -> &[i32] {
    xs.chunk_by(|a, b| a == b).rev().max_by_key(|run| run.len()).unwrap_or(&[])
}

/// Splits `xs` into the part before the first negative number and the rest
/// (starting at that number). No negatives → `(xs, &[])`.
/// Hint: `iter().position(..)` and `split_at`.
pub fn split_at_first_negative(xs: &[i32]) -> (&[i32], &[i32]) {
    let Some(z) = xs.iter().position(|elem| *elem < 0) else { return (xs, &[]) };
    xs.split_at(z)
}

// ---------------------------------------------------------------------------
// 2. Mutable slices: change data in place, no allocation.
// ---------------------------------------------------------------------------

/// Scales every value so the largest absolute value becomes 1.0.
/// Leaves an all-zero (or empty) slice unchanged.
pub fn normalize(xs: &mut [f64]) {
    match xs.iter().map(|elem| elem.abs()).max_by(|d, dd| d.total_cmp(dd)) {
        None | Some(0.0) => (),
        Some(max) => {
            // let _ = format ! ("max {max}");
            let scale = 1.0 / max.abs();
            for x in xs {
                *x *= scale;
            }
        }
    }
}

/// `normalize_alt` with an early-return guard instead of `match`.
///
/// `fold(0.0, f64::max)` gives the largest absolute value and returns 0.0 for
/// an empty slice, so one check covers both "empty" and "all zeros".
/// `max` is already positive, so no second `.abs()` is needed.
pub fn normalize_alt(xs: &mut [f64]) {
    let max = xs.iter().map(|x| x.abs()).fold(0.0, f64::max);
    if max == 0.0 {
        return;
    }
    for x in xs.iter_mut() {
        *x /= max;
    }
}

/// Reverses `xs` in place using only `xs.swap(i, j)` (don't call `reverse`).
pub fn reverse_in_place(xs: &mut [i32]) {
    let len = xs.len();
    for i in 0..len / 2 {
        xs.swap(i, len - i - 1);
    }
}

/// `reverse_in_place_alt` with two pointers moving towards each other.
/// Same result as yours; some people find `i < j` easier to reason about
/// than `len - i - 1`.
pub fn reverse_in_place_alt(xs: &mut [i32]) {
    if xs.is_empty() {
        return;
    }
    let (mut i, mut j) = (0, xs.len() - 1);
    while i < j {
        xs.swap(i, j);
        i += 1;
        j -= 1;
    }
}

/// Rotates left by `k` in place: `[1,2,3,4,5]`, k=2 → `[3,4,5,1,2]`.
/// Use the triple-reverse trick with your `reverse_in_place` on sub-slices
/// (`&mut xs[..k]`), not `rotate_left`. `k` may exceed the length.
pub fn rotate_left(xs: &mut [i32], k: usize) {
    if xs.is_empty() {
        return;
    }
    let len = xs.len();
    let modulo_k = k % xs.len();

    println!("len: {len:?}");
    println!("modulo_k: {modulo_k:?}");
    println!("rotate_left: {xs:?}");

    reverse_in_place(&mut xs[..modulo_k]);
    println!("rotate_left: {xs:?}");

    reverse_in_place(&mut xs[modulo_k..]);
    let slice = &xs[modulo_k..];
    println!("rotate_left: {slice:?}");
    println!("rotate_left: {xs:?}");

    reverse_in_place(&mut xs[..]);
    println!("rotate_left: {xs:?}");
}

/// `rotate_left_alt` without the debug prints.
///
/// The triple-reverse trick: reverse the first `k`, reverse the rest, then
/// reverse everything. `[1,2 | 3,4,5]` → `[2,1 | 5,4,3]` → `[3,4,5,1,2]`.
pub fn rotate_left_alt(xs: &mut [i32], k: usize) {
    if xs.is_empty() {
        return;
    }
    let k = k % xs.len();
    reverse_in_place_alt(&mut xs[..k]);
    reverse_in_place_alt(&mut xs[k..]);
    reverse_in_place_alt(xs);
}

/// Adds the second half of `xs` element-wise into the first half.
/// `[1, 2, 10, 20]` → `[11, 22, 10, 20]`. For odd lengths, the middle element
/// belongs to the second half and is ignored: `[1, 2, 5, 10, 20]` → `[11, 22, 5, 10, 20]`
/// (pair `xs[i]` with `xs[len - half + i]`, where `half = len / 2`).
/// You need two `&mut`/`&` views at once: `split_at_mut`.
pub fn fold_halves(xs: &mut [i32]) {
    let size = xs.len();
    let half = size / 2;
    for i in 0..half {
        xs[i] += xs[size - half + i];
    }
}

/// `fold_halves_alt` with `split_at_mut`, as the exercise intended.
///
/// Yours (`xs[i] += xs[j]`) works because `i32` is `Copy`: the right side is
/// read into a temporary before the left side is borrowed mutably. With a
/// non-`Copy` type (say `String` and `push_str(&xs[j])`) indexing would hit
/// E0502, and `split_at_mut` is the way out: two non-overlapping views.
pub fn fold_halves_alt(xs: &mut [i32]) {
    let half = xs.len() / 2;
    let (front, back) = xs.split_at_mut(xs.len() - half);
    // `back` is the last `half` elements; the middle (odd length) stays in
    // `front` but zip stops after `half` pairs, so it's left alone.
    for (a, b) in front.iter_mut().zip(back.iter()) {
        *a += *b;
    }
}

/// The same with `String`s, to show why `split_at_mut` matters.
/// Try rewriting it with `xs[i].push_str(&xs[j])`: it won't compile.
pub fn fold_halves_strings_alt(xs: &mut [String]) {
    let half = xs.len() / 2;
    let (front, back) = xs.split_at_mut(xs.len() - half);
    for (a, b) in front.iter_mut().zip(back.iter()) {
        a.push_str(b);
    }
}

// ---------------------------------------------------------------------------
// 3. Milestone M2: an in-memory key-value store.
//
// Decide carefully which methods take `&self` and which `&mut self`. The
// signatures below are given; the bodies are yours.
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct KvStore {
    map: HashMap<String, String>,
}

impl KvStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts or overwrites. Takes owned Strings: the store must own its data.
    pub fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }

    /// Borrowed lookup: returns a view into the store, no allocation.
    /// Note the parameter is `&str` even though keys are `String`s:
    /// `HashMap<String, _>::get` accepts `&str` thanks to the `Borrow` trait.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(|s| s.as_str())
    }

    /// Removes and returns the value, handing ownership to the caller.
    pub fn remove(&mut self, key: &str) -> Option<String> {
        self.map.remove(key)
    }

    /// Appends `suffix` to the value at `key`, creating it if missing.
    /// Use the entry API: `self.map.entry(..).or_default().push_str(..)`.
    pub fn append(&mut self, key: &str, suffix: &str) {
        self.map.entry(key.to_string()).or_default().push_str(suffix);
    }

    /// Keys in sorted order, borrowed from the store.
    pub fn keys_sorted(&self) -> Vec<&str> {
        let mut s = self.map.keys().map(|s| s.as_str()).collect::<Vec<_>>();
        s.sort();
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(first_word("  hello world"), "hello");
        assert_eq!(first_word(""), "");
        let s = String::from("borrowed view");
        let w = first_word(&s);
        assert_eq!(w.as_ptr(), s.as_ptr(), "must be a slice of the input, not a copy");
    }

    #[test]
    fn runs() {
        assert_eq!(longest_run(&[1, 2, 2, 3, 3, 3, 2]), &[3, 3, 3]);
        assert_eq!(longest_run(&[5, 5, 1, 1]), &[5, 5]);
        assert_eq!(longest_run(&[7]), &[7]);
        assert_eq!(longest_run(&[]), &[] as &[i32]);
    }

    #[test]
    fn split_negative() {
        assert_eq!(split_at_first_negative(&[1, 2, -3, 4]), (&[1, 2][..], &[-3, 4][..]));
        assert_eq!(split_at_first_negative(&[1, 2]), (&[1, 2][..], &[][..]));
    }

    #[test]
    fn normalizes() {
        let mut v = [2.0, -4.0, 1.0];
        normalize(&mut v);
        assert_eq!(v, [0.5, -1.0, 0.25]);
        let mut z = [0.0, 0.0];
        normalize(&mut z);
        assert_eq!(z, [0.0, 0.0]);
    }

    #[test]
    fn reverses_and_rotates() {
        let mut v = [1, 2, 3, 4, 5];
        reverse_in_place(&mut v);
        assert_eq!(v, [5, 4, 3, 2, 1]);
        let mut v = [1, 2, 3, 4, 5];
        rotate_left(&mut v, 2);
        assert_eq!(v, [3, 4, 5, 1, 2]);
        let mut v = [1, 2, 3];
        rotate_left(&mut v, 7);
        assert_eq!(v, [2, 3, 1]);
        let mut e: [i32; 0] = [];
        rotate_left(&mut e, 3);
    }

    #[test]
    fn folds() {
        let mut v = [1, 2, 10, 20];
        fold_halves(&mut v);
        assert_eq!(v, [11, 22, 10, 20]);
        let mut v = [1, 2, 5, 10, 20];
        fold_halves(&mut v);
        assert_eq!(v, [11, 22, 5, 10, 20]);
    }

    #[test]
    fn kv_store() {
        let mut kv = KvStore::new();
        kv.set("b".into(), "2".into());
        kv.set("a".into(), "1".into());
        assert_eq!(kv.get("a"), Some("1"));
        kv.set("a".into(), "one".into());
        assert_eq!(kv.get("a"), Some("one"));
        kv.append("a", "!");
        kv.append("c", "new");
        assert_eq!(kv.get("a"), Some("one!"));
        assert_eq!(kv.get("c"), Some("new"));
        assert_eq!(kv.keys_sorted(), vec!["a", "b", "c"]);
        assert_eq!(kv.remove("b"), Some("2".to_string()));
        assert_eq!(kv.get("b"), None);
    }

    // --- `_alt` versions: the same checks, plus the cases where they differ ---

    #[test]
    fn words_alt() {
        assert_eq!(first_word_alt("  hello world"), "hello");
        assert_eq!(first_word_alt(""), "");
        assert_eq!(first_word_alt("hello\tworld"), "hello");
        assert_eq!(first_word("hello\tworld"), "hello\tworld"); // the difference
        let s = String::from("borrowed view");
        assert_eq!(first_word_alt(&s).as_ptr(), s.as_ptr());
    }

    #[test]
    fn runs_alt() {
        for f in [longest_run_alt, longest_run_chunk_by_alt] {
            assert_eq!(f(&[1, 2, 2, 3, 3, 3, 2]), &[3, 3, 3]);
            assert_eq!(f(&[5, 5, 1, 1]), &[5, 5]);
            assert_eq!(f(&[7]), &[7]);
            assert_eq!(f(&[1, 2, 2]), &[2, 2]);
            assert_eq!(f(&[]), &[] as &[i32]);
        }
    }

    #[test]
    fn normalizes_alt() {
        let mut v = [2.0, -4.0, 1.0];
        normalize_alt(&mut v);
        assert_eq!(v, [0.5, -1.0, 0.25]);
        let mut z = [0.0, 0.0];
        normalize_alt(&mut z);
        assert_eq!(z, [0.0, 0.0]);
        let mut e: [f64; 0] = [];
        normalize_alt(&mut e);
    }

    #[test]
    fn reverses_and_rotates_alt() {
        let mut v = [1, 2, 3, 4, 5];
        reverse_in_place_alt(&mut v);
        assert_eq!(v, [5, 4, 3, 2, 1]);
        let mut v = [1, 2, 3, 4, 5];
        rotate_left_alt(&mut v, 2);
        assert_eq!(v, [3, 4, 5, 1, 2]);
        let mut v = [1, 2, 3];
        rotate_left_alt(&mut v, 7);
        assert_eq!(v, [2, 3, 1]);
        let mut e: [i32; 0] = [];
        rotate_left_alt(&mut e, 3);
        reverse_in_place_alt(&mut e);
    }

    #[test]
    fn folds_alt() {
        let mut v = [1, 2, 10, 20];
        fold_halves_alt(&mut v);
        assert_eq!(v, [11, 22, 10, 20]);
        let mut v = [1, 2, 5, 10, 20];
        fold_halves_alt(&mut v);
        assert_eq!(v, [11, 22, 5, 10, 20]);
        let mut s: Vec<String> = ["a", "b", "x", "y"].map(String::from).to_vec();
        fold_halves_strings_alt(&mut s);
        assert_eq!(s, ["ax", "by", "x", "y"]);
    }
}
