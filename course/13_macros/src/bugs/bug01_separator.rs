//! Bug 01: error: no rules expected the token `,`.
//!
//! A repetition `$( ... ) SEP *` only matches the separator it declares.
//! Callers write `strings!("a", "b")`, so the separator must be `,`. And
//! allow an optional trailing comma with `$(,)?`, like `vec!` does.

#[allow(unused_macros)] // used only by the test
macro_rules! strings {
    ($($s:expr),* $(,)?) => {
        vec![$($s.to_string()),*]
    };
}

#[test]
fn makes_strings() {
    let v: Vec<String> = strings!("a", "b", "c",);
    assert_eq!(v, vec!["a", "b", "c"]);
}
