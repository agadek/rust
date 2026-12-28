//! Bug 01: error[E0502]: cannot borrow `v` as mutable because it is also
//! borrowed as immutable.
//!
//! On the JVM this is a `ConcurrentModificationException` at runtime (or a
//! silent bug). Pushing may reallocate the buffer the iterator points into,
//! so Rust rejects it at compile time. Collect first, then extend.

/// For every even number in `v`, appends its double to the end.
/// `[1, 2, 3, 4]` → `[1, 2, 3, 4, 4, 8]`.
pub fn append_doubled_evens(v: &mut Vec<i32>) {
    let array = v.clone();
    for x in array {
        if x % 2 == 0 {
            v.push(x * 2);
        }
    }
}

/// bug01 alternative: copy only the new elements, not the whole Vec.
///
/// Yours clones all of `v` and then loops over the clone. This collects just
/// the doubled evens (the shared borrow of `v` ends when `collect` finishes),
/// then `extend` takes the mutable borrow.
pub fn append_doubled_evens_alt(v: &mut Vec<i32>) {
    let extra: Vec<i32> = v.iter().filter(|x| *x % 2 == 0).map(|x| x * 2).collect();
    v.extend(extra);
}

/// bug01, no extra Vec at all: remember the original length and index.
/// Indexing copies each `i32` out, so no borrow is alive during `push`.
pub fn append_doubled_evens_by_index_alt(v: &mut Vec<i32>) {
    for i in 0..v.len() {
        // `0..v.len()` is evaluated once, so pushed elements aren't visited
        if v[i] % 2 == 0 {
            v.push(v[i] * 2);
        }
    }
}

#[test]
fn appends() {
    let mut v = vec![1, 2, 3, 4];
    append_doubled_evens(&mut v);
    assert_eq!(v, vec![1, 2, 3, 4, 4, 8]);
}

#[test]
fn appends_alt() {
    for f in [append_doubled_evens_alt, append_doubled_evens_by_index_alt] {
        let mut v = vec![1, 2, 3, 4];
        f(&mut v);
        assert_eq!(v, vec![1, 2, 3, 4, 4, 8]);
    }
}
