//! Bug 02: error[E0515]: cannot return value referencing local variable.
//!
//! `joined` is owned by the function and dropped when it returns, so a
//! reference into it would dangle. In Scala the GC would keep it alive.
//! When you create new data, return it owned.

pub fn initials(names: &[&str]) -> String {
    let joined: String = names.iter().filter_map(|n| n.chars().next()).collect();
    joined
}

/// bug02: yours is exactly the intended fix (return `String`). Shown here
/// only as the one-expression form.
pub fn initials_alt(names: &[&str]) -> String {
    names.iter().filter_map(|n| n.chars().next()).collect()
}

#[test]
fn makes_initials() {
    assert_eq!(initials(&["Martin", "Odersky"]), "MO");
}

#[test]
fn makes_initials_alt() {
    assert_eq!(initials_alt(&["Martin", "Odersky"]), "MO");
}
