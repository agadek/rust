//! Bug 02: compiles, test fails: lookups allocate.
//!
//! The function is correct but slow: it allocates a fresh `String` for every
//! lookup just to build the key. `HashMap<String, V>::get` accepts `&str`
//! directly (via the `Borrow` trait), and `contains_key` too. On a hot path
//! these hidden allocations dominate. The test counts them.

use std::collections::HashMap;

pub fn count_known(words: &[&str], known: &HashMap<String, u32>) -> usize {
    words.iter().filter(|w| known.get(&w.to_string()).is_some()).count()
}

#[test]
fn lookups_do_not_allocate() {
    let known: HashMap<String, u32> = [("a".to_string(), 1), ("b".to_string(), 2)].into();
    let words = ["a", "x", "b", "a", "y"];
    let (n, allocs) = crate::alloc_counter::count(|| count_known(&words, &known));
    assert_eq!(n, 3);
    assert_eq!(allocs, 0, "lookups allocated {allocs} times");
}
