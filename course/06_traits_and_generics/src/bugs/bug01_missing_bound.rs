//! Bug 01: error[E0369]: binary operation `>` cannot be applied to type `&T`.
//!
//! Unlike Scala, a Rust generic function is type-checked once, against its
//! bounds only. Inside `fn f<T>` you can do *nothing* with a `T` unless a
//! bound says so (no `Any` methods, no `==`, no `toString`). Read the
//! compiler's `help: consider restricting type parameter` line.

pub fn largest<T: PartialOrd>(xs: &[T]) -> Option<&T> {
    let mut best = xs.first()?;
    for x in xs {
        if x > best {
            best = x;
        }
    }
    Some(best)
}

#[test]
fn finds_largest() {
    assert_eq!(largest(&[3, 9, 2]), Some(&9));
    assert_eq!(largest(&["pear", "apple"]), Some(&"pear"));
    assert_eq!(largest::<f64>(&[]), None);
}
