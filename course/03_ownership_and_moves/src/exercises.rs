//! Implementation exercises for step 03. The rule for every exercise: **no
//! `.clone()` unless the doc comment allows it.** The point is to move
//! values where they need to go, not to copy them.

use std::sync::Mutex;

// ---------------------------------------------------------------------------
// 1. Moving in and out of functions.
// ---------------------------------------------------------------------------

/// Takes ownership of `v`, appends `x`, and hands the vector back.
/// (The parameter can be declared `mut v: Vec<i32>`: mutability belongs to
/// the binding, and we own the value.)
pub fn push_and_return(v: Vec<i32>, x: i32) -> Vec<i32> {
    let mut v = v;
    v.push(x);
    v
}

/// Returns the longest word, moving it out of the vector (no clone).
/// On ties, the first longest wins. `None` for an empty vector.
///
/// Hint: `into_iter()` yields owned `String`s. `max_by_key` returns the *last*
/// maximum on ties, so think about `reduce` or `fold` instead.
pub fn take_longest(words: Vec<String>) -> Option<String> {
    words.into_iter().reduce(|best, w| if w.len() > best.len() { w } else { best })
}

/// Splits `s` at its first space into two owned strings, without the space.
/// `"hello big world"` → `("hello", "big world")`; no space → `(s, "")`.
///
/// Try to reuse `s`'s buffer for the first half: look at `String::split_off`
/// and `String::truncate`. Only the second half needs a new allocation.
pub fn split_owned(s: String) -> (String, String) {
    let mut s = s;
    match s.find(' ') {
        Some(i) => {
            let rest = s.split_off(i + 1);
            s.truncate(i);
            (s, rest)
        }
        None => (s, String::new()),
    }
}

// ---------------------------------------------------------------------------
// 2. Moving out of a `&mut` with std::mem::{take, replace} and Option::take.
//
// You can't move out of something you only borrow, but you can *swap* a
// replacement in. This is how you "steal" a field through `&mut self`.
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct Inbox {
    messages: Vec<String>,
    pinned: Option<String>,
}

impl Inbox {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn receive(&mut self, msg: String) {
        self.messages.push(msg);
    }

    pub fn len(&self) -> usize {
        self.messages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    /// Returns all messages and leaves the inbox empty. No cloning.
    /// Hint: `std::mem::take`.
    pub fn drain_all(&mut self) -> Vec<String> {
        std::mem::take(&mut self.messages)
    }

    /// Pins `msg`, returning the previously pinned message if any.
    /// Hint: `Option::replace` or `std::mem::replace`.
    pub fn pin(&mut self, msg: String) -> Option<String> {
        self.pinned.replace(msg)
    }

    /// Unpins and returns the pinned message. Hint: `Option::take`.
    pub fn unpin(&mut self) -> Option<String> {
        self.pinned.take()
    }
}

// ---------------------------------------------------------------------------
// 3. Building strings efficiently.
// ---------------------------------------------------------------------------

/// Joins `words` with single spaces and adds a final `.`. Capitalize the
/// first letter of the first word (ASCII is enough).
/// Allocate once: compute the needed capacity, use `String::with_capacity`,
/// then `push_str` / `push`. (`words.join(" ")` works too, but do it by hand
/// once to see how `String` grows.)
pub fn build_sentence(words: &[&str]) -> String {
    let capacity = words.iter().map(|w| w.len()).sum::<usize>() + words.len();
    let mut out = String::with_capacity(capacity);
    for (i, w) in words.iter().enumerate() {
        if i == 0 {
            let mut chars = w.chars();
            if let Some(c) = chars.next() {
                out.push(c.to_ascii_uppercase());
                out.push_str(chars.as_str());
            }
        } else {
            out.push(' ');
            out.push_str(w);
        }
    }
    out.push('.');
    out
}

// ---------------------------------------------------------------------------
// 4. Drop order quiz.
//
// `Noisy` records its name in LOG when dropped. `scenario()` creates a few
// values, moves some around, and drops some explicitly. Read it, then fill
// in `predicted_drop_order` *without running it first*. The test checks your
// prediction against reality.
// ---------------------------------------------------------------------------

static LOG: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

pub struct Noisy(pub &'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        LOG.lock().unwrap().push(self.0);
    }
}

fn consume(n: Noisy) {
    let _ = n.0;
    // `n` is dropped here, at the end of the function that owns it.
}

pub fn scenario() {
    let a = Noisy("a");
    let b = Noisy("b");
    {
        let c = Noisy("c");
        let _ = &c;
    }
    let d = Noisy("d");
    consume(b);
    let moved_a = a;
    drop(d);
    let _e = Noisy("e");
    let _ = Noisy("f"); // careful: `_` is not a binding!
    let _ = &moved_a;
}

/// Your prediction of the order in which `scenario()` drops its values.
pub fn predicted_drop_order() -> Vec<&'static str> {
    vec!["c", "b", "d", "f", "e", "a"]
}

pub fn actual_drop_order() -> Vec<&'static str> {
    LOG.lock().unwrap().clear();
    scenario();
    LOG.lock().unwrap().clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_returns_ownership() {
        let v = push_and_return(vec![1, 2], 3);
        let v = push_and_return(v, 4);
        assert_eq!(v, vec![1, 2, 3, 4]);
    }

    #[test]
    fn longest() {
        let words = vec!["ab".to_string(), "abcd".to_string(), "wxyz".to_string(), "a".to_string()];
        assert_eq!(take_longest(words), Some("abcd".to_string()));
        assert_eq!(take_longest(vec![]), None);
    }

    #[test]
    fn splits() {
        assert_eq!(split_owned("hello big world".into()), ("hello".into(), "big world".into()));
        assert_eq!(split_owned("single".into()), ("single".into(), String::new()));
        assert_eq!(split_owned(" lead".into()), (String::new(), "lead".into()));
    }

    #[test]
    fn inbox() {
        let mut inbox = Inbox::new();
        inbox.receive("one".into());
        inbox.receive("two".into());
        assert_eq!(inbox.drain_all(), vec!["one", "two"]);
        assert_eq!(inbox.len(), 0);
        assert_eq!(inbox.pin("first".into()), None);
        assert_eq!(inbox.pin("second".into()), Some("first".into()));
        assert_eq!(inbox.unpin(), Some("second".into()));
        assert_eq!(inbox.unpin(), None);
    }

    #[test]
    fn sentence() {
        assert_eq!(build_sentence(&["rust", "is", "fun"]), "Rust is fun.");
        assert_eq!(build_sentence(&["ok"]), "Ok.");
        let s = build_sentence(&["a", "b"]);
        assert!(s.capacity() >= s.len());
    }

    #[test]
    fn drop_order_prediction() {
        assert_eq!(predicted_drop_order(), actual_drop_order());
    }
}
