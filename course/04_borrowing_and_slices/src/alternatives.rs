//! Alternative versions of the step 04 solutions, to compare with yours.
//!
//! Your own solutions stay in `exercises.rs` and `bugs/`. Each function here
//! has the same contract as the one it shadows, and the tests at the bottom
//! run the same checks against both, so you can change either and see.
//!
//! ```text
//! cargo test -p step04_borrowing_and_slices alternatives
//! ```

// ---------------------------------------------------------------------------
// 1. Shared slices
// ---------------------------------------------------------------------------

/// `first_word`, splitting on any whitespace (spaces, tabs, newlines).
///
/// Yours uses `find(' ')`, so `"hello\tworld"` comes back whole.
/// `split_whitespace` already skips leading whitespace and yields slices of
/// `s`, so the result is still a borrowed view, not a copy.
pub fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

/// `longest_run` with two indices instead of a `State` struct.
///
/// The idea: `start` is where the current run began. When the value changes
/// (or the input ends), the run `start..i` is complete, so compare it with the
/// best so far. Using `>` (not `>=`) keeps the first run on ties.
pub fn longest_run(xs: &[i32]) -> &[i32] {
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
pub fn longest_run_chunk_by(xs: &[i32]) -> &[i32] {
    xs.chunk_by(|a, b| a == b).rev().max_by_key(|run| run.len()).unwrap_or(&[])
}

// ---------------------------------------------------------------------------
// 2. Mutable slices
// ---------------------------------------------------------------------------

/// `normalize` with a `let ... else` guard instead of `match`.
///
/// `fold(0.0, f64::max)` gives the largest absolute value and returns 0.0 for
/// an empty slice, so one check covers both "empty" and "all zeros".
/// `max` is already positive, so no second `.abs()` is needed.
pub fn normalize(xs: &mut [f64]) {
    let max = xs.iter().map(|x| x.abs()).fold(0.0, f64::max);
    if max == 0.0 {
        return;
    }
    for x in xs.iter_mut() {
        *x /= max;
    }
}

/// `reverse_in_place` with two pointers moving towards each other.
/// Same result as yours; some people find `i < j` easier to reason about
/// than `len - i - 1`.
pub fn reverse_in_place(xs: &mut [i32]) {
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

/// `rotate_left` without the debug prints.
///
/// The triple-reverse trick: reverse the first `k`, reverse the rest, then
/// reverse everything. `[1,2 | 3,4,5]` → `[2,1 | 5,4,3]` → `[3,4,5,1,2]`.
pub fn rotate_left(xs: &mut [i32], k: usize) {
    if xs.is_empty() {
        return;
    }
    let k = k % xs.len();
    reverse_in_place(&mut xs[..k]);
    reverse_in_place(&mut xs[k..]);
    reverse_in_place(xs);
}

/// `fold_halves` with `split_at_mut`, as the exercise intended.
///
/// Yours (`xs[i] += xs[j]`) works because `i32` is `Copy`: the right side is
/// read into a temporary before the left side is borrowed mutably. With a
/// non-`Copy` type (say `String` and `push_str(&xs[j])`) indexing would hit
/// E0502, and `split_at_mut` is the way out: two non-overlapping views.
pub fn fold_halves(xs: &mut [i32]) {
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
pub fn fold_halves_strings(xs: &mut [String]) {
    let half = xs.len() / 2;
    let (front, back) = xs.split_at_mut(xs.len() - half);
    for (a, b) in front.iter_mut().zip(back.iter()) {
        a.push_str(b);
    }
}

// ---------------------------------------------------------------------------
// 3. KvStore: yours is already idiomatic. One small variant:
//    `sort_unstable()` is a bit faster than `sort()` and fine here, because
//    keys are unique, so "stable" ordering of equal elements never matters.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Bugs
// ---------------------------------------------------------------------------

/// bug01 alternative: copy only the new elements, not the whole Vec.
///
/// Yours clones all of `v` and then loops over the clone. This collects just
/// the doubled evens (the shared borrow of `v` ends when `collect` finishes),
/// then `extend` takes the mutable borrow.
pub fn append_doubled_evens(v: &mut Vec<i32>) {
    let extra: Vec<i32> = v.iter().filter(|x| *x % 2 == 0).map(|x| x * 2).collect();
    v.extend(extra);
}

/// bug01, no extra Vec at all: remember the original length and index.
/// Indexing copies each `i32` out, so no borrow is alive during `push`.
pub fn append_doubled_evens_by_index(v: &mut Vec<i32>) {
    for i in 0..v.len() {
        // `0..v.len()` is evaluated once, so pushed elements aren't visited
        if v[i] % 2 == 0 {
            v.push(v[i] * 2);
        }
    }
}

/// bug02: yours is exactly the intended fix (return `String`). Shown here
/// only as the one-expression form.
pub fn initials(names: &[&str]) -> String {
    names.iter().filter_map(|n| n.chars().next()).collect()
}

/// bug03 alternative 1: `swap` does the two-element exchange for you.
pub fn largest_first(xs: &mut [i32]) {
    if let Some(max_i) = (0..xs.len()).max_by_key(|&i| xs[i]) {
        xs.swap(0, max_i);
    }
}

/// bug03 alternative 2: two real `&mut` at once via `split_at_mut`.
///
/// `head` is `xs[..max_i]` and `tail` is `xs[max_i..]`, so `head[0]` is
/// `xs[0]` and `tail[0]` is `xs[max_i]`. Works for non-`Copy` types too.
pub fn largest_first_split(xs: &mut [i32]) {
    let Some(max_i) = (0..xs.len()).max_by_key(|&i| xs[i]) else {
        return;
    };
    if max_i == 0 {
        return;
    }
    let (head, tail) = xs.split_at_mut(max_i);
    std::mem::swap(&mut head[0], &mut tail[0]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exercises;

    #[test]
    fn words() {
        for f in [first_word, exercises::first_word] {
            assert_eq!(f("  hello world"), "hello");
            assert_eq!(f(""), "");
        }
        assert_eq!(first_word("hello\tworld"), "hello");
        assert_eq!(exercises::first_word("hello\tworld"), "hello\tworld"); // the difference
        let s = String::from("borrowed view");
        assert_eq!(first_word(&s).as_ptr(), s.as_ptr());
    }

    #[test]
    fn runs() {
        for f in [longest_run, longest_run_chunk_by, exercises::longest_run] {
            assert_eq!(f(&[1, 2, 2, 3, 3, 3, 2]), &[3, 3, 3]);
            assert_eq!(f(&[5, 5, 1, 1]), &[5, 5]);
            assert_eq!(f(&[7]), &[7]);
            assert_eq!(f(&[1, 2, 2]), &[2, 2]);
            assert_eq!(f(&[]), &[] as &[i32]);
        }
    }

    #[test]
    fn normalizes() {
        for f in [normalize, exercises::normalize] {
            let mut v = [2.0, -4.0, 1.0];
            f(&mut v);
            assert_eq!(v, [0.5, -1.0, 0.25]);
            let mut z = [0.0, 0.0];
            f(&mut z);
            assert_eq!(z, [0.0, 0.0]);
            let mut e: [f64; 0] = [];
            f(&mut e);
        }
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
        reverse_in_place(&mut e);
    }

    #[test]
    fn folds() {
        for f in [fold_halves, exercises::fold_halves] {
            let mut v = [1, 2, 10, 20];
            f(&mut v);
            assert_eq!(v, [11, 22, 10, 20]);
            let mut v = [1, 2, 5, 10, 20];
            f(&mut v);
            assert_eq!(v, [11, 22, 5, 10, 20]);
        }
        let mut s: Vec<String> = ["a", "b", "x", "y"].map(String::from).to_vec();
        fold_halves_strings(&mut s);
        assert_eq!(s, ["ax", "by", "x", "y"]);
    }

    #[test]
    fn bug_alternatives() {
        for f in [append_doubled_evens, append_doubled_evens_by_index] {
            let mut v = vec![1, 2, 3, 4];
            f(&mut v);
            assert_eq!(v, vec![1, 2, 3, 4, 4, 8]);
        }
        assert_eq!(initials(&["Martin", "Odersky"]), "MO");
        for f in [largest_first, largest_first_split] {
            let mut v = [3, 9, 1, 7];
            f(&mut v);
            assert_eq!(v, [9, 3, 1, 7]);
            let mut e: [i32; 0] = [];
            f(&mut e);
        }
    }
}
