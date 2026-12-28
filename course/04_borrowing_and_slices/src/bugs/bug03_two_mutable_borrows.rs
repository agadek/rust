//! Bug 03: error[E0499]: cannot borrow `*xs` as mutable more than once at a time.
//!
//! The compiler doesn't reason about indices: `&mut xs[i]` borrows the whole
//! slice mutably. Use `split_at_mut` to get two non-overlapping `&mut`
//! slices, or a method that does the job for you (`swap`).

/// Moves the largest element to index 0 by swapping it with the first.
pub fn largest_first(xs: &mut [i32]) {
    let Some(max_i) = (0..xs.len()).max_by_key(|&i| xs[i]) else {
        return;
    };
    if max_i == 0 {
        return;
    }
    let first = xs[0];
    let max = xs[max_i];
    let _ = std::mem::replace(&mut xs[max_i], first);
    let _ = std::mem::replace(&mut xs[0], max);
}

/// bug03 alternative 1: `swap` does the two-element exchange for you.
pub fn largest_first_alt(xs: &mut [i32]) {
    if let Some(max_i) = (0..xs.len()).max_by_key(|&i| xs[i]) {
        xs.swap(0, max_i);
    }
}

/// bug03 alternative 2: two real `&mut` at once via `split_at_mut`.
///
/// `head` is `xs[..max_i]` and `tail` is `xs[max_i..]`, so `head[0]` is
/// `xs[0]` and `tail[0]` is `xs[max_i]`. Works for non-`Copy` types too.
pub fn largest_first_split_alt(xs: &mut [i32]) {
    let Some(max_i) = (0..xs.len()).max_by_key(|&i| xs[i]) else {
        return;
    };
    if max_i == 0 {
        return;
    }
    let (head, tail) = xs.split_at_mut(max_i);
    std::mem::swap(&mut head[0], &mut tail[0]);
}

#[test]
fn moves_largest_to_front() {
    let mut v = [3, 9, 1, 7];
    largest_first(&mut v);
    assert_eq!(v, [9, 3, 1, 7]);
}

#[test]
fn moves_largest_to_front_alt() {
    for f in [largest_first_alt, largest_first_split_alt] {
        let mut v = [3, 9, 1, 7];
        f(&mut v);
        assert_eq!(v, [9, 3, 1, 7]);
        let mut e: [i32; 0] = [];
        f(&mut e);
    }
}
