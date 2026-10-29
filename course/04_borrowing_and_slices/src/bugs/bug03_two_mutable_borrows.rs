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
    let (head, tail) = xs.split_at_mut(max_i);
    std::mem::swap(&mut head[0], &mut tail[0]);
    // (or simply: xs.swap(0, max_i);)
}

#[test]
fn moves_largest_to_front() {
    let mut v = [3, 9, 1, 7];
    largest_first(&mut v);
    assert_eq!(v, [9, 3, 1, 7]);
}
