//! Bug 01: error[E0382]: borrow of moved value.
//!
//! In Scala, passing a `List` to a function shares it. In Rust, passing a
//! `Vec` *by value* moves it: the caller can't use it afterwards.
//! There are two good fixes and one lazy one (`.clone()`). Find a good one:
//! does `total_length` really need to own the vector?

pub fn total_length(words: Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn report(words: Vec<String>) -> String {
    let total = total_length(words);
    format!("{} words, {} chars", words.len(), total)
}

#[test]
fn reports() {
    let words = vec!["own".to_string(), "borrow".to_string()];
    assert_eq!(report(words), "2 words, 9 chars");
}
