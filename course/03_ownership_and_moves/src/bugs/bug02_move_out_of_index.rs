//! Bug 02: error[E0507]: cannot move out of index of `Vec<String>`.
//!
//! `v[0]` is a place inside the vector. Moving a `String` out of it would
//! leave a hole, so Rust refuses. (With `Vec<i32>` this compiles, because
//! `i32` is `Copy`.) Options: borrow it (`&v[0]`), clone it, or take
//! ownership of the whole vector and move out of that (`into_iter().next()`,
//! `swap_remove`, `pop`). Pick the one that fits the signature.

/// Returns the first and last names, consuming the list.
///
/// The signature takes `Vec<String>` *by value*, so we own the vector and
/// can MOVE the strings out instead of copying them.
///
/// - `into_iter()` consumes the Vec and yields owned `String`s (not `&String`).
/// - `next()` moves out the front element.
/// - `next_back()` moves out the back element (Vec's iterator is
///   double-ended). If there was only one element, `next()` already took it,
///   so `next_back()` returns `None`.
/// - The one remaining `clone()` is unavoidable: a single-element list must
///   produce two owned `String`s from one.
///
/// A first version used `names.first()?` + `.clone().to_string()`. That
/// worked, but it copied each string twice (`clone` gives a `String`, then
/// `to_string` copies again) and ignored that we already own the data.
pub fn first_and_last(names: Vec<String>) -> Option<(String, String)> {
    let mut it = names.into_iter();
    let first = it.next()?;
    let last = it.next_back().unwrap_or_else(|| first.clone());
    Some((first, last))
}

/// Alternative: the same thing using `Vec` methods instead of an iterator.
///
/// - `mut names` in the parameter: we own the Vec, so we may mutate it.
/// - `pop()` moves the last element out in O(1).
/// - `swap_remove(0)` moves element 0 out in O(1) by putting the last element
///   in its slot. (`remove(0)` would also work but shifts every element:
///   O(n).) The order of what's left doesn't matter, because we drop it anyway.
pub fn first_and_last_vec_ops(mut names: Vec<String>) -> Option<(String, String)> {
    let last = names.pop()?;
    let first = if names.is_empty() {
        last.clone()
    } else {
        names.swap_remove(0)
    };
    Some((first, last))
}

/// WASTEFUL (my first version): compiles and passes, but don't do this.
///
/// - `names.first()?` / `names.last()?` only BORROW (`&String`), even though
///   we own the whole Vec and could move the strings out for free.
/// - `first.clone()` copies the string into a new heap allocation (copy #1).
/// - `.to_string()` on that `String` copies it AGAIN (copy #2); the clone
///   alone was already an owned `String`.
/// - Then `names` is dropped at the end of the function, throwing away the
///   originals we just copied.
///
/// Net: 4 heap allocations + 4 byte copies for 2 strings, where the versions
/// above do 0 (or 1 for a single-element list).
pub fn first_and_last_wasteful(names: Vec<String>) -> Option<(String, String)> {
    let first = names.first()?;
    let last = names.last()?;
    Some((first.clone().to_string(), last.clone().to_string()))
}

#[test]
fn ends_wasteful() {
    let v = vec!["Ada".to_string(), "Grace".to_string(), "Barbara".to_string()];
    assert_eq!(first_and_last_wasteful(v), Some(("Ada".to_string(), "Barbara".to_string())));
    assert_eq!(first_and_last_wasteful(vec!["Solo".to_string()]), Some(("Solo".to_string(), "Solo".to_string())));
    assert_eq!(first_and_last_wasteful(vec![]), None);
}

#[test]
fn ends() {
    let v = vec!["Ada".to_string(), "Grace".to_string(), "Barbara".to_string()];
    assert_eq!(first_and_last(v), Some(("Ada".to_string(), "Barbara".to_string())));
    assert_eq!(first_and_last(vec!["Solo".to_string()]), Some(("Solo".to_string(), "Solo".to_string())));
    assert_eq!(first_and_last(vec![]), None);
}

#[test]
fn ends_vec_ops() {
    let v = vec!["Ada".to_string(), "Grace".to_string(), "Barbara".to_string()];
    assert_eq!(first_and_last_vec_ops(v), Some(("Ada".to_string(), "Barbara".to_string())));
    assert_eq!(first_and_last_vec_ops(vec!["Solo".to_string()]), Some(("Solo".to_string(), "Solo".to_string())));
    assert_eq!(first_and_last_vec_ops(vec![]), None);
}
