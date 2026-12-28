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

#[test]
fn appends() {
    let mut v = vec![1, 2, 3, 4];
    append_doubled_evens(&mut v);
    assert_eq!(v, vec![1, 2, 3, 4, 4, 8]);
}
