//! Bug 02: error[E0507]: cannot move out of index of `Vec<String>`.
//!
//! `v[0]` is a place inside the vector. Moving a `String` out of it would
//! leave a hole, so Rust refuses. (With `Vec<i32>` this compiles, because
//! `i32` is `Copy`.) Options: borrow it (`&v[0]`), clone it, or take
//! ownership of the whole vector and move out of that (`into_iter().next()`,
//! `swap_remove`, `pop`). Pick the one that fits the signature.

/// Returns the first and last names, consuming the list.
pub fn first_and_last(names: Vec<String>) -> Option<(String, String)> {
    if names.is_empty() {
        return None;
    }
    // We own `names`, so we can turn it into an iterator of owned Strings.
    let mut it = names.into_iter();
    let first = it.next()?;
    let last = it.last().unwrap_or_else(|| first.clone());
    Some((first, last))
}

#[test]
fn ends() {
    let v = vec!["Ada".to_string(), "Grace".to_string(), "Barbara".to_string()];
    assert_eq!(first_and_last(v), Some(("Ada".to_string(), "Barbara".to_string())));
    assert_eq!(first_and_last(vec!["Solo".to_string()]), Some(("Solo".to_string(), "Solo".to_string())));
}
