//! Bug 03: compiles, test fails.
//!
//! A macro pastes its arguments' *code*, not their values. If `$x` appears
//! twice in the expansion, the expression is evaluated twice: side effects
//! happen twice and expensive calls run twice. Bind it to a local first.
//! (Scala 3 inline methods with by-name parameters have the same trap.)

#[allow(unused_macros)] // used only by the test
macro_rules! square {
    ($x:expr) => {{
        let v = $x;
        v * v
    }};
}

#[test]
fn squares_once() {
    let mut calls = 0;
    let mut next = || {
        calls += 1;
        calls
    };
    let r = square!(next());
    assert_eq!(r, 1, "next() must be called exactly once");
    assert_eq!(calls, 1);
}
