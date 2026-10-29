//! Bug 01: error[E0106]: missing lifetime specifier.
//!
//! With two reference parameters, the elision rules can't guess which one
//! the result borrows from. You have to say it. Think: can the result come
//! from `text`? From `prefix`? Only the parameters it can come from should
//! share the output's lifetime.

pub fn strip<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.strip_prefix(prefix).unwrap_or(text)
}

#[test]
fn strips() {
    let line = String::from("ERROR: disk full");
    let msg = {
        let p = String::from("ERROR: ");
        strip(&line, &p)
    }; // `p` is gone, `msg` must still be valid: only possible with the right signature
    assert_eq!(msg, "disk full");
}
