//! Bug 03: error[E0382]: use of moved value ... value moved here, in previous
//! iteration of loop.
//!
//! The first iteration moves `separator` into the vector; the second has
//! nothing left to move.

pub fn interleave(words: &[&str], sep: &str) -> Vec<String> {
    let mut out = Vec::new();

    for (i, w) in words.iter().enumerate() {
        if i > 0 {
            out.push(sep.to_string());
        }
        out.push(w.to_string());
    }
    out
}

#[test]
fn interleaves() {
    assert_eq!(interleave(&["a", "b", "c"], "-"), vec!["a", "-", "b", "-", "c"]);
}
